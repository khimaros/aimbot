//! which engine should run a rung, from the registry alone.
//!
//! the registry says what CAN load a model; this says what SHOULD, per rung,
//! because one model's files are converted for different engines. a release
//! build of llama.cpp where it loads the file, unsloth's fork only where it
//! is the one that can, and crispasr where its catalog names the rung's
//! backend. a host follows the recommendation, renames it with `substitute:`
//! or overrides it with `engine:`, and is never handed another silently.

use crate::py::{NULL, get, list, truthy};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// the kinds a llama.cpp build serves first, mainline before the fork
const LLAMA_KINDS: [&str; 2] = ["text", "decision"];
const LLAMA_ORDER: [&str; 2] = ["llama.cpp", "unslothai/llama.cpp"];
const UPSTREAM_PR_PREFIX: &str = "github.com/ggml-org/llama.cpp/pull/";
const RUNTIME_COPY_FIELDS: [&str; 13] = [
    "arch",
    "mainline",
    "since",
    "merged",
    "fork",
    "branch",
    "patch",
    "pin",
    "tracking",
    "pr_state",
    "pr_author",
    "pr_maintainer",
    "pr_draft",
];

/// a crispasr fact for a rung, the rung's own answer before the model's.
pub fn crispasr_fact<'a>(q: Option<&'a Value>, m: &'a Value, field: &str) -> Option<&'a Value> {
    [
        q.map(|q| get(q, "crispasr")).unwrap_or(&NULL),
        get(m, "crispasr"),
    ]
    .into_iter()
    .map(|b| get(b, field))
    .find(|v| truthy(v))
}

/// the page's row for a rung, which carries the engines that cannot load it.
fn row<'a>(m: &'a Value, q: &Value) -> &'a Value {
    let file = get(q, "file")
        .as_str()
        .map(|f| f.rsplit('/').next().unwrap_or(f));
    list(get(m, "rows"))
        .iter()
        .filter(|r| get(r, "repo") == get(q, "repo"))
        .flat_map(|r| list(get(r, "available")))
        .find(|a| match file {
            Some(f) => get(a, "file").as_str() == Some(f) || get(a, "quant").as_str() == Some(f),
            None => get(a, "quant") == get(q, "quant"),
        })
        .unwrap_or(&NULL)
}

/// whether gufo's catalog claims it loads this model (and rung, when named).
/// gufo loads specific GGUF rungs for quantized models, or the hub checkpoint
/// itself when `gufo.rungs` is empty (e.g. embeddinggemma-2 BF16 safetensors).
pub fn gufo_loads(m: &Value, q: Option<&Value>) -> bool {
    let g = get(m, "gufo");
    if !truthy(g) {
        return false;
    }
    let rungs = list(get(g, "rungs"));
    match q {
        None => rungs.is_empty() || !rungs.is_empty(),
        Some(q) => {
            if rungs.is_empty() {
                return false;
            }
            rungs
                .iter()
                .any(|r| get(r, "repo") == get(q, "repo") && get(r, "quant") == get(q, "quant"))
        }
    }
}

/// the model's engines less those the rung's own conversion rules out.
pub fn capable(m: &Value, q: Option<&Value>) -> Vec<String> {
    let not = q
        .map(|q| list(get(row(m, q), "engines_not")))
        .unwrap_or(&[]);
    list(get(m, "engines"))
        .iter()
        .filter(|e| !not.contains(e))
        .filter_map(Value::as_str)
        .filter(|e| *e != "gufo" || gufo_loads(m, q))
        .map(String::from)
        .collect()
}

/// the engine the registry recommends for a rung, or None where none loads it.
pub fn recommend(m: &Value, q: Option<&Value>) -> Option<String> {
    let can = capable(m, q);
    let has = |e: &str| can.iter().any(|c| c == e);
    let kind = get(m, "kind").as_str().unwrap_or("text");
    if LLAMA_KINDS.contains(&kind)
        && let Some(e) = LLAMA_ORDER.iter().find(|e| has(e))
    {
        return Some(e.to_string());
    }
    if has("crispasr") && crispasr_fact(q, m, "backend").is_some() {
        return Some("crispasr".into());
    }
    if has("stable-diffusion.cpp") {
        return Some("stable-diffusion.cpp".into());
    }
    can.into_iter().next()
}

/// extract the upstream llama.cpp PR number from a tracking URL, if present.
pub fn parse_upstream_pr(url: &str) -> Option<u64> {
    let idx = url.find(UPSTREAM_PR_PREFIX)?;
    let rest = &url[idx + UPSTREAM_PR_PREFIX.len()..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    (!digits.is_empty()).then(|| digits.parse().ok()).flatten()
}

/// parse a `bNNNN` llama.cpp build tag as a numeric build counter.
pub fn parse_since_build(tag: &str) -> Option<u64> {
    tag.strip_prefix('b')?.parse::<u64>().ok()
}

/// effective runtime metadata for a model and optional rung.
/// a per-rung `runtime` override replaces the model's (inheriting only `arch`
/// when omitted) so fork metadata on one repo never bleeds onto another.
pub fn runtime_info(m: &Value, q: Option<&Value>) -> Option<Value> {
    let rung_rt = q.and_then(|q| {
        [get(q, "runtime"), get(row(m, q), "runtime")]
            .into_iter()
            .find(|v| v.is_object())
    });
    let model_rt = Some(get(m, "runtime")).filter(|v| v.is_object());
    let src = rung_rt.or(model_rt)?;
    let mut out = Map::new();
    for field in RUNTIME_COPY_FIELDS {
        if let Some(v) = src.get(field).filter(|v| !v.is_null()) {
            out.insert(field.into(), v.clone());
        }
    }
    if !out.contains_key("arch")
        && let Some(arch) = model_rt
            .and_then(|rt| rt.get("arch"))
            .filter(|v| !v.is_null())
    {
        out.insert("arch".into(), arch.clone());
    }
    if let Some(pr) = out
        .get("tracking")
        .and_then(Value::as_str)
        .and_then(parse_upstream_pr)
    {
        out.insert("pr".into(), json!(pr));
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

fn str_field<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty())
}

fn copy_fields(dst: &mut Map<String, Value>, src: &Value, keys: &[&str]) {
    for k in keys {
        if let Some(v) = src.get(*k).filter(|v| !v.is_null()) {
            dst.insert((*k).into(), v.clone());
        }
    }
}

fn with_models(mut obj: Map<String, Value>, models: BTreeSet<String>) -> Value {
    obj.insert(
        "models".into(),
        json!(models.into_iter().collect::<Vec<_>>()),
    );
    Value::Object(obj)
}

type ReqBuckets<K> = BTreeMap<K, (Map<String, Value>, BTreeSet<String>)>;

fn insert_fork(
    forks: &mut ReqBuckets<(String, String, String)>,
    rt: &Value,
    fork: &str,
    served: &str,
) {
    let key = (
        fork.to_string(),
        str_field(rt, "branch").unwrap_or("").to_string(),
        str_field(rt, "pin").unwrap_or("").to_string(),
    );
    let slot = forks.entry(key).or_insert_with(|| {
        let mut m = Map::new();
        copy_fields(
            &mut m,
            rt,
            &[
                "fork",
                "branch",
                "pin",
                "tracking",
                "pr",
                "pr_state",
                "pr_author",
                "pr_maintainer",
                "pr_draft",
            ],
        );
        (m, BTreeSet::new())
    });
    slot.1.insert(served.to_string());
}

fn insert_pr(prs: &mut ReqBuckets<u64>, rt: &Value, pr: u64, served: &str) {
    let slot = prs.entry(pr).or_insert_with(|| {
        let mut m = Map::new();
        m.insert("pr".into(), json!(pr));
        if let Some(url) = str_field(rt, "tracking") {
            m.insert("url".into(), json!(url));
        }
        for (src_k, dst_k) in [
            ("pr_state", "state"),
            ("pr_author", "author"),
            ("pr_maintainer", "maintainer"),
            ("pr_draft", "draft"),
        ] {
            if let Some(v) = rt.get(src_k).filter(|v| !v.is_null()) {
                m.insert(dst_k.into(), v.clone());
            }
        }
        (m, BTreeSet::new())
    });
    slot.1.insert(served.to_string());
}

/// aggregate engine and llama.cpp build requirements across served entries.
pub fn summarize_requirements(entries: &[(String, String, Option<Value>)]) -> Value {
    let mut engines = BTreeSet::new();
    let mut max_since: Option<(u64, String)> = None;
    let mut prs: ReqBuckets<u64> = BTreeMap::new();
    let mut forks: ReqBuckets<(String, String, String)> = BTreeMap::new();
    let mut patches: ReqBuckets<String> = BTreeMap::new();

    for (served, engine_name, rt) in entries {
        if !engine_name.is_empty() {
            engines.insert(engine_name.clone());
        }
        let Some(rt) = rt.as_ref().filter(|v| v.is_object()) else {
            continue;
        };
        if rt.get("mainline").and_then(Value::as_bool) != Some(false) {
            if let Some(since) = str_field(rt, "since")
                && let Some(num) = parse_since_build(since)
                && max_since.as_ref().is_none_or(|(cur, _)| num > *cur)
            {
                max_since = Some((num, since.to_string()));
            }
        } else if let Some(fork) = str_field(rt, "fork") {
            insert_fork(&mut forks, rt, fork, served);
        } else if let Some(patch) = str_field(rt, "patch") {
            let slot = patches.entry(patch.to_string()).or_insert_with(|| {
                let mut m = Map::new();
                copy_fields(&mut m, rt, &["patch", "tracking"]);
                (m, BTreeSet::new())
            });
            slot.1.insert(served.clone());
        } else if let Some(pr) = rt.get("pr").and_then(Value::as_u64) {
            insert_pr(&mut prs, rt, pr, served);
        }
    }

    json!({
        "engines": engines.into_iter().collect::<Vec<_>>(),
        "llama.cpp": {
            "min_since": max_since.map(|(_, s)| s),
            "prs": prs.into_values().map(|(m, s)| with_models(m, s)).collect::<Vec<_>>(),
            "forks": forks.into_values().map(|(m, s)| with_models(m, s)).collect::<Vec<_>>(),
            "patches": patches.into_values().map(|(m, s)| with_models(m, s)).collect::<Vec<_>>(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn mainline_first_and_the_fork_where_a_file_rules_mainline_out() {
        let m = json!({"kind": "text", "engines": ["llama.cpp", "unslothai/llama.cpp", "vllm"],
                       "rows": [{"repo": "g/M", "available": [
                           {"quant": "Q8_0", "engines_not": ["llama.cpp"]}]}]});
        assert_eq!(
            recommend(&m, Some(&json!({"repo": "u/M", "quant": "Q8_0"}))).as_deref(),
            Some("llama.cpp")
        );
        assert_eq!(
            recommend(&m, Some(&json!({"repo": "g/M", "quant": "Q8_0"}))).as_deref(),
            Some("unslothai/llama.cpp")
        );
    }

    #[test]
    fn crispasr_where_its_catalog_names_the_rung() {
        let m = json!({"kind": "speech", "engines": ["audio.cpp", "crispasr"]});
        let named = json!({"repo": "c/T", "quant": "Q8_0", "crispasr": {"backend": "t"}});
        assert_eq!(recommend(&m, Some(&named)).as_deref(), Some("crispasr"));
        assert_eq!(
            recommend(&m, Some(&json!({"repo": "k/T", "quant": "Q8_0"}))).as_deref(),
            Some("audio.cpp")
        );
    }

    #[test]
    fn runtime_info_and_summary_separate_mainline_prs_forks_and_patches() {
        let m = json!({
            "runtime": {"arch": "mistral5", "mainline": false,
                        "fork": "https://github.com/f/llama.cpp", "branch": "b",
                        "tracking": "https://github.com/ggml-org/llama.cpp/pull/35028"}
        });
        let rung = json!({
            "repo": "a/M", "quant": "MXFP4_MOE",
            "runtime": {"arch": "nemochonk", "mainline": false,
                        "tracking": "https://github.com/ggml-org/llama.cpp/pull/35028",
                        "pr_state": "merged", "pr_author": "ngxson", "pr_maintainer": true}
        });
        let rt = runtime_info(&m, Some(&rung)).unwrap();
        assert_eq!(rt["arch"], "nemochonk");
        assert_eq!(rt["pr"], 35028);
        assert!(rt.get("fork").is_none());

        let summary = summarize_requirements(&[
            (
                "a".into(),
                "llama.cpp".into(),
                Some(json!({"mainline": true, "since": "b7990"})),
            ),
            (
                "b".into(),
                "llama.cpp".into(),
                Some(json!({"mainline": true, "since": "b10660"})),
            ),
            ("c".into(), "llama.cpp".into(), Some(rt)),
            (
                "d".into(),
                "unslothai/llama.cpp".into(),
                Some(
                    json!({"mainline": false, "fork": "https://github.com/unslothai/llama.cpp",
                            "tracking": "https://github.com/ggml-org/llama.cpp/pull/32695",
                            "pr": 32695, "pr_state": "open"}),
                ),
            ),
            (
                "e".into(),
                "llama.cpp".into(),
                Some(json!({"mainline": false, "patch": "p/R-GGUF"})),
            ),
        ]);
        assert_eq!(summary["llama.cpp"]["min_since"], "b10660");
        assert_eq!(summary["llama.cpp"]["prs"][0]["pr"], 35028);
        assert_eq!(summary["llama.cpp"]["prs"][0]["models"], json!(["c"]));
        assert_eq!(summary["llama.cpp"]["forks"][0]["models"], json!(["d"]));
        assert_eq!(summary["llama.cpp"]["patches"][0]["patch"], "p/R-GGUF");
    }
}
