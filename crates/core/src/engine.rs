//! which engine should run a rung, from the registry alone.
//!
//! the registry says what CAN load a model; this says what SHOULD, per rung,
//! because one model's files are converted for different engines. a release
//! build of llama.cpp where it loads the file, unsloth's fork only where it
//! is the one that can, and crispasr where its catalog names the rung's
//! backend. a host follows the recommendation, renames it with `substitute:`
//! or overrides it with `engine:`, and is never handed another silently.

use crate::py::{NULL, get, list, truthy};
use serde_json::Value;

/// the kinds a llama.cpp build serves first, mainline before the fork
const LLAMA_KINDS: [&str; 2] = ["text", "decision"];
const LLAMA_ORDER: [&str; 2] = ["llama.cpp", "unslothai/llama.cpp"];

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

/// the model's engines less those the rung's own conversion rules out.
pub fn capable(m: &Value, q: Option<&Value>) -> Vec<String> {
    let not = q
        .map(|q| list(get(row(m, q), "engines_not")))
        .unwrap_or(&[]);
    list(get(m, "engines"))
        .iter()
        .filter(|e| !not.contains(e))
        .filter_map(|e| e.as_str().map(String::from))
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
}
