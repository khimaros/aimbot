//! `aimbot prefetch`: download missing huggingface files referenced by a host
//! config, swap config, or ad-hoc `owner/repo[:tag]` specs via `hf download`.

use crate::cache;
use crate::links;
use crate::load_swap_doc;
use std::collections::BTreeSet;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const HF_BIN: &str = "hf";
const SIDECAR_FRAGMENT: &str = "mmproj";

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

fn fetch(repo: &str, includes: &[String], verbose: bool) -> Result<(), String> {
    let mut cmd = Command::new(HF_BIN);
    cmd.args(["download", repo]);
    for inc in includes {
        cmd.args(["--include", inc]);
    }
    if !verbose {
        cmd.stdout(Stdio::null()).stderr(Stdio::piped());
    }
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
    let (mut yes, mut force, mut verbose) = (false, false, false);
    let (mut config, mut swap, mut data) = (None, None, None);
    let mut positional: Vec<String> = Vec::new();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-y" | "--yes" => yes = true,
            "-f" | "--force" => force = true,
            "-v" | "--verbose" => verbose = true,
            "--config" => config = Some(PathBuf::from(it.next().ok_or("--config takes a value")?)),
            "--swap" => swap = Some(PathBuf::from(it.next().ok_or("--swap takes a value")?)),
            "--data" => data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "-h" | "--help" => {
                println!(
                    "usage: aimbot prefetch [--config FILE | --swap FILE] [-y] [-f] [-v] [models_or_repo_specs ...]"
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

    let mut to_fetch = Vec::new();
    let mut to_skip = Vec::new();
    for (repo, inc) in unique {
        match dry_run(&repo, &inc) {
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
            if let Err(e) = fetch(repo, inc, verbose) {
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
    let mut failed = 0usize;
    for (repo, inc, _, _) in &to_fetch {
        println!(">>> fetching {} {:?} ...", repo, inc);
        match fetch(repo, inc, verbose) {
            Ok(()) => println!(">>> successfully fetched {}", repo),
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
