//! `aimbot cleanup`: prune unreferenced aimbot-managed huggingface repos,
//! stale weight files, superseded revisions, and (`--repair`) bad pointers.

use crate::cache;
use crate::links;
use crate::prefetch::format_size;
use crate::{load_runtime, load_swap_doc};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const HF_BIN: &str = "hf";
const WEIGHT_EXTS: [&str; 3] = ["gguf", "safetensors", "bin"];
const PARTIAL_SUFFIXES: [&str; 2] = [".incomplete", ".downloadInProgress"];

struct Repair {
    kind: &'static str,
    path: PathBuf,
    why: String,
}

struct IncompleteBlob {
    repo_id: String,
    path: PathBuf,
    size: u64,
}

fn walk_all(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        let Ok(meta) = fs::symlink_metadata(&p) else {
            continue;
        };
        if meta.file_type().is_dir() {
            walk_all(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn gguf_files(dir: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    walk_all(dir, &mut all);
    all.into_iter()
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("gguf"))
        })
        .collect()
}

fn weight_files(dir: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    walk_all(dir, &mut all);
    all.into_iter()
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| WEIGHT_EXTS.iter().any(|w| e.eq_ignore_ascii_case(w)))
        })
        .collect()
}

/// parse human-formatted sizes emitted by `hf cache ls --format json` (e.g. "605.3M", "2.4G").
fn parse_hf_size(s: &str) -> u64 {
    let s = s.trim();
    let split = s
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(s.len());
    let num: f64 = s[..split].parse().unwrap_or(0.0);
    let unit = s[split..].trim().to_ascii_uppercase();
    let base: f64 = if unit.ends_with("IB") { 1024.0 } else { 1000.0 };
    let exp: i32 = match unit.chars().next().unwrap_or('B') {
        'K' => 1,
        'M' => 2,
        'G' => 3,
        'T' => 4,
        'P' => 5,
        _ => 0,
    };
    (num * base.powi(exp)) as u64
}

fn entry_size(e: &Value) -> u64 {
    e.get("size_on_disk")
        .and_then(Value::as_u64)
        .or_else(|| e.get("size").and_then(Value::as_u64))
        .or_else(|| e.get("size").and_then(Value::as_str).map(parse_hf_size))
        .unwrap_or(0)
}

fn push_repo_field(v: &Value, out: &mut BTreeSet<String>) {
    if let Some(s) = v.as_str().filter(|s| s.contains('/')) {
        out.insert(s.to_string());
    } else if let Some(s) = v.get("repo").and_then(Value::as_str) {
        out.insert(s.to_string());
    }
}

/// artifact repos registered in runtime.json (gguf, whisper .bin, vae .safetensors, etc.).
fn registry_repos(runtime: &Value) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for k in runtime
        .get("sizes")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        out.insert(k.0.clone());
    }
    for m in runtime
        .get("models")
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|o| o.values())
    {
        for key in ["repos", "rows", "components"] {
            for item in m.get(key).and_then(Value::as_array).into_iter().flatten() {
                push_repo_field(item, &mut out);
            }
        }
        for path in [
            &["base"][..],
            &["speculative"][..],
            &["readout", "head"][..],
            &["readout", "head", "rows"][..],
        ] {
            let mut cur = m;
            for k in path {
                cur = cur.get(*k).unwrap_or(&Value::Null);
            }
            push_repo_field(cur, &mut out);
        }
        for alt in m
            .get("speculative")
            .and_then(|s| s.get("alternatives"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            push_repo_field(alt, &mut out);
        }
    }
    if let Some(u) = runtime.get("unsloth") {
        push_repo_field(u, &mut out);
    }
    out
}

fn repo_name(base: &Path) -> String {
    let name = base.file_name().and_then(|n| n.to_str()).unwrap_or("");
    name.strip_prefix("models--")
        .unwrap_or(name)
        .replacen("--", "/", 1)
}

fn is_partial_blob(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| PARTIAL_SUFFIXES.iter().any(|s| n.ends_with(s)))
}

/// paths currently held open by live processes on this host (best-effort, linux `/proc`).
fn open_paths() -> BTreeSet<PathBuf> {
    let mut out = BTreeSet::new();
    #[cfg(target_os = "linux")]
    if let Ok(proc_rd) = fs::read_dir("/proc") {
        for pid_entry in proc_rd.flatten() {
            let is_pid = pid_entry
                .file_name()
                .to_str()
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
            if !is_pid {
                continue;
            }
            let Ok(fd_rd) = fs::read_dir(pid_entry.path().join("fd")) else {
                continue;
            };
            for fd in fd_rd.flatten() {
                if let Ok(target) = fs::read_link(fd.path()) {
                    if let Ok(canon) = fs::canonicalize(&target) {
                        out.insert(canon);
                    }
                    out.insert(target);
                }
            }
        }
    }
    out
}

/// find `*.incomplete` and `*.downloadInProgress` blobs under `root/models--*/blobs/`,
/// splitting stale leftovers from files currently open by an active download.
fn find_incomplete_blobs(
    root: &Path,
    skip_repos: &BTreeSet<&str>,
) -> (Vec<IncompleteBlob>, Vec<IncompleteBlob>) {
    let Ok(rd) = fs::read_dir(root) else {
        return (vec![], vec![]);
    };
    let mut found = Vec::new();
    for entry in rd.flatten() {
        let base = entry.path();
        if !base
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("models--"))
        {
            continue;
        }
        let repo_id = repo_name(&base);
        if skip_repos.contains(repo_id.as_str()) {
            continue;
        }
        let blobs = base.join("blobs");
        let Ok(brd) = fs::read_dir(&blobs) else {
            continue;
        };
        for b in brd.flatten() {
            let p = b.path();
            if !is_partial_blob(&p) {
                continue;
            }
            let Ok(meta) = fs::symlink_metadata(&p) else {
                continue;
            };
            if meta.file_type().is_file() {
                found.push(IncompleteBlob {
                    repo_id: repo_id.clone(),
                    path: p,
                    size: meta.len(),
                });
            }
        }
    }
    if found.is_empty() {
        return (vec![], vec![]);
    }
    found.sort_by(|a, b| a.repo_id.cmp(&b.repo_id).then_with(|| a.path.cmp(&b.path)));
    let open = open_paths();
    let (mut stale, mut active) = (Vec::new(), Vec::new());
    for item in found {
        let in_use = open.contains(&item.path)
            || fs::canonicalize(&item.path)
                .ok()
                .is_some_and(|c| open.contains(&c));
        if in_use {
            active.push(item);
        } else {
            stale.push(item);
        }
    }
    (stale, active)
}

fn find_repairs(root: &Path) -> Vec<Repair> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(root) else {
        return out;
    };
    let mut bases: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("models--"))
        })
        .collect();
    bases.sort();
    for base in bases {
        let bname = base
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let snapshots = base.join("snapshots");
        if !snapshots.is_dir() {
            let blobs = base.join("blobs");
            let empty_blobs = !blobs.is_dir()
                || fs::read_dir(&blobs)
                    .map(|mut d| d.next().is_none())
                    .unwrap_or(true);
            if empty_blobs {
                out.push(Repair {
                    kind: "stub",
                    path: base,
                    why: format!("{}: no snapshots and no blobs, holds nothing", bname),
                });
            }
            continue;
        }
        let revisions: BTreeSet<String> = fs::read_dir(&snapshots)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().to_str().map(String::from))
            .collect();
        let mut links = Vec::new();
        walk_all(&snapshots, &mut links);
        links.sort();
        for link in links {
            let is_link = fs::symlink_metadata(&link)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false);
            if is_link && !link.exists() {
                out.push(Repair {
                    kind: "symlink",
                    path: link,
                    why: format!("{}: points at a blob that was never fetched", bname),
                });
            }
        }
        let refs_dir = base.join("refs");
        if refs_dir.is_dir() {
            let mut rfiles = Vec::new();
            walk_all(&refs_dir, &mut rfiles);
            rfiles.sort();
            for rf in rfiles {
                if let Ok(text) = fs::read_to_string(&rf) {
                    let rev = text.trim();
                    if !revisions.contains(rev) {
                        let short: String = rev.chars().take(12).collect();
                        out.push(Repair {
                            kind: "ref",
                            path: rf,
                            why: format!(
                                "{}: names revision {}, which is not on disk",
                                bname, short
                            ),
                        });
                    }
                }
            }
        }
    }
    out
}

fn linked_blobs(snap: &Path) -> BTreeSet<PathBuf> {
    let mut files = Vec::new();
    walk_all(snap, &mut files);
    files
        .into_iter()
        .filter(|p| {
            fs::symlink_metadata(p)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
        })
        .filter_map(|p| fs::canonicalize(&p).ok())
        .collect()
}

fn find_prunable(root: &Path) -> (Vec<(PathBuf, PathBuf)>, Vec<PathBuf>) {
    let (mut superseded, mut orphans) = (Vec::new(), Vec::new());
    let Ok(rd) = fs::read_dir(root) else {
        return (superseded, orphans);
    };
    let mut bases: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("models--"))
        })
        .collect();
    bases.sort();
    for base in bases {
        let snapshots = base.join("snapshots");
        if !snapshots.is_dir() {
            continue;
        }
        let revs: BTreeMap<String, PathBuf> = fs::read_dir(&snapshots)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_dir())
            .filter_map(|e| Some((e.file_name().to_str()?.to_string(), e.path())))
            .collect();
        let refs_dir = base.join("refs");
        let mut named = BTreeSet::new();
        if refs_dir.is_dir() {
            let mut rfiles = Vec::new();
            walk_all(&refs_dir, &mut rfiles);
            for rf in rfiles {
                if let Ok(t) = fs::read_to_string(&rf) {
                    named.insert(t.trim().to_string());
                }
            }
        }
        if named.iter().any(|r| revs.contains_key(r)) {
            for (r, p) in &revs {
                if !named.contains(r) {
                    superseded.push((base.clone(), p.clone()));
                }
            }
        } else if !revs.is_empty() {
            orphans.push(base);
        }
    }
    (superseded, orphans)
}

fn unique_blobs(base: &Path, snap: &Path) -> BTreeSet<PathBuf> {
    let mut others = BTreeSet::new();
    if let Ok(rd) = fs::read_dir(base.join("snapshots")) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() && p != snap {
                others.extend(linked_blobs(&p));
            }
        }
    }
    linked_blobs(snap).difference(&others).cloned().collect()
}

fn delete_file_and_blob(symlink: &Path) {
    let blob = if fs::symlink_metadata(symlink)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
    {
        fs::canonicalize(symlink).ok()
    } else {
        None
    };
    let _ = fs::remove_file(symlink);
    if let Some(b) = blob.filter(|b| b.is_file())
        && let Err(e) = fs::remove_file(&b)
    {
        eprintln!("!!! could not remove blob {}: {}", b.display(), e);
    }
}

fn confirm(prompt: &str) -> bool {
    if !io::stdin().is_terminal() {
        println!("\nnot a tty; pass --yes to proceed without asking");
        return false;
    }
    print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => {
            println!("\nnot a tty; pass --yes to proceed without asking");
            false
        }
        Ok(_) => matches!(line.trim().to_ascii_lowercase().as_str(), "" | "y" | "yes"),
    }
}

fn do_repair(root: &Path, yes: bool, dry_run: bool) -> Result<u8, String> {
    let repairs = find_repairs(root);
    if repairs.is_empty() {
        println!("nothing to repair under {}", root.display());
        return Ok(0);
    }
    println!(
        "Found {} unlistable pointer(s) under {}:",
        repairs.len(),
        root.display()
    );
    for r in &repairs {
        println!("  {:<8} {}", r.kind, r.why);
        println!("           {}", r.path.display());
    }
    if dry_run || (!yes && !confirm("\nRemove them? [Y/n]: ")) {
        return Ok(0);
    }
    for r in &repairs {
        let res = if r.kind == "stub" {
            fs::remove_dir_all(&r.path)
        } else {
            fs::remove_file(&r.path)
        };
        match res {
            Ok(()) => println!(">>> removed {}", r.path.display()),
            Err(e) => eprintln!("!!! could not remove {}: {}", r.path.display(), e),
        }
    }
    Ok(0)
}

fn hf_cache_entries() -> Result<Vec<Value>, String> {
    let out = Command::new(HF_BIN)
        .args(["cache", "ls", "--revisions", "--format", "json"])
        .output()
        .map_err(|e| format!("failed to run {}: {}", HF_BIN, e))?;
    if !out.status.success() {
        return Err(format!(
            "hf cache ls failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("hf cache ls json: {}", e))
}

struct RepoEntry {
    repo_id: String,
    repo_type: String,
    size_on_disk: u64,
    snapshots: Vec<PathBuf>,
}

pub fn run(argv: &[String]) -> Result<u8, String> {
    let (mut yes, mut dry_run, mut repair) = (false, false, false);
    let (mut config, mut swap, mut data) = (None, None, None);
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-y" | "--yes" => yes = true,
            "--dry-run" => dry_run = true,
            "--repair" => repair = true,
            "--config" => config = Some(PathBuf::from(it.next().ok_or("--config takes a value")?)),
            "--swap" => swap = Some(PathBuf::from(it.next().ok_or("--swap takes a value")?)),
            "--data" => data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "-h" | "--help" => {
                println!(
                    "usage: aimbot cleanup [--config FILE | --swap FILE] [-y] [--dry-run] [--repair]"
                );
                return Ok(0);
            }
            other => return Err(format!("unknown argument {}", other)),
        }
    }

    let root = cache::hub_root();
    if repair {
        return do_repair(&root, yes, dry_run);
    }

    let doc = load_swap_doc(config, swap, data.as_deref())?;
    let refs = aimbot_core::refs::from_swap(&doc, None).unwrap_or_default();
    let mut managed = load_runtime(data.as_deref())
        .map(|rt| registry_repos(&rt))
        .unwrap_or_default();
    managed.extend(aimbot_core::refs::all_repos(&doc));
    let entries = hf_cache_entries()?;

    let mut by_repo: BTreeMap<String, RepoEntry> = BTreeMap::new();
    for e in entries {
        let Some(snap_s) = e.get("snapshot_path").and_then(Value::as_str) else {
            continue;
        };
        let Some(repo_id) = e.get("repo_id").and_then(Value::as_str) else {
            continue;
        };
        let snap = PathBuf::from(snap_s);
        if gguf_files(&snap).is_empty() && !managed.contains(repo_id) {
            continue;
        }
        let rtype = e
            .get("repo_type")
            .and_then(Value::as_str)
            .unwrap_or("model");
        let sz = entry_size(&e);
        let slot = by_repo
            .entry(repo_id.to_string())
            .or_insert_with(|| RepoEntry {
                repo_id: repo_id.to_string(),
                repo_type: rtype.to_string(),
                size_on_disk: 0,
                snapshots: vec![],
            });
        slot.size_on_disk += sz;
        slot.snapshots.push(snap);
    }

    let (mut full_keep, mut full_delete, mut partial) = (Vec::new(), Vec::new(), Vec::new());
    for (repo_id, entry) in by_repo {
        match refs.get(&repo_id) {
            None => full_delete.push(entry),
            Some(frags) if frags.is_empty() || frags.contains("") => full_keep.push(entry),
            Some(frags) => {
                let mut stale = Vec::new();
                for snap in &entry.snapshots {
                    let mut keep = BTreeSet::new();
                    for f in frags {
                        let ref_s = format!("{}:{}", repo_id, f);
                        let (matched, _) = cache::locate_all_in(&ref_s, Some(snap));
                        keep.extend(matched);
                    }
                    let ggufs = gguf_files(snap);
                    let candidates = if ggufs.is_empty() {
                        weight_files(snap)
                    } else {
                        ggufs
                    };
                    for g in candidates {
                        if !keep.contains(&g) {
                            stale.push(g);
                        }
                    }
                }
                if stale.is_empty() {
                    full_keep.push(entry);
                } else {
                    partial.push((entry, stale));
                }
            }
        }
    }

    let deleted_ids: BTreeSet<&str> = full_delete.iter().map(|e| e.repo_id.as_str()).collect();
    let (all_superseded, orphans) = find_prunable(&root);
    let superseded: Vec<(PathBuf, PathBuf)> = all_superseded
        .into_iter()
        .filter(|(b, _)| !deleted_ids.contains(repo_name(b).as_str()))
        .collect();
    let (incomplete_stale, incomplete_active) = find_incomplete_blobs(&root, &deleted_ids);

    let stale_links = links::find_stale_links(&doc);
    println!("managed repos to keep (fully): {}", full_keep.len());
    println!("managed repos with stale files to prune: {}", partial.len());
    println!("managed repos to delete: {}", full_delete.len());
    if !incomplete_stale.is_empty() {
        let total: u64 = incomplete_stale.iter().map(|b| b.size).sum();
        println!(
            "incomplete blobs to prune: {} ({})",
            incomplete_stale.len(),
            format_size(total)
        );
    }
    if !incomplete_active.is_empty() {
        let total: u64 = incomplete_active.iter().map(|b| b.size).sum();
        println!(
            "kept (active download): {} incomplete blob(s) ({})",
            incomplete_active.len(),
            format_size(total)
        );
    }
    if !stale_links.is_empty() {
        println!("stale model symlinks to prune: {}", stale_links.len());
    }
    if !orphans.is_empty() {
        let names: Vec<String> = orphans.iter().map(|b| repo_name(b)).collect();
        println!("\nkept, no ref names any revision of: {}", names.join(", "));
    }
    if full_delete.is_empty()
        && partial.is_empty()
        && superseded.is_empty()
        && incomplete_stale.is_empty()
        && stale_links.is_empty()
    {
        println!("\nnothing to delete");
        return Ok(0);
    }
    if !full_delete.is_empty() {
        let total: u64 = full_delete.iter().map(|e| e.size_on_disk).sum();
        println!("\nwould delete repos ({}):", format_size(total));
        for e in &full_delete {
            println!("  {} ({})", e.repo_id, format_size(e.size_on_disk));
        }
    }
    if !partial.is_empty() {
        println!("\nwould prune stale files:");
        for (e, stale) in &partial {
            for f in stale {
                let name = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
                println!("  {}: {}", e.repo_id, name);
            }
        }
    }
    if !incomplete_stale.is_empty() {
        let total: u64 = incomplete_stale.iter().map(|b| b.size).sum();
        println!("\nwould prune incomplete blobs ({}):", format_size(total));
        for b in &incomplete_stale {
            let name = b.path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            println!("  {}: {} ({})", b.repo_id, name, format_size(b.size));
        }
    }
    if !stale_links.is_empty() {
        println!("\nwould prune stale symlinks:");
        for p in &stale_links {
            println!("  {}", p.display());
        }
    }
    if dry_run || (!yes && !confirm("\nProceed with deletion? [Y/n]: ")) {
        return Ok(0);
    }
    for e in &full_delete {
        let target = format!("{}/{}", e.repo_type, e.repo_id);
        println!(">>> deleting {} ...", target);
        let status = Command::new(HF_BIN)
            .args(["cache", "rm", &target, "-y"])
            .status()
            .map_err(|err| format!("failed to run {}: {}", HF_BIN, err))?;
        if !status.success() {
            eprintln!("!!! failed to delete {}", target);
        }
    }
    for (e, stale) in &partial {
        println!(">>> pruning {} ({} file(s))", e.repo_id, stale.len());
        for f in stale {
            delete_file_and_blob(f);
        }
    }
    if !incomplete_stale.is_empty() {
        let total: u64 = incomplete_stale.iter().map(|b| b.size).sum();
        println!(
            ">>> pruning {} incomplete blob(s) ({})",
            incomplete_stale.len(),
            format_size(total)
        );
        for b in &incomplete_stale {
            if let Err(e) = fs::remove_file(&b.path) {
                eprintln!(
                    "!!! could not remove incomplete blob {}: {}",
                    b.path.display(),
                    e
                );
            }
        }
    }
    for (base, snap) in &superseded {
        if snap.is_dir() {
            let gone = unique_blobs(base, snap);
            let _ = fs::remove_dir_all(snap);
            for b in gone {
                let _ = fs::remove_file(&b);
            }
        }
    }
    let after_links = links::find_stale_links(&doc);
    if !after_links.is_empty() {
        let dir = links::models_dir_for(&doc);
        links::remove_links_and_empty_dirs(&dir, &after_links);
    }
    Ok(0)
}
