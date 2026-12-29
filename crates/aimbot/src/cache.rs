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
const SIDECAR_MMPROJ: &str = "mmproj";
const WEIGHT_SUFFIXES: [&str; 3] = [".gguf", ".safetensors", ".bin"];
const GGUF_FILE_SUFFIX: &str = ".gguf_file";
const DRAFT_SIDECAR_PREFIXES: [&str; 4] = ["dspark-", "dflash-", "mtp-", "eagle3-"];
const AUX_DIRS: [&str; 6] = ["engram", "ngram", "mtp", "dflash", "dspark", "eagle3"];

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

fn rel_matches_glob(rel: &str, pattern: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    if glob_match(pattern, name) {
        return true;
    }
    if let Some((parent, _)) = rel.rsplit_once('/') {
        let pname = parent.rsplit('/').next().unwrap_or(parent);
        if glob_match(pattern, pname) || glob_match(pattern, rel) {
            return true;
        }
    }
    false
}

fn dir_parts(path: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = path.split('/').collect();
    parts.pop();
    parts
}

fn is_mmproj_name(rel: &str) -> bool {
    rel.rsplit('/')
        .next()
        .unwrap_or(rel)
        .to_ascii_lowercase()
        .contains(SIDECAR_MMPROJ)
}

fn is_draft_sidecar_name(rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel).to_ascii_lowercase();
    DRAFT_SIDECAR_PREFIXES.iter().any(|p| name.starts_with(p))
}

fn is_sidecar_name(rel: &str) -> bool {
    is_mmproj_name(rel) || is_draft_sidecar_name(rel)
}

fn is_aux_dir_path(rel: &str) -> bool {
    dir_parts(rel)
        .iter()
        .any(|d| AUX_DIRS.iter().any(|a| d.eq_ignore_ascii_case(a)))
}

fn is_gguf_file_ext(rel: &str) -> bool {
    rel.to_ascii_lowercase().ends_with(GGUF_FILE_SUFFIX)
}

fn is_weight_rel(rel: &str) -> bool {
    let lower = rel.to_ascii_lowercase();
    WEIGHT_SUFFIXES.iter().any(|s| lower.ends_with(s))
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
    fragment.eq_ignore_ascii_case(SIDECAR_MMPROJ)
}

/// `(keyword, is_draft)` for an auto-emitted sidecar fragment (`mmproj`, `dspark-*`, etc.).
pub fn sidecar_keyword(frag: &str) -> Option<(&'static str, bool)> {
    if is_mmproj_fragment(frag) {
        return Some((SIDECAR_MMPROJ, false));
    }
    if !is_draft_sidecar_glob(frag) {
        return None;
    }
    let lower = frag.to_ascii_lowercase();
    DRAFT_SIDECAR_PREFIXES
        .iter()
        .find(|kw| lower.starts_with(**kw))
        .map(|kw| (*kw, true))
}

/// relative `/` paths of all files present in a snapshot directory.
pub fn snapshot_rel_files(snapshot: &Path) -> Vec<String> {
    let mut all = Vec::new();
    collect_files(snapshot, &mut all);
    let mut out: Vec<String> = all
        .into_iter()
        .filter_map(|p| {
            p.strip_prefix(snapshot)
                .ok()
                .map(|rel| rel.to_string_lossy().replace('\\', "/"))
        })
        .collect();
    out.sort();
    out
}

/// relative `/` paths of all files currently present in a repo's cached snapshot.
pub fn cached_rel_files(repo_base: &str) -> Vec<String> {
    scan_snapshot(repo_base)
        .map(|snap| snapshot_rel_files(&snap))
        .unwrap_or_default()
}

/// mirror llama.cpp's `extract_quant_bits`: first digit run inside the quant token.
fn extract_quant_bits(name: &str) -> i32 {
    let base = name.rsplit('/').next().unwrap_or(name);
    let stem = base
        .strip_suffix(".gguf")
        .or_else(|| base.strip_suffix(".GGUF"))
        .unwrap_or(base);
    let stem = if stem.len() > 15 && &stem.as_bytes()[stem.len() - 9..stem.len() - 5] == b"-of-" {
        &stem[..stem.len() - 15]
    } else {
        stem
    };
    let stem = stem
        .strip_suffix("_Old")
        .or_else(|| stem.strip_suffix("_old"))
        .unwrap_or(stem);
    let token = stem
        .rsplit('-')
        .find(|t| t.bytes().any(|b| b.is_ascii_digit()))
        .unwrap_or(stem);
    let digits: String = token
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse::<i32>().unwrap_or(0)
}

/// pick the single sidecar gguf llama.cpp's `find_best_sibling` loads for `(model_dir, tag)`.
pub fn best_sibling(
    candidates: &[String],
    model_dir: &[&str],
    tag: &str,
    keyword: &str,
    is_draft: bool,
) -> Option<String> {
    let model_bits = extract_quant_bits(tag);
    let tag_needle = format!("-{}.", tag.to_ascii_uppercase());
    let mut best: Option<(usize, bool, bool, i32, String)> = None;
    for path in candidates {
        let lower = path.to_ascii_lowercase();
        let name = lower.rsplit('/').next().unwrap_or(&lower);
        let name_matches = if is_draft {
            name.starts_with(keyword)
        } else {
            name.contains(keyword)
        };
        if !lower.ends_with(".gguf") || !name_matches {
            continue;
        }
        let sib_dir = dir_parts(path);
        if sib_dir.len() > model_dir.len() || model_dir[..sib_dir.len()] != sib_dir[..] {
            continue;
        }
        let depth = sib_dir.len();
        let exact = is_draft && !tag.is_empty() && path.to_ascii_uppercase().contains(&tag_needle);
        let not_old = !lower.ends_with("_old.gguf");
        let neg_diff = -(extract_quant_bits(path) - model_bits).abs();
        let key = (depth, exact, not_old, neg_diff);
        if best.as_ref().is_none_or(|b| key > (b.0, b.1, b.2, b.3)) {
            best = Some((depth, exact, not_old, neg_diff, path.clone()));
        }
    }
    best.map(|b| b.4)
}

/// match relative repo paths for a single fragment, excluding auxiliary dirs,
/// sidecars, and `.gguf_file` entries unless explicitly named by the fragment.
pub fn match_primary_paths(all_files: &[String], fragment: &str) -> Vec<String> {
    if fragment.is_empty() {
        return all_files.to_vec();
    }
    let lower = fragment.to_ascii_lowercase();
    let pat = as_glob(fragment);
    if fragment.contains('/') {
        return all_files
            .iter()
            .filter(|rel| glob_match(&pat, rel))
            .cloned()
            .collect();
    }
    if lower.starts_with(SIDECAR_MMPROJ) {
        return all_files
            .iter()
            .filter(|rel| {
                !rel.contains('/')
                    && is_mmproj_name(rel)
                    && !is_gguf_file_ext(rel)
                    && rel_matches_glob(rel, &pat)
            })
            .cloned()
            .collect();
    }
    if is_draft_sidecar_glob(fragment)
        || DRAFT_SIDECAR_PREFIXES.iter().any(|p| lower.starts_with(p))
    {
        return all_files
            .iter()
            .filter(|rel| {
                !rel.contains('/')
                    && rel.to_ascii_lowercase().ends_with(".gguf")
                    && rel_matches_glob(rel, &pat)
            })
            .cloned()
            .collect();
    }
    if lower.ends_with(GGUF_FILE_SUFFIX) {
        return all_files
            .iter()
            .filter(|rel| rel_matches_glob(rel, &pat))
            .cloned()
            .collect();
    }
    let primary: Vec<String> = all_files
        .iter()
        .filter(|rel| {
            rel_matches_glob(rel, &pat)
                && !is_sidecar_name(rel)
                && !is_aux_dir_path(rel)
                && !is_gguf_file_ext(rel)
        })
        .cloned()
        .collect();
    let weights: Vec<String> = primary
        .iter()
        .filter(|rel| is_weight_rel(rel))
        .cloned()
        .collect();
    if weights.is_empty() { primary } else { weights }
}

/// select the exact relative paths in `all_files` needed to satisfy `frags`,
/// narrowing auto-sidecars (`mmproj`, `dspark-*`, etc.) via `best_sibling`.
pub fn select_files(all_files: &[String], frags: &[String]) -> BTreeSet<String> {
    let sidecars: Vec<(&'static str, bool)> =
        frags.iter().filter_map(|f| sidecar_keyword(f)).collect();
    let primaries: Vec<&str> = frags
        .iter()
        .filter(|f| !f.is_empty() && sidecar_keyword(f).is_none())
        .map(String::as_str)
        .collect();
    let mut selected = BTreeSet::new();
    let mut primary_ctx: Vec<(&str, String)> = Vec::new();
    for p in &primaries {
        let matched = match_primary_paths(all_files, p);
        if !is_sidecar_name(p) {
            let first = matched.first().cloned().unwrap_or_default();
            primary_ctx.push((*p, first));
        }
        selected.extend(matched);
    }
    for (kw, is_draft) in sidecars {
        if primary_ctx.is_empty() {
            if let Some(w) = best_sibling(all_files, &[], "", kw, is_draft) {
                selected.insert(w);
            }
            continue;
        }
        for (ptag, first) in &primary_ctx {
            let pdir = if first.is_empty() {
                vec![]
            } else {
                dir_parts(first)
            };
            let bits_src = if !is_draft && !first.is_empty() {
                first.as_str()
            } else {
                *ptag
            };
            if let Some(w) = best_sibling(all_files, &pdir, bits_src, kw, is_draft) {
                selected.insert(w);
            }
        }
    }
    selected
}

/// resolve the exact on-disk paths inside `snapshot` to keep for `frags`.
pub fn resolve_keep_in(snapshot: &Path, frags: &BTreeSet<String>) -> BTreeSet<PathBuf> {
    let rel_files = snapshot_rel_files(snapshot);
    let frag_vec: Vec<String> = frags.iter().cloned().collect();
    select_files(&rel_files, &frag_vec)
        .into_iter()
        .map(|rel| snapshot.join(rel))
        .collect()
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
    let rel_files = snapshot_rel_files(snapshot);
    match_primary_paths(&rel_files, quant)
        .into_iter()
        .map(|rel| snapshot.join(rel))
        .collect()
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
    if quant.is_some_and(|q| !q.is_empty() && !q.to_ascii_lowercase().starts_with(SIDECAR_MMPROJ)) {
        let rel_files = snapshot_rel_files(&snapshot);
        let first_rel = files[0]
            .strip_prefix(&snapshot)
            .ok()
            .map(|rel| rel.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let pdir = dir_parts(&first_rel);
        if let Some(winner) = best_sibling(&rel_files, &pdir, &first_rel, SIDECAR_MMPROJ, false) {
            files.push(snapshot.join(winner));
        }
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
