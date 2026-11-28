//! swap-group membership from what the registry knows about each model.
//!
//! a group's attributes (persistent, exclusive, swap) are host policy and are
//! declared; who belongs is a restatement of registry facts, so it is derived.
//! `public` is the one exposure decision no metadata implies, and stays an
//! explicit `groups:` on an entry.

use crate::hostmem::{Homes, entry_gib};
use crate::ladder::{self, Registry};
use crate::py::{get, list, num, truthy};
use crate::selection::{Selection, profile};
use serde_json::Value;
use std::collections::BTreeSet;

/// topic naming wants something cheap; every current member is under this
const SMALL_B: f64 = 10.0;

fn strings(v: &Value) -> BTreeSet<&str> {
    list(v).iter().filter_map(Value::as_str).collect()
}

/// the groups a model belongs to, from what is known about it.
pub fn rules(model: &Value, prof: &Value, facts: &Value) -> Vec<&'static str> {
    let mods = get(model, "modalities");
    let (inputs, outputs) = (strings(get(mods, "input")), strings(get(mods, "output")));
    let tuned = strings(get(prof, "tuned"));
    let params = num(get(facts, "params_total_b")).filter(|p| *p != 0.0);
    let kind = get(model, "kind").as_str();
    let mut out = vec![];
    if outputs.contains("image") {
        out.push("text-to-image");
    }
    if outputs.contains("audio") {
        out.push("text-to-speech");
    }
    // transcription, not merely audio-capable: `kind` is where the registry
    // draws the line between an asr model and a multimodal llm
    if kind == Some("speech") && inputs.contains("audio") && outputs.contains("text") {
        out.push("speech-to-text");
    }
    if kind == Some("decision") {
        out.push("decision");
    }
    if outputs.contains("embeddings") {
        out.push("embedding");
    }
    if tuned.len() == 1 && tuned.contains("tools") {
        out.push("tool-use");
    }
    if tuned.contains("fim") {
        out.push("code-autocomplete");
    }
    if tuned.contains("chat")
        && params.is_some_and(|p| p < SMALL_B)
        && outputs.contains("text")
        && out.is_empty()
    {
        out.push("topic-naming");
    }
    out
}

/// {group: members} in the selection's group order, members in served-name order.
pub fn derive(
    sel: &Selection,
    reg: &Registry,
    raw: &Registry,
    runtime: &Value,
) -> Vec<(String, Vec<String>)> {
    let mut groups: Vec<(String, Vec<String>)> = sel
        .groups
        .iter()
        .map(|(g, _)| (g.clone(), vec![]))
        .collect();
    let catchall = sel
        .groups
        .iter()
        .find(|(_, v)| truthy(get(v, "default")))
        .map(|(g, _)| g.clone())
        .unwrap_or_else(|| "default".into());
    for (served, item) in sel.entries() {
        let model_key = get(item, "model").as_str().unwrap_or("");
        let m = reg.get(model_key).unwrap_or(&crate::py::NULL);
        let facts = ladder::facts(model_key, raw);
        let mut joined: Vec<String> = rules(m, profile(m, item), facts)
            .into_iter()
            .map(String::from)
            .collect();
        // a model that fills the box cannot share it, and the kv counts too
        let gib = entry_gib(
            m,
            item,
            get(runtime, "sizes"),
            facts,
            get(runtime, "tensors"),
        );
        for (g, v) in &sel.groups {
            let floor = num(get(v, "min_gib")).filter(|f| *f != 0.0);
            if let (Some(floor), Some(gib)) = (floor, gib.filter(|g| *g != 0.0))
                && gib >= floor
                && !joined.contains(g)
            {
                joined.push(g.clone());
            }
        }
        for g in list(get(item, "groups")).iter().filter_map(Value::as_str) {
            if !joined.iter().any(|j| j == g) {
                joined.push(g.to_string());
            }
        }
        if joined.is_empty() {
            joined.push(catchall.clone());
        }
        for g in joined {
            match groups.iter_mut().find(|(name, _)| *name == g) {
                Some((_, members)) => members.push(served.clone()),
                None => groups.push((g, vec![served.clone()])),
            }
        }
    }
    groups
}

/// {served: groups it is in}.
pub fn homes(membership: &[(String, Vec<String>)]) -> Homes {
    let mut out = Homes::new();
    for (g, members) in membership {
        for s in members {
            out.entry(s.clone()).or_default().insert(g.clone());
        }
    }
    out
}
