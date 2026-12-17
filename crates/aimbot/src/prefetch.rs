//! `aimbot prefetch`: download missing huggingface files referenced by a host
//! config, swap config, or ad-hoc `owner/repo[:tag]` specs via `hf download`.

use crate::cache;
use crate::links;
use crate::load_swap_doc;
use std::collections::BTreeSet;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const HF_BIN: &str = "hf";
const SIDECAR_FRAGMENT: &str = "mmproj";
const DRY_RUN_JOBS: usize = 6;
const DEFAULT_PROGRESS_SECS: f64 = 5.0;
const MIN_PROGRESS_SECS: f64 = 0.05;
const POLL_SLEEP_MS: u64 = 50;

pub fn format_size(bytes: u64) -> String {
    let mut size = bytes as f64;
    for unit in ["B", "KB", "MB", "GB", "TB"] {
        if size < 1024.0 {
            return format!("{:.1} {}", size, unit);
        }
        size /= 1024.0;
    }
    format!("{:.1} PB", size)
}

fn parse_size(s: &str) -> u64 {
    let s = s.trim();
    let split = s
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(s.len());
    let num: f64 = s[..split].parse().unwrap_or(0.0);
    let unit = s[split..].trim().chars().next().unwrap_or('B');
    let mult: f64 = match unit.to_ascii_uppercase() {
        'K' => 1024.0,
        'M' => 1024.0_f64.powi(2),
        'G' => 1024.0_f64.powi(3),
        'T' => 1024.0_f64.powi(4),
        'P' => 1024.0_f64.powi(5),
        _ => 1.0,
    };
    (num * mult) as u64
}

/// parse `"Will download N file(s) (out of M) totalling <size>."`.
fn parse_dry_run(out: &str) -> Option<(u64, u64)> {
    let after = out.split("Will download ").nth(1)?;
    let count: u64 = after.split_whitespace().next()?.parse().ok()?;
    let total_part = after.split("totalling ").nth(1)?;
    let size_str = total_part.split('.').next().unwrap_or(total_part);
    // keep decimal point in e.g. "1.5 G."
    let size_str = total_part
        .strip_suffix('.')
        .or_else(|| total_part.lines().next().map(|l| l.trim_end_matches('.')))
        .unwrap_or(size_str);
    Some((count, parse_size(size_str)))
}

fn dry_run(repo: &str, includes: &[String]) -> Option<(u64, u64)> {
    let mut cmd = Command::new(HF_BIN);
    cmd.args(["download", repo, "--dry-run"]);
    for inc in includes {
        cmd.args(["--include", inc]);
    }
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    parse_dry_run(&combined)
}

/// whether `refs/main` names a revision whose snapshot directory is not on disk.
fn ref_ahead(repo: &str) -> bool {
    let base = cache::hub_root().join(format!("models--{}", repo.replace('/', "--")));
    let Ok(rev) = std::fs::read_to_string(base.join("refs/main")) else {
        return false;
    };
    let rev = rev.trim();
    !rev.is_empty() && !base.join("snapshots").join(rev).is_dir()
}

fn format_duration(secs: u64) -> String {
    if secs < 60 {
        format!("{}s", secs)
    } else if secs < 3600 {
        format!("{}m{}s", secs / 60, secs % 60)
    } else {
        format!("{}h{}m", secs / 3600, (secs % 3600) / 60)
    }
}

fn progress_interval() -> Duration {
    let secs = std::env::var("AIMBOT_PROGRESS_SECS")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|s| s.is_finite() && *s > 0.0)
        .unwrap_or(DEFAULT_PROGRESS_SECS)
        .max(MIN_PROGRESS_SECS);
    Duration::from_secs_f64(secs)
}

/// sum bytes across all regular files (complete or `*.incomplete`) in a repo's
/// huggingface hub `blobs/` directory.
fn repo_blob_bytes(repo: &str) -> u64 {
    let dir = cache::hub_root()
        .join(format!("models--{}", repo.replace('/', "--")))
        .join("blobs");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

fn spawn_blob_poller(
    repo: String,
    start_bytes: u64,
    expected_bytes: u64,
    stop: Arc<AtomicBool>,
) -> thread::JoinHandle<()> {
    let interval = progress_interval();
    thread::spawn(move || {
        let t0 = Instant::now();
        let mut last_tick = Instant::now();
        let mut last_reported = 0u64;
        while !stop.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(POLL_SLEEP_MS));
            if stop.load(Ordering::Relaxed) || last_tick.elapsed() < interval {
                continue;
            }
            last_tick = Instant::now();
            let downloaded = repo_blob_bytes(&repo).saturating_sub(start_bytes);
            if downloaded <= last_reported {
                continue;
            }
            last_reported = downloaded;
            let rate = downloaded as f64 / t0.elapsed().as_secs_f64().max(0.001);
            if expected_bytes > 0 {
                let pct = ((downloaded as f64 / expected_bytes as f64) * 100.0).min(100.0);
                let eta = if rate > 0.0 && expected_bytes > downloaded {
                    let rem = ((expected_bytes - downloaded) as f64 / rate) as u64;
                    format!(", eta {}", format_duration(rem))
                } else {
                    String::new()
                };
                eprintln!(
                    "  ... {} {} / {} ({:.0}%, {}/s{})",
                    repo,
                    format_size(downloaded),
                    format_size(expected_bytes),
                    pct,
                    format_size(rate as u64),
                    eta
                );
            } else {
                eprintln!(
                    "  ... {} {} ({}/s)",
                    repo,
                    format_size(downloaded),
                    format_size(rate as u64)
                );
            }
        }
    })
}

type DryRunResult = Option<(u64, u64)>;

fn scan_dry_runs(unique: &[(String, Vec<String>)], quiet: bool) -> Vec<DryRunResult> {
    let total = unique.len();
    if total == 0 {
        return Vec::new();
    }
    let workers = DRY_RUN_JOBS.min(total);
    let next_idx = AtomicUsize::new(0);
    let done_cnt = AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<DryRunResult>> =
        (0..total).map(|_| std::sync::Mutex::new(None)).collect();
    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let i = next_idx.fetch_add(1, Ordering::Relaxed);
                    if i >= total {
                        break;
                    }
                    let (repo, inc) = &unique[i];
                    let res = dry_run(repo, inc);
                    let n = done_cnt.fetch_add(1, Ordering::Relaxed) + 1;
                    if !quiet {
                        let summary = match res {
                            Some((0, _)) => "up to date".to_string(),
                            Some((c, sz)) => format!("{} files ({})", c, format_size(sz)),
                            None => "unknown".to_string(),
                        };
                        println!("checking [{}/{}] {}: {}", n, total, repo, summary);
                    }
                    *results[i].lock().unwrap() = res;
                }
            });
        }
    });
    results
        .into_iter()
        .map(|m| m.into_inner().unwrap())
        .collect()
}

fn fetch(
    repo: &str,
    includes: &[String],
    expected_bytes: u64,
    verbose: bool,
    quiet: bool,
) -> Result<(), String> {
    let mut cmd = Command::new(HF_BIN);
    cmd.args(["download", repo]);
    for inc in includes {
        cmd.args(["--include", inc]);
    }
    if quiet {
        cmd.stdout(Stdio::null()).stderr(Stdio::piped());
        let out = cmd
            .output()
            .map_err(|e| format!("failed to run {}: {}", HF_BIN, e))?;
        if !out.status.success() {
            return Err(format!(
                "hf download {} failed: {}",
                repo,
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        return Ok(());
    }
    cmd.stdout(if verbose {
        Stdio::inherit()
    } else {
        Stdio::null()
    })
    .stderr(Stdio::inherit());
    let start_bytes = repo_blob_bytes(repo);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("failed to run {}: {}", HF_BIN, e))?;
    let stop = Arc::new(AtomicBool::new(false));
    let poller = (!io::stderr().is_terminal()).then(|| {
        spawn_blob_poller(
            repo.to_string(),
            start_bytes,
            expected_bytes,
            Arc::clone(&stop),
        )
    });
    let status = child
        .wait()
        .map_err(|e| format!("failed waiting for {}: {}", HF_BIN, e));
    stop.store(true, Ordering::Relaxed);
    if let Some(handle) = poller {
        let _ = handle.join();
    }
    let status = status?;
    if !status.success() {
        return Err(format!(
            "hf download {} failed (exit {})",
            repo,
            status.code().unwrap_or(1)
        ));
    }
    Ok(())
}

fn confirm(prompt: &str) -> bool {
    if !io::stdin().is_terminal() {
        println!("\nnot a tty; pass --yes to fetch without asking");
        return false;
    }
    print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => {
            println!("\nnot a tty; pass --yes to fetch without asking");
            false
        }
        Ok(_) => matches!(line.trim().to_ascii_lowercase().as_str(), "" | "y" | "yes"),
    }
}

pub fn run(argv: &[String]) -> Result<u8, String> {
    let (mut yes, mut force, mut verbose, mut quiet) = (false, false, false, false);
    let (mut config, mut swap, mut data) = (None, None, None);
    let mut positional: Vec<String> = Vec::new();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-y" | "--yes" => yes = true,
            "-f" | "--force" => force = true,
            "-v" | "--verbose" => verbose = true,
            "-q" | "--quiet" => quiet = true,
            "--config" => config = Some(PathBuf::from(it.next().ok_or("--config takes a value")?)),
            "--swap" => swap = Some(PathBuf::from(it.next().ok_or("--swap takes a value")?)),
            "--data" => data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "-h" | "--help" => {
                println!(
                    "usage: aimbot prefetch [--config FILE | --swap FILE] [-y] [-f] [-v] [-q] [models_or_repo_specs ...]"
                );
                return Ok(0);
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown argument {}", other));
            }
            val => positional.push(val.to_string()),
        }
    }

    let (adhoc, names): (Vec<String>, Vec<String>) =
        positional.into_iter().partition(|a| a.contains('/'));
    let mut jobs: Vec<(String, Vec<String>)> = Vec::new();
    let mut doc_opt = None;
    if adhoc.is_empty() || !names.is_empty() {
        let doc = load_swap_doc(config, swap, data.as_deref())?;
        let filter = (!names.is_empty()).then_some(names.as_slice());
        let refs = match aimbot_core::refs::from_swap(&doc, filter) {
            Ok(r) => r,
            Err(missing) => {
                for m in missing {
                    eprintln!("!!! model not found in config: {}", m);
                }
                return Ok(2);
            }
        };
        for (repo, frags) in refs {
            let inc = if frags.is_empty() || frags.contains("") {
                vec![]
            } else {
                frags.iter().flat_map(|f| cache::includes_for(f)).collect()
            };
            jobs.push((repo, inc));
        }
        doc_opt = Some(doc);
    }
    for spec in adhoc {
        let (repo, tag) = spec.split_once(':').unwrap_or((&spec, ""));
        let mut inc = if tag.is_empty() {
            vec![]
        } else {
            cache::includes_for(tag)
        };
        if !tag.is_empty() {
            inc.extend(cache::includes_for(SIDECAR_FRAGMENT));
        }
        jobs.push((repo.to_string(), inc));
    }

    let mut seen: BTreeSet<(String, Vec<String>)> = BTreeSet::new();
    let mut unique = Vec::new();
    for (repo, mut inc) in jobs {
        inc.sort();
        inc.dedup();
        if seen.insert((repo.clone(), inc.clone())) {
            unique.push((repo, inc));
        }
    }

    let scanned = scan_dry_runs(&unique, quiet);
    let mut to_fetch = Vec::new();
    let mut to_skip = Vec::new();
    for ((repo, inc), res) in unique.into_iter().zip(scanned) {
        match res {
            Some((0, _)) if !force => to_skip.push((repo, inc)),
            Some((c, s)) => to_fetch.push((repo, inc, c, s)),
            None => to_fetch.push((repo, inc, 0, 0)),
        }
    }

    println!(
        "Repositories to skip (nothing to download): {}",
        to_skip.len()
    );
    println!("Repositories to fetch: {}", to_fetch.len());

    for (repo, inc) in &to_skip {
        if ref_ahead(repo) {
            println!(">>> relinking {} into the hub's head commit ...", repo);
            if let Err(e) = fetch(repo, inc, 0, verbose, quiet) {
                eprintln!("!!! failed to relink {}: {}", repo, e);
            }
        }
    }
    if to_fetch.is_empty() {
        println!("\nNothing to fetch");
        if let Some(doc) = &doc_opt {
            let (updated, _, missing) = links::sync_links(doc)?;
            if updated > 0 {
                println!(">>> updated {} model symlink(s)", updated);
            }
            for m in &missing {
                eprintln!("!!! {}", m);
            }
        }
        return Ok(0);
    }
    let total_bytes: u64 = to_fetch.iter().map(|(_, _, _, s)| *s).sum();
    println!("\nWould fetch ({}):", format_size(total_bytes));
    for (repo, inc, count, size) in &to_fetch {
        let sz = if *size > 0 {
            format_size(*size)
        } else {
            "unknown".into()
        };
        println!("  {}  includes={:?}  ({} files, {})", repo, inc, count, sz);
    }
    if !yes && !confirm("\nProceed with fetch? [Y/n]: ") {
        return Ok(0);
    }
    println!("\nFetching...");
    let total_jobs = to_fetch.len();
    let mut done_bytes = 0u64;
    let mut failed = 0usize;
    for (idx, (repo, inc, count, size)) in to_fetch.iter().enumerate() {
        if *size > 0 {
            println!(
                ">>> [{}/{}] fetching {} {:?} ({} files, {}; {} / {} done) ...",
                idx + 1,
                total_jobs,
                repo,
                inc,
                count,
                format_size(*size),
                format_size(done_bytes),
                format_size(total_bytes)
            );
        } else {
            println!(
                ">>> [{}/{}] fetching {} {:?} ...",
                idx + 1,
                total_jobs,
                repo,
                inc
            );
        }
        match fetch(repo, inc, *size, verbose, quiet) {
            Ok(()) => {
                done_bytes += *size;
                if total_bytes > 0 {
                    println!(
                        ">>> [{}/{}] fetched {} ({} / {})",
                        idx + 1,
                        total_jobs,
                        repo,
                        format_size(done_bytes),
                        format_size(total_bytes)
                    );
                } else {
                    println!(">>> [{}/{}] fetched {}", idx + 1, total_jobs, repo);
                }
            }
            Err(e) => {
                failed += 1;
                eprintln!("!!! {}", e);
            }
        }
    }
    if let Some(doc) = &doc_opt {
        let (updated, _, missing) = links::sync_links(doc)?;
        if updated > 0 {
            println!(">>> updated {} model symlink(s)", updated);
        }
        for m in &missing {
            eprintln!("!!! {}", m);
        }
    }
    Ok(if failed > 0 { 1 } else { 0 })
}
