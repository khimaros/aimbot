//! `aimbot link`: maintain deterministic symlinks under `models_dir` pointing
//! at cached huggingface hub snapshot files so servers launch directly without
//! a runtime wrapper.

use crate::cache::{self, Locate};
use crate::load_swap_doc;
use aimbot_core::links::{DEFAULT_MODELS_REL, MODELS_DIR_MACRO, link_rel, shard_siblings};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(unix)]
fn symlink_file(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn symlink_file(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_file(target, link)
}

/// resolve the host's symlink root directory.
pub fn models_dir_for(doc: &Value) -> PathBuf {
    if let Some(p) = std::env::var_os("AIMBOT_MODELS_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(p);
    }
    if let Some(s) = doc
        .get("macros")
        .and_then(|m| m.get(MODELS_DIR_MACRO))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty() && !s.contains("${"))
    {
        return PathBuf::from(s);
    }
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(xdg).join("aimbot/models");
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(DEFAULT_MODELS_REL)
}

fn atomic_symlink(target: &Path, link: &Path) -> Result<bool, String> {
    if fs::read_link(link).ok().as_deref() == Some(target) {
        return Ok(false);
    }
    let parent = link
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("{}: {}", parent.display(), e))?;
    let name = link.file_name().and_then(|n| n.to_str()).unwrap_or("link");
    let tmp = parent.join(format!(".aimbot-{}-{}.tmp", std::process::id(), name));
    let _ = fs::remove_file(&tmp);
    symlink_file(target, &tmp).map_err(|e| format!("{}: {}", tmp.display(), e))?;
    if let Err(e) = fs::rename(&tmp, link) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("{}: {}", link.display(), e));
    }
    Ok(true)
}

/// create or update symlinks for every `${models_dir}/...` ref in `doc`.
/// returns `(updated, unchanged, missing_messages)`.
pub fn sync_links(doc: &Value) -> Result<(usize, usize, Vec<String>), String> {
    let dir = models_dir_for(doc);
    let refs = aimbot_core::refs::link_refs_from_swap(doc);
    let (mut updated, mut unchanged) = (0usize, 0usize);
    let mut missing = Vec::new();
    for (repo, frag) in refs {
        for sib in shard_siblings(&frag) {
            let link_path = dir.join(link_rel(&repo, &sib));
            let target = if sib.is_empty() {
                match cache::scan_snapshot(&repo) {
                    Some(p) => Ok(p),
                    None => Err(format!("{}: not cached", repo)),
                }
            } else {
                let spec = format!("{}:{}", repo, sib);
                match cache::locate_single(&spec) {
                    Locate::Found(p) => Ok(p),
                    Locate::Missing => Err(format!("{}: not cached", spec)),
                    Locate::Incomplete => Err(format!("{}: incomplete download in cache", spec)),
                    Locate::Ambiguous(names) => Err(format!(
                        "{}: matches {} files ({})",
                        spec,
                        names.len(),
                        names.join(", ")
                    )),
                    Locate::Partial { declared, missing } => Err(format!(
                        "{}: missing {} of {} shards",
                        spec,
                        missing.len(),
                        declared
                    )),
                }
            };
            match target {
                Ok(t) => {
                    if atomic_symlink(&t, &link_path)? {
                        updated += 1;
                    } else {
                        unchanged += 1;
                    }
                }
                Err(msg) => missing.push(msg),
            }
        }
    }
    Ok((updated, unchanged, missing))
}

fn walk_symlinks(dir: &Path, skip_audiocpp: bool, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        if skip_audiocpp && p.file_name().and_then(|n| n.to_str()) == Some("audiocpp") {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&p) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            out.push(p);
        } else if meta.file_type().is_dir() {
            walk_symlinks(&p, false, out);
        }
    }
}

/// symlinks under `models_dir` that are unreferenced by `doc` or dangling.
pub fn find_stale_links(doc: &Value) -> Vec<PathBuf> {
    let dir = models_dir_for(doc);
    if !dir.is_dir() {
        return vec![];
    }
    let dir_ref = dir.as_path();
    let want: BTreeSet<PathBuf> = aimbot_core::refs::link_refs_from_swap(doc)
        .into_iter()
        .flat_map(|(repo, frag)| {
            shard_siblings(&frag)
                .into_iter()
                .map(move |sib| dir_ref.join(link_rel(&repo, &sib)))
        })
        .collect();
    let mut all = Vec::new();
    walk_symlinks(&dir, true, &mut all);
    all.sort();
    all.into_iter()
        .filter(|p| !want.contains(p) || !p.exists())
        .collect()
}

/// remove stale symlinks and any parent directories that become empty under `root`.
pub fn remove_links_and_empty_dirs(root: &Path, stale: &[PathBuf]) {
    for p in stale {
        let _ = fs::remove_file(p);
        let mut cur = p.parent();
        while let Some(d) = cur {
            if d == root || !d.starts_with(root) {
                break;
            }
            if fs::remove_dir(d).is_err() {
                break;
            }
            cur = d.parent();
        }
    }
}

pub fn run(argv: &[String]) -> Result<u8, String> {
    let (mut config, mut swap, mut data, mut prune) = (None, None, None, false);
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--config" => config = Some(PathBuf::from(it.next().ok_or("--config takes a value")?)),
            "--swap" => swap = Some(PathBuf::from(it.next().ok_or("--swap takes a value")?)),
            "--data" => data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "--prune" => prune = true,
            "-h" | "--help" => {
                println!(
                    "usage: aimbot link [--config FILE | --swap FILE] [--data FILE] [--prune]"
                );
                return Ok(0);
            }
            other => return Err(format!("unknown argument {}", other)),
        }
    }
    let doc = load_swap_doc(config, swap, data.as_deref())?;
    let (updated, unchanged, missing) = sync_links(&doc)?;
    if prune {
        let dir = models_dir_for(&doc);
        let stale = find_stale_links(&doc);
        remove_links_and_empty_dirs(&dir, &stale);
        if !stale.is_empty() {
            println!("pruned {} stale symlink(s)", stale.len());
        }
    }
    for m in &missing {
        eprintln!("!!! {}", m);
    }
    println!(
        "links: {} updated, {} current, {} missing",
        updated,
        unchanged,
        missing.len()
    );
    Ok(if missing.is_empty() { 0 } else { 1 })
}
