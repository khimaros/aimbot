//! extract `(repo, fragment)` huggingface references from a llama-swap config.
//!
//! single source of truth shared by `aimbot refs`, `aimbot prefetch`, and
//! `aimbot cleanup`. empty fragment set means whole-repo (unconstrained).

use crate::links;
use crate::py::{get, truthy};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

const SIDECAR_FRAGMENT: &str = "mmproj";
const HF_SCHEME: &str = "hf://";

pub type RefMap = BTreeMap<String, BTreeSet<String>>;

fn expand_macros(text: &str, macros: &Map<String, Value>) -> String {
    let mut current = text.to_string();
    for _ in 0..8 {
        let mut next = String::with_capacity(current.len());
        let bytes = current.as_bytes();
        let mut i = 0;
        let mut changed = false;
        while i < bytes.len() {
            if bytes[i] == b'$'
                && i + 1 < bytes.len()
                && bytes[i + 1] == b'{'
                && let Some(end) = current[i + 2..].find('}')
            {
                let key = &current[i + 2..i + 2 + end];
                let valid = !key.is_empty()
                    && key
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
                if valid && let Some(v) = macros.get(key) {
                    let repl = match v {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    next.push_str(&repl);
                    i = i + 2 + end + 1;
                    changed = true;
                    continue;
                }
            }
            let ch = current[i..].chars().next().unwrap();
            next.push(ch);
            i += ch.len_utf8();
        }
        if !changed {
            return next;
        }
        current = next;
    }
    current
}

fn strip_comments(cmd: &str) -> String {
    cmd.lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

fn is_hf_repo_flag(tok: &str) -> bool {
    if tok == "--hf-repo" {
        return true;
    }
    tok.strip_prefix("--hf-repo-")
        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_lowercase()))
}

fn scan_hf_uris(tok: &str, out: &mut RefMap) {
    let mut rest = tok;
    while let Some(pos) = rest.find(HF_SCHEME) {
        let after = &rest[pos + HF_SCHEME.len()..];
        let end = after
            .find(|c: char| c.is_whitespace() || c == ',')
            .unwrap_or(after.len());
        let item = &after[..end];
        let mut parts = item.split(':');
        if let Some(repo) = parts.next().filter(|r| !r.is_empty()) {
            let entry = out.entry(repo.to_string()).or_default();
            if let Some(frag) = parts.next().filter(|f| !f.is_empty()) {
                entry.insert(frag.to_string());
            }
        }
        rest = &after[end..];
    }
}

fn scan_link_paths(tok: &str, models_dir: Option<&str>, out: &mut RefMap, expand_shards: bool) {
    for item in tok.split(',') {
        if let Some((repo, frag)) = links::parse_link_path(item, models_dir) {
            let entry = out.entry(repo).or_default();
            if !frag.is_empty() {
                if expand_shards && let Some(glob) = links::shard_glob(&frag) {
                    entry.insert(glob);
                } else {
                    entry.insert(frag);
                }
            }
        }
    }
}

/// extract `(repo -> set(fragments))` from one expanded command string.
pub fn parse_cmd(cmd: &str) -> RefMap {
    parse_cmd_with_dir(cmd, None)
}

fn parse_cmd_with_dir(cmd: &str, models_dir: Option<&str>) -> RefMap {
    let clean = strip_comments(cmd);
    let tokens: Vec<&str> = clean.split_whitespace().collect();
    let mut out: RefMap = BTreeMap::new();
    let mut repos_in_order: Vec<String> = Vec::new();
    let mut extras: BTreeSet<String> = BTreeSet::new();
    let mut has_draft_repo = false;
    let mut spec_drafts: Vec<String> = Vec::new();

    for (i, tok) in tokens.iter().enumerate() {
        let next = tokens.get(i + 1).copied();
        if is_hf_repo_flag(tok)
            && let Some(val) = next
        {
            if *tok == "--hf-repo-draft" {
                has_draft_repo = true;
            }
            let (repo, tag) = val.split_once(':').unwrap_or((val, ""));
            repos_in_order.push(repo.to_string());
            let entry = out.entry(repo.to_string()).or_default();
            if !tag.is_empty() {
                entry.insert(tag.to_string());
                entry.insert(SIDECAR_FRAGMENT.to_string());
            }
        } else if *tok == "--hf-file"
            && let Some(val) = next
        {
            extras.insert(val.to_string());
        } else if *tok == "--mmproj"
            && let Some(val) = next
            && !val.contains('/')
        {
            extras.insert(val.to_string());
        } else if *tok == "--spec-type"
            && let Some(val) = next
            && let Some(kind) = val.strip_prefix("draft-")
            && !kind.is_empty()
            && kind
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        {
            spec_drafts.push(format!("{}-*", kind));
        }
        if tok.contains(HF_SCHEME) {
            scan_hf_uris(tok, &mut out);
        }
        scan_link_paths(tok, models_dir, &mut out, true);
    }

    if let Some(first) = repos_in_order.first() {
        if !extras.is_empty() {
            let entry = out.entry(first.clone()).or_default();
            entry.extend(extras);
            entry.insert(SIDECAR_FRAGMENT.to_string());
        }
        if !has_draft_repo
            && out.get(first).is_some_and(|s| !s.is_empty())
            && !spec_drafts.is_empty()
        {
            out.entry(first.clone()).or_default().extend(spec_drafts);
        }
    }
    out
}

fn merge(into: &mut RefMap, src: RefMap) {
    for (repo, frags) in src {
        into.entry(repo).or_default().extend(frags);
    }
}

/// extract references from a parsed llama-swap yaml document.
/// returns `Err(missing_models)` when named models are not found in the config.
pub fn from_swap(doc: &Value, filter: Option<&[String]>) -> Result<RefMap, Vec<String>> {
    let macros = get(doc, "macros").as_object().cloned().unwrap_or_default();
    let models_dir = macros.get(links::MODELS_DIR_MACRO).and_then(Value::as_str);
    let all_models = get(doc, "models").as_object();
    if let Some(want) = filter {
        let missing: Vec<String> = want
            .iter()
            .filter(|n| !all_models.is_some_and(|m| m.contains_key(*n)))
            .cloned()
            .collect();
        if !missing.is_empty() {
            return Err(missing);
        }
    }
    let mut refs = RefMap::new();
    for (name, cfg) in all_models.into_iter().flatten() {
        if let Some(want) = filter {
            if !want.contains(name) {
                continue;
            }
        } else if truthy(get(cfg, "unlisted")) {
            continue;
        }
        if let Some(cmd) = get(cfg, "cmd").as_str() {
            merge(
                &mut refs,
                parse_cmd_with_dir(&expand_macros(cmd, &macros), models_dir),
            );
        }
    }
    if filter.is_none() {
        for val in macros.values() {
            if let Some(s) = val.as_str() {
                merge(
                    &mut refs,
                    parse_cmd_with_dir(&expand_macros(s, &macros), models_dir),
                );
            }
        }
    }
    Ok(refs)
}

/// `(repo, fragment)` pairs referenced via stable `${models_dir}/...` paths in
/// listed models and macros (the exact symlinks `aimbot link` / `prefetch` maintain).
pub fn link_refs_from_swap(doc: &Value) -> BTreeSet<(String, String)> {
    let macros = get(doc, "macros").as_object().cloned().unwrap_or_default();
    let models_dir = macros.get(links::MODELS_DIR_MACRO).and_then(Value::as_str);
    let mut found = RefMap::new();
    let mut scan_str = |text: &str| {
        let clean = strip_comments(&expand_macros(text, &macros));
        for tok in clean.split_whitespace() {
            scan_link_paths(tok, models_dir, &mut found, false);
        }
    };
    for (_, cfg) in get(doc, "models").as_object().into_iter().flatten() {
        if truthy(get(cfg, "unlisted")) {
            continue;
        }
        if let Some(cmd) = get(cfg, "cmd").as_str() {
            scan_str(cmd);
        }
    }
    for val in macros.values() {
        if let Some(s) = val.as_str() {
            scan_str(s);
        }
    }
    let mut out = BTreeSet::new();
    for (repo, frags) in found {
        if frags.is_empty() {
            out.insert((repo, String::new()));
        } else {
            for f in frags {
                out.insert((repo.clone(), f));
            }
        }
    }
    out
}

/// every huggingface repo named anywhere in a swap config, including `unlisted`
/// entries and macros, so cleanup knows which non-gguf repos belong to aimbot.
pub fn all_repos(doc: &Value) -> BTreeSet<String> {
    let macros = get(doc, "macros").as_object().cloned().unwrap_or_default();
    let models_dir = macros.get(links::MODELS_DIR_MACRO).and_then(Value::as_str);
    let mut refs = RefMap::new();
    for (_, cfg) in get(doc, "models").as_object().into_iter().flatten() {
        if let Some(cmd) = get(cfg, "cmd").as_str() {
            merge(
                &mut refs,
                parse_cmd_with_dir(&expand_macros(cmd, &macros), models_dir),
            );
        }
    }
    for val in macros.values() {
        if let Some(s) = val.as_str() {
            merge(
                &mut refs,
                parse_cmd_with_dir(&expand_macros(s, &macros), models_dir),
            );
        }
    }
    refs.into_keys().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hf_repo_spec_draft_and_scaled_lora() {
        let cmd = "llama-server --hf-repo u/M-GGUF:UD-Q8_K_XL --spec-type draft-dspark \
                   --lora-scaled hf://a/L:lora/x.gguf:1.25,hf://a/L:lora/y.gguf:0.5";
        let got = parse_cmd(cmd);
        assert!(got["u/M-GGUF"].contains("UD-Q8_K_XL"));
        assert!(got["u/M-GGUF"].contains("mmproj"));
        assert!(got["u/M-GGUF"].contains("dspark-*"));
        assert!(got["a/L"].contains("lora/x.gguf"));
        assert!(got["a/L"].contains("lora/y.gguf"));
        assert!(!got["a/L"].contains("mmproj"));
    }
}
