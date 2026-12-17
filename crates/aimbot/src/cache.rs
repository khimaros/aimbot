//! native huggingface hub cache resolution for `aimbot locate` and `aimbot link`.
//!
//! reads the on-disk cache layout first (`models--owner--name/snapshots/<rev>`)
//! so one dangling symlink elsewhere in a repo never causes `hf cache ls` to
//! hide files that are already complete on disk.

use serde_json::Value;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HF_BIN: &str = "hf";
const MMPROJ_GLOB: &str = "mmproj*";
const WEIGHT_SUFFIXES: [&str; 3] = [".gguf", ".safetensors", ".bin"];
const DRAFT_SIDECAR_PREFIXES: [&str; 4] = ["dspark-", "dflash-", "mtp-", "eagle3-"];

pub const EXIT_MISSING: u8 = 1;
pub const EXIT_INCOMPLETE: u8 = 2;
pub const EXIT_AMBIGUOUS: u8 = 3;
pub const EXIT_PARTIAL: u8 = 4;

/// outcome of resolving one `owner/repo[:fragment]` ref to a single local file.
#[derive(Debug)]
pub enum Locate {
    Found(PathBuf),
    Missing,
    Incomplete,
    Ambiguous(Vec<String>),
    Partial {
        declared: usize,
        missing: Vec<usize>,
    },
}

/// where the hub cache lives, matching huggingface_hub's precedence.
pub fn hub_root() -> PathBuf {
    if let Some(p) = std::env::var_os("HF_HUB_CACHE").filter(|v| !v.is_empty()) {
        return PathBuf::from(p);
    }
    if let Some(p) = std::env::var_os("HF_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(p).join("hub");
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(".cache/huggingface/hub")
}

/// find a repo's snapshot directory directly on disk.
pub fn scan_snapshot(repo_base: &str) -> Option<PathBuf> {
    let base = hub_root().join(format!("models--{}", repo_base.replace('/', "--")));
    let snapshots = base.join("snapshots");
    if !snapshots.is_dir() {
        return None;
    }
    let main_ref = base.join("refs/main");
    if let Ok(rev) = fs::read_to_string(main_ref) {
        let pinned = snapshots.join(rev.trim());
        if pinned.is_dir() {
            return Some(pinned);
        }
    }
    let mut dirs: Vec<(std::time::SystemTime, PathBuf)> = fs::read_dir(&snapshots)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .map(|p| {
            let mtime = p
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            (mtime, p)
        })
        .collect();
    dirs.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    dirs.into_iter().next().map(|(_, p)| p)
}

/// fallback snapshot lookup via `hf cache ls` when the default disk layout has none.
fn find_snapshot_via_hf(repo_base: &str) -> Option<PathBuf> {
    let out = Command::new(HF_BIN)
        .args(["cache", "ls", "--revisions", "--format", "json"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let entries: Vec<Value> = serde_json::from_slice(&out.stdout).ok()?;
    entries
        .iter()
        .find(|e| e.get("repo_id").and_then(Value::as_str) == Some(repo_base))
        .and_then(|e| e.get("snapshot_path").and_then(Value::as_str))
        .map(PathBuf::from)
}

/// case-insensitive glob match supporting `*` and `?`.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_ascii_lowercase().chars().collect();
    let t: Vec<char> = text.to_ascii_lowercase().chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut match_ti) = (None, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            pi += 1;
            match_ti = ti;
        } else if let Some(s) = star {
            pi = s + 1;
            match_ti += 1;
            ti = match_ti;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_dir() {
            collect_files(&path, out);
        } else if meta.file_type().is_file() || meta.file_type().is_symlink() {
            out.push(path);
        }
    }
}

fn as_glob(fragment: &str) -> String {
    if fragment.contains('*') {
        fragment.to_string()
    } else {
        format!("*{}*", fragment)
    }
}

fn iglob(snapshot: &Path, pattern: &str) -> Vec<PathBuf> {
    let mut all = Vec::new();
    collect_files(snapshot, &mut all);
    let mut matched: Vec<PathBuf> = all
        .into_iter()
        .filter(|p| {
            let name = p.file_name().and_then(OsStr::to_str).unwrap_or("");
            let mut haystacks = vec![name.to_string()];
            if let Some(parent) = p.parent().filter(|par| *par != snapshot) {
                if let Some(pname) = parent.file_name().and_then(OsStr::to_str) {
                    haystacks.push(pname.to_string());
                }
                if let Ok(rel) = p.strip_prefix(snapshot) {
                    haystacks.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
            haystacks.iter().any(|h| glob_match(pattern, h))
        })
        .collect();
    matched.sort();
    matched
}

fn is_mmproj(p: &Path) -> bool {
    p.file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|n| n.starts_with("mmproj"))
}

fn is_weight(p: &Path) -> bool {
    let name = p
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    WEIGHT_SUFFIXES.iter().any(|s| name.ends_with(s))
}

/// whether a fragment is an auto-emitted root draft sidecar glob (`dspark-*`, `mtp-*`, etc.).
pub fn is_draft_sidecar_glob(fragment: &str) -> bool {
    let lower = fragment.to_ascii_lowercase();
    !lower.contains('/')
        && lower.ends_with('*')
        && DRAFT_SIDECAR_PREFIXES.iter().any(|p| lower.starts_with(p))
}

/// whether a fragment is the auto-emitted `mmproj` sidecar token.
pub fn is_mmproj_fragment(fragment: &str) -> bool {
    fragment.eq_ignore_ascii_case("mmproj")
}

/// relative `/` paths of all files currently present in a repo's cached snapshot.
pub fn cached_rel_files(repo_base: &str) -> Vec<String> {
    let Some(snapshot) = scan_snapshot(repo_base) else {
        return vec![];
    };
    let mut all = Vec::new();
    collect_files(&snapshot, &mut all);
    let mut out: Vec<String> = all
        .into_iter()
        .filter_map(|p| {
            p.strip_prefix(&snapshot)
                .ok()
                .map(|rel| rel.to_string_lossy().replace('\\', "/"))
        })
        .collect();
    out.sort();
    out
}

fn resolve_primary(snapshot: &Path, quant: Option<&str>) -> Vec<PathBuf> {
    let Some(quant) = quant.filter(|q| !q.is_empty()) else {
        let mut items: Vec<PathBuf> = fs::read_dir(snapshot)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        items.sort();
        return items;
    };
    let matches = iglob(snapshot, &as_glob(quant));
    if quant.to_ascii_lowercase().starts_with("mmproj") {
        return matches
            .into_iter()
            .filter(|p| is_mmproj(p) && p.parent() == Some(snapshot))
            .collect();
    }
    if is_draft_sidecar_glob(quant) {
        return matches
            .into_iter()
            .filter(|p| {
                p.parent() == Some(snapshot)
                    && p.extension()
                        .and_then(OsStr::to_str)
                        .is_some_and(|e| e.eq_ignore_ascii_case("gguf"))
            })
            .collect();
    }
    let primary: Vec<PathBuf> = matches.into_iter().filter(|p| !is_mmproj(p)).collect();
    let weights: Vec<PathBuf> = primary.iter().filter(|p| is_weight(p)).cloned().collect();
    if weights.is_empty() { primary } else { weights }
}

/// parse `<stem>-00001-of-00004.<ext>` into `(stem, part, declared)`.
fn parse_shard(name: &str) -> Option<(&str, usize, usize)> {
    let dot = name.rfind('.')?;
    if dot + 1 >= name.len() {
        return None;
    }
    let body = &name[..dot];
    if body.len() < 15 {
        return None;
    }
    let suffix = &body[body.len() - 15..];
    let bytes = suffix.as_bytes();
    if bytes[0] != b'-' || &bytes[6..10] != b"-of-" {
        return None;
    }
    let part: usize = std::str::from_utf8(&bytes[1..6]).ok()?.parse().ok()?;
    let total: usize = std::str::from_utf8(&bytes[10..15]).ok()?.parse().ok()?;
    Some((&body[..body.len() - 15], part, total))
}

fn shard_set(files: &[PathBuf]) -> Option<(Vec<(usize, PathBuf)>, usize)> {
    let mut out = Vec::with_capacity(files.len());
    let mut family: Option<(&str, usize)> = None;
    for p in files {
        let name = p.file_name().and_then(OsStr::to_str)?;
        let (stem, part, declared) = parse_shard(name)?;
        match family {
            Some(prev) if prev != (stem, declared) => return None,
            None => family = Some((stem, declared)),
            _ => {}
        }
        out.push((part, p.clone()));
    }
    out.sort_by_key(|(i, _)| *i);
    Some((out, family?.1))
}

fn is_complete(files: &[PathBuf]) -> bool {
    for f in files {
        let Ok(blob) = fs::canonicalize(f) else {
            return false;
        };
        let in_blobs = blob
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|n| n == OsStr::new("blobs"));
        if in_blobs {
            let mut inc = blob.as_os_str().to_os_string();
            inc.push(".incomplete");
            if Path::new(&inc).exists() {
                return false;
            }
        }
    }
    true
}

/// resolve `owner/repo[:fragment]` to one file, handling shard sets and completeness.
pub fn locate_single(ref_str: &str) -> Locate {
    locate_single_in(ref_str, None)
}

/// resolve `owner/repo[:fragment]` against an optional explicit snapshot dir.
pub fn locate_single_in(ref_str: &str, snapshot_dir: Option<&Path>) -> Locate {
    let (repo_base, quant) = match ref_str.split_once(':') {
        Some((r, q)) => (r, Some(q)),
        None => (ref_str, None),
    };
    let snapshot = snapshot_dir
        .map(PathBuf::from)
        .or_else(|| scan_snapshot(repo_base))
        .or_else(|| find_snapshot_via_hf(repo_base));
    let Some(snapshot) = snapshot.filter(|s| s.exists()) else {
        return Locate::Missing;
    };
    let primary = resolve_primary(&snapshot, quant);
    if primary.is_empty() {
        return Locate::Missing;
    }
    if primary.len() == 1 {
        return if is_complete(&primary) {
            Locate::Found(primary.into_iter().next().unwrap())
        } else {
            Locate::Incomplete
        };
    }
    let Some((shards, declared)) = shard_set(&primary) else {
        let names = primary
            .iter()
            .filter_map(|p| p.file_name().and_then(OsStr::to_str).map(String::from))
            .collect();
        return Locate::Ambiguous(names);
    };
    let have: BTreeSet<usize> = shards.iter().map(|(i, _)| *i).collect();
    let missing: Vec<usize> = (1..=declared).filter(|n| !have.contains(n)).collect();
    if !missing.is_empty() {
        return Locate::Partial { declared, missing };
    }
    let all: Vec<PathBuf> = shards.iter().map(|(_, p)| p.clone()).collect();
    if !is_complete(&all) {
        return Locate::Incomplete;
    }
    let first = shards[0].1.clone();
    let name = first.file_name().and_then(OsStr::to_str).unwrap_or("");
    eprintln!(
        ">>> {} is {} shards; {} carries the rest by name",
        ref_str, declared, name
    );
    Locate::Found(first)
}

/// resolve all matching files (primary + mmproj sidecars) in a snapshot.
pub fn locate_all_in(ref_str: &str, snapshot_dir: Option<&Path>) -> (Vec<PathBuf>, bool) {
    let (repo_base, quant) = match ref_str.split_once(':') {
        Some((r, q)) => (r, Some(q)),
        None => (ref_str, None),
    };
    let snapshot = snapshot_dir
        .map(PathBuf::from)
        .or_else(|| scan_snapshot(repo_base))
        .or_else(|| find_snapshot_via_hf(repo_base));
    let Some(snapshot) = snapshot.filter(|s| s.exists()) else {
        return (vec![], false);
    };
    let primary = resolve_primary(&snapshot, quant);
    if primary.is_empty() {
        return (vec![], false);
    }
    let mut files = primary;
    if let Some(q) =
        quant.filter(|q| !q.is_empty() && !q.to_ascii_lowercase().starts_with("mmproj"))
    {
        let _ = q;
        files.extend(iglob(&snapshot, MMPROJ_GLOB));
    }
    let complete = is_complete(&files);
    (files, complete)
}

fn ci_pattern(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                format!("[{}{}]", c.to_ascii_uppercase(), c.to_ascii_lowercase())
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// case-insensitive `--include` globs for `hf download`, since hf's fnmatch is case-sensitive.
///
/// llama.cpp only auto-loads sidecars (`mmproj`, `dspark-*`, `mtp-*`, `dflash-*`,
/// `eagle3-*`) from the repo root or a directory prefix of the primary model (which
/// the primary quant pattern already covers), so auto-sidecars stay root-only `.gguf`
/// and never pull sibling archive folders like `dspark/` or `MTP/`.
pub fn includes_for(fragment: &str) -> Vec<String> {
    if is_mmproj_fragment(fragment) {
        return vec![format!("{}*.gguf", ci_pattern(fragment))];
    }
    if is_draft_sidecar_glob(fragment) {
        return vec![format!("{}.gguf", ci_pattern(fragment))];
    }
    let pat = ci_pattern(fragment);
    if fragment.contains('*') {
        if fragment.contains('/') {
            vec![pat]
        } else {
            vec![pat.clone(), format!("*/{}", pat)]
        }
    } else {
        vec![format!("*{}*", pat)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob_handles_case_and_wildcards() {
        assert!(glob_match("*q8_0*", "Model-Q8_0.gguf"));
        assert!(glob_match("mtp-*", "MTP-head.gguf"));
        assert!(!glob_match("mtp-*", "Model-MTP-Q8_0.gguf"));
    }

    #[test]
    fn shard_parser_extracts_stem_and_counts() {
        assert_eq!(
            parse_shard("Model-UD-IQ4_XS-00001-of-00003.gguf"),
            Some(("Model-UD-IQ4_XS", 1, 3))
        );
        assert_eq!(parse_shard("Model-Q8_0.gguf"), None);
    }
}
