//! which rung a selection line runs, read off a model's repos in priority order.
//!
//! the registry lists the repos a model is published in, most preferred first,
//! and the page derives every rung each one carries, so this reads that ladder
//! rather than keeping a second copy of the rules. a file the registry writes
//! something about is a rung even where the page has no size for it. the first
//! repo holding a match wins: two repos publishing one tag is the registry's
//! order deciding.

use crate::py::{get, list, or, truthy};
use serde_json::{Map, Value, json};
use std::collections::HashSet;

/// what every file in a repo shares: one conversion, so one engine to load it,
/// one answer on a drafting head, one way a decision is read out of it, or a
/// llama.cpp template override when the gguf embeds a stripped chat template
const REPO_FIELDS: [&str; 5] = [
    "role",
    "crispasr",
    "speculative",
    "readout",
    "chat_template",
];
/// what one file says for itself: the build that loads it
const FILE_FIELDS: [&str; 1] = ["runtime"];

pub type Registry = Map<String, Value>;

/// the registry key whose facts an entry is served on: its base, for an adapter.
pub fn basis<'a>(key: &'a str, reg: &'a Registry) -> &'a str {
    let m = reg.get(key).unwrap_or(&crate::py::NULL);
    if truthy(get(m, "adapter"))
        && let Some(base) = get(get(m, "base"), "repo").as_str()
    {
        return base;
    }
    key
}

/// an adapter entry standing on its base's fields, its own winning.
fn lend(reg: &Registry, m: &Value) -> Value {
    if !truthy(get(m, "adapter")) {
        return m.clone();
    }
    let base_key = get(get(m, "base"), "repo").as_str().unwrap_or("");
    let mut out = reg
        .get(base_key)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for (k, v) in m.as_object().into_iter().flatten() {
        out.insert(k.clone(), v.clone());
    }
    Value::Object(out)
}

/// a model's facts, an adapter answering under its base's.
pub fn facts<'a>(key: &str, raw: &'a Registry) -> &'a Value {
    let base = basis(key, raw);
    let own = get(raw.get(key).unwrap_or(&crate::py::NULL), "facts");
    if base != key {
        let lent = get(raw.get(base).unwrap_or(&crate::py::NULL), "facts");
        if !lent.is_null() {
            return lent;
        }
    }
    own
}

pub fn ident(q: &Value) -> (String, String) {
    (
        get(q, "repo").as_str().unwrap_or("").to_string(),
        qfile(q).to_string(),
    )
}

/// what to FETCH for a rung: its file where the publisher did not name it after a tag.
pub fn qfile(q: &Value) -> &str {
    or(get(q, "file"), get(q, "quant")).as_str().unwrap_or("")
}

/// the registry's `repos:` list, each entry as a mapping.
pub fn entries(m: &Value) -> Vec<Value> {
    list(get(m, "repos"))
        .iter()
        .map(|e| {
            if e.is_string() {
                json!({"repo": e})
            } else {
                e.clone()
            }
        })
        .collect()
}

pub fn repo_of(e: &Value) -> &str {
    if let Some(s) = e.as_str() {
        s
    } else {
        get(e, "repo").as_str().unwrap_or("")
    }
}

/// the rungs the registry itself names in one repo, by tag or by file.
fn written(e: &Value) -> Vec<Map<String, Value>> {
    let mut out = vec![];
    for (key, facts) in get(e, "files").as_object().into_iter().flatten() {
        let mut r: Map<String, Value> = FILE_FIELDS
            .iter()
            .filter_map(|f| facts.get(*f).map(|v| (f.to_string(), v.clone())))
            .collect();
        let named = truthy(get(facts, "quant"));
        if key.contains('.') || key.contains('/') || named {
            r.insert(
                "quant".into(),
                if named {
                    get(facts, "quant").clone()
                } else {
                    json!(key)
                },
            );
            r.insert("file".into(), json!(key));
        } else {
            r.insert("quant".into(), json!(key));
        }
        out.push(r);
    }
    out
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// every rung the model's repos publish, in the registry's repo order.
fn rungs(m: &Value) -> Vec<Value> {
    let published: Vec<(&str, &[Value])> = list(get(m, "rows"))
        .iter()
        .map(|r| {
            (
                get(r, "repo").as_str().unwrap_or(""),
                list(get(r, "available")),
            )
        })
        .collect();
    let mut seen = HashSet::new();
    let mut out = vec![];
    for e in entries(m) {
        let repo = repo_of(&e).to_string();
        let shared: Map<String, Value> = REPO_FIELDS
            .iter()
            .filter_map(|f| e.get(*f).map(|v| (f.to_string(), v.clone())))
            .collect();
        let own = written(&e);
        let named: HashSet<&str> = own
            .iter()
            .filter(|r| r.contains_key("file"))
            .filter_map(|r| r.get("quant").and_then(Value::as_str))
            .collect();
        let nested: HashSet<&str> = own
            .iter()
            .filter_map(|r| r.get("file").and_then(Value::as_str))
            .filter(|f| f.contains('/'))
            .map(basename)
            .collect();
        let rows = published
            .iter()
            .find(|(r, _)| *r == repo)
            .map(|(_, a)| *a)
            .unwrap_or(&[]);
        let listed = rows
            .iter()
            .filter(|a| {
                let file = get(a, "file").as_str();
                !truthy(get(a, "fork_type"))
                    && !file.is_some_and(|f| nested.contains(f))
                    && (truthy(get(a, "file"))
                        || !get(a, "quant").as_str().is_some_and(|q| named.contains(q)))
            })
            .map(|a| {
                ["quant", "file", "runtime"]
                    .iter()
                    .filter(|k| truthy(get(a, k)))
                    .map(|k| (k.to_string(), get(a, k).clone()))
                    .collect::<Map<_, _>>()
            });
        let own_rungs: Vec<Map<String, Value>> = own.clone();
        for r in own_rungs.into_iter().chain(listed) {
            let mut rung = shared.clone();
            rung.insert("repo".into(), json!(repo));
            rung.extend(r);
            let rung = Value::Object(rung);
            if seen.insert(ident(&rung)) {
                out.push(rung);
            }
        }
    }
    built_on(out, m)
}

/// only the rung an adapter's factors were read from, where it pins one.
fn built_on(out: Vec<Value>, m: &Value) -> Vec<Value> {
    let on = get(get(m, "adapter"), "built_on");
    if !truthy(on) {
        return out;
    }
    out.into_iter()
        .filter(|q| {
            get(q, "repo") == get(on, "repo")
                && (!truthy(get(on, "quant"))
                    || get(on, "quant") == get(q, "quant")
                    || get(on, "quant") == get(q, "file"))
        })
        .collect()
}

/// the registry's models, each lent its base where it is an adapter and
/// carrying every rung it may serve as `rungs`.
pub fn attach(raw: &Registry) -> Registry {
    raw.iter()
        .map(|(k, m)| {
            let mut m = lend(raw, m);
            let r = rungs(&m);
            if let Some(o) = m.as_object_mut() {
                o.insert("rungs".into(), Value::Array(r));
            }
            (k.clone(), m)
        })
        .collect()
}

/// every rung of the first repo holding what a selection line names.
pub fn resolve(item: &Value, m: &Value) -> Vec<Value> {
    let (want_q, want_r) = (get(item, "quant"), get(item, "repo"));
    let hit: Vec<&Value> = list(get(m, "rungs"))
        .iter()
        .filter(|q| {
            (!truthy(want_q) || want_q == get(q, "quant") || want_q == get(q, "file"))
                && (!truthy(want_r) || get(q, "repo") == want_r)
        })
        .collect();
    match hit.first() {
        Some(first) => hit
            .iter()
            .filter(|q| get(q, "repo") == get(first, "repo"))
            .map(|q| (*q).clone())
            .collect(),
        None => vec![],
    }
}

/// the rung's bytes, keyed by file where it has one and by tag otherwise.
pub fn size(q: &Value, sizes: &Value) -> Option<f64> {
    let by_key = get(sizes, get(q, "repo").as_str().unwrap_or(""));
    let file = get(q, "file").as_str();
    let pick = |k: &str| crate::py::num(get(by_key, k)).filter(|n| *n != 0.0);
    file.and_then(pick)
        .or_else(|| file.and_then(|f| pick(basename(f))))
        .or_else(|| get(q, "quant").as_str().and_then(pick))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> Value {
        json!({"repos": ["a/M-GGUF", {"repo": "b/M-GGUF", "role": "model",
                                       "files": {"m-q8.gguf": {"quant": "Q8_0"}}}],
               "rows": [{"repo": "a/M-GGUF", "available": [{"quant": "Q4_K_M"},
                                                            {"quant": "Q8_0"}]},
                        {"repo": "b/M-GGUF", "available": [{"quant": "Q8_0"},
                                                            {"quant": "F16"}]}]})
    }

    #[test]
    fn the_first_repo_holding_a_tag_wins() {
        let reg: Registry = [("p/M".to_string(), model())].into_iter().collect();
        let m = &attach(&reg)["p/M"];
        let got = resolve(&json!({"quant": "Q8_0"}), m);
        assert_eq!(got, vec![json!({"repo": "a/M-GGUF", "quant": "Q8_0"})]);
    }

    #[test]
    fn a_file_the_registry_names_under_a_tag_is_what_the_tag_means_there() {
        let reg: Registry = [("p/M".to_string(), model())].into_iter().collect();
        let m = &attach(&reg)["p/M"];
        let got = resolve(&json!({"quant": "Q8_0", "repo": "b/M-GGUF"}), m);
        assert_eq!(
            got,
            vec![json!({"role": "model", "repo": "b/M-GGUF", "quant": "Q8_0",
                                    "file": "m-q8.gguf"})]
        );
        assert_eq!(qfile(&got[0]), "m-q8.gguf");
    }
}
