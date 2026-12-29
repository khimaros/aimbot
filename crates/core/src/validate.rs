//! host config validation: registry refs, sampling profiles, engines, context
//! windows, per-entry memory budgets, and the resident loadout.

use crate::hostmem::{
    GIB, adapter_gib, drafter_gib_for, entry_gib, gufo_drafter_gib, gufo_supports_stream_experts,
    item_slots, kv_gib_slots, lazy_gib,
};
use crate::ladder::{self, Registry};
use crate::py::{NULL, get, list, num, truthy};
use crate::selection;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// past 4x a model's own window yarn degrades too steeply to silently accept
const MAX_ROPE_FACTOR: f64 = 4.0;
const SIDECAR_PREFIXES: [&str; 7] = [
    "mmproj", "dspark", "dflash", "mtp", "eagle3", "engram", "ngram",
];

pub struct Finding {
    pub where_: String,
    pub error: String,
}

pub struct Report {
    pub findings: Vec<Finding>,
    pub registry_models: usize,
    pub total_entries: usize,
    pub budget_checked: usize,
    pub context_checked: usize,
    pub budget_gib: f64,
    pub resident_aliases: Vec<String>,
    pub resident_gib: Option<f64>,
}

impl Report {
    fn add(&mut self, where_: impl Into<String>, error: impl Into<String>) {
        self.findings.push(Finding {
            where_: where_.into(),
            error: error.into(),
        });
    }

    pub fn findings_json(&self) -> Value {
        Value::Array(
            self.findings
                .iter()
                .map(|f| json!({"where": f.where_, "error": f.error}))
                .collect(),
        )
    }
}

fn is_sidecar(quant: &str) -> bool {
    let lower = quant.to_ascii_lowercase();
    SIDECAR_PREFIXES.iter().any(|p| {
        lower
            .strip_prefix(p)
            .is_some_and(|rest| rest.starts_with(':') || rest.starts_with('-'))
    })
}

/// effective native window: smaller of vendor config and gguf header.
fn window(facts: &Value) -> Option<f64> {
    ["context_native", "context_gguf"]
        .iter()
        .filter_map(|k| num(get(facts, k)).filter(|v| *v > 0.0))
        .reduce(f64::min)
}

fn split_quant(entry: &Value, serve_slots: i64) -> (String, String, Value) {
    let quant = get(entry, "quant").as_str().unwrap_or("");
    let (repo, tag) = if quant.contains('/') {
        quant.rsplit_once(':').unwrap_or(("", quant))
    } else {
        ("", quant)
    };
    let mut q = serde_json::Map::new();
    q.insert("quant".into(), json!(tag));
    if !repo.is_empty() {
        q.insert("repo".into(), json!(repo));
    }
    if let Some(args) = entry.get("args") {
        q.insert("args".into(), args.clone());
    }
    if let Some(ctx) = entry.get("ctx") {
        q.insert("context".into(), ctx.clone());
    }
    if let Some(spec) = entry.get("speculative") {
        q.insert("speculative".into(), spec.clone());
    }
    if let Some(lazy) = entry.get("lazy") {
        q.insert("lazy".into(), lazy.clone());
    }
    if let Some(eng) = entry.get("engine") {
        q.insert("engine".into(), eng.clone());
    }
    let slots = entry
        .get("slots")
        .and_then(selection::parse_slots)
        .unwrap_or(serve_slots);
    q.insert("slots".into(), json!(slots));
    (repo.to_string(), tag.to_string(), Value::Object(q))
}

fn check_entry_context(where_: &str, entry: &Value, facts: &Value, report: &mut Report) {
    let Some(ctx) = num(get(entry, "ctx")).filter(|c| *c > 0.0) else {
        return;
    };
    let Some(native) = window(facts) else {
        return;
    };
    report.context_checked += 1;
    if ctx <= native {
        return;
    }
    if !truthy(get(entry, "extended")) {
        let rope = get(facts, "rope");
        let how = if truthy(rope) {
            format!(
                " (its {} already buys that from {})",
                get(rope, "type").as_str().unwrap_or("rope"),
                get(rope, "original")
            )
        } else {
            String::new()
        };
        report.add(
            where_,
            format!(
                "context {} exceeds the model's {}{}; set `extended: true` to buy the rest with rope scaling",
                ctx as i64, native as i64, how
            ),
        );
        return;
    }
    let factor = ctx / native;
    if factor > MAX_ROPE_FACTOR {
        report.add(
            where_,
            format!(
                "context {} is {:.1}x the model's {}, past the {}x beyond a model's own window where yarn stops being worth it",
                ctx as i64, factor, native as i64, MAX_ROPE_FACTOR
            ),
        );
    }
}

struct BudgetCtx<'a> {
    entry: &'a Value,
    query: &'a Value,
    model: &'a Value,
    rung: &'a Value,
    facts: &'a Value,
    runtime: &'a Value,
}

fn check_entry_budget(where_: &str, ctx: &BudgetCtx, budget: f64, report: &mut Report) {
    if budget <= 0.0 {
        return;
    }
    let sizes = get(ctx.runtime, "sizes");
    let Some(bytes) = ladder::size(ctx.rung, sizes) else {
        return;
    };
    let qname = get(ctx.rung, "quant").as_str().unwrap_or("");
    if is_sidecar(qname) {
        return;
    }
    report.budget_checked += 1;
    let raw_weights = bytes / GIB;
    let repo = get(ctx.rung, "repo").as_str().unwrap_or("");
    let enabled = get(ctx.entry, "speculative") != &Value::Bool(false);
    let is_gufo = get(ctx.query, "engine").as_str() == Some(selection::GUFO_ENGINE);
    let draft = if is_gufo {
        gufo_drafter_gib(ctx.model, Some(ctx.rung), enabled)
    } else {
        drafter_gib_for(ctx.model, Some(repo), sizes, enabled)
    };
    let lora = adapter_gib(ctx.model);
    let lazy = lazy_gib(ctx.query, ctx.rung, get(ctx.runtime, "tensors"));
    let gib = raw_weights + draft + lora - lazy;
    let served_ctx = num(get(ctx.entry, "ctx"));
    let slots = item_slots(ctx.query);
    if is_gufo && gufo_supports_stream_experts(ctx.model) {
        return;
    }
    match kv_gib_slots(ctx.facts, served_ctx, slots) {
        None => {
            if gib > budget {
                report.add(
                    where_,
                    format!(
                        "{}:{} is {:.1} gib of weights, over this host's {:.1} gib budget (no attention geometry, cache uncounted)",
                        repo, qname, gib, budget
                    ),
                );
            }
        }
        Some(kv) if gib + kv > budget => {
            let lazy_s = if lazy > 0.0 {
                format!(", less {:.1} of lazy table,", lazy)
            } else {
                String::new()
            };
            let draft_s = if draft > 0.0 {
                format!(", {:.1} of drafter,", draft)
            } else {
                String::new()
            };
            let lora_s = if lora > 0.0 {
                format!(", {:.1} of adapter,", lora)
            } else {
                String::new()
            };
            let slots_s = if slots > 1.0 {
                format!(" x {} slots", slots as i64)
            } else {
                String::new()
            };
            report.add(
                where_,
                format!(
                    "{}:{} is {:.1} gib resident -- {:.1} of weights{}{}{} plus {:.1} of f16 kv at {} context{} -- over this host's {:.1} gib budget",
                    repo,
                    qname,
                    gib + kv,
                    raw_weights,
                    lazy_s,
                    draft_s,
                    lora_s,
                    kv,
                    served_ctx.unwrap_or(0.0) as i64,
                    slots_s,
                    budget
                ),
            );
        }
        Some(_) => {}
    }
}

fn check_resident(
    origin: &str,
    cfg: &Value,
    serve_slots: i64,
    reg: &Registry,
    raw: &Registry,
    runtime: &Value,
    report: &mut Report,
) {
    let sel = get(cfg, "selection");
    let res_val = if truthy(get(sel, "resident")) {
        get(sel, "resident")
    } else {
        get(sel, "loadout")
    };
    let aliases: Vec<String> = list(res_val)
        .iter()
        .filter_map(Value::as_str)
        .map(String::from)
        .collect();
    if aliases.is_empty() {
        return;
    }
    report.resident_aliases = aliases.clone();
    let mut by_alias: BTreeMap<String, (String, &Value)> = BTreeMap::new();
    let mut by_served: BTreeMap<String, &Value> = BTreeMap::new();
    for (served, entry) in get(sel, "models").as_object().into_iter().flatten() {
        by_served.insert(served.clone(), entry);
        for a in list(get(entry, "aliases")).iter().filter_map(Value::as_str) {
            by_alias.insert(a.to_string(), (served.clone(), entry));
        }
    }
    let where_ = format!("{} resident", origin);
    let mut total = 0.0;
    for alias in &aliases {
        let Some((served, entry)) = by_alias
            .get(alias)
            .cloned()
            .or_else(|| by_served.get(alias).map(|e| (alias.clone(), *e)))
        else {
            report.add(
                &where_,
                format!("'{}' is neither an alias nor a served name", alias),
            );
            continue;
        };
        let key = get(entry, "model").as_str().unwrap_or("");
        let m = reg.get(key).unwrap_or(&NULL);
        let (_, _, query) = split_quant(entry, serve_slots);
        match entry_gib(
            m,
            &query,
            get(runtime, "sizes"),
            ladder::facts(key, raw),
            get(runtime, "tensors"),
        ) {
            Some(g) => total += g,
            None => report.add(
                &where_,
                format!(
                    "{} ({}) has no size, so the set cannot be checked",
                    alias, served
                ),
            ),
        }
    }
    if report.budget_gib > 0.0 && total > report.budget_gib {
        report.add(
            &where_,
            format!(
                "{} is {:.1} gib resident at once, over budget {:.1}",
                aliases.join(", "),
                total,
                report.budget_gib
            ),
        );
    }
    report.resident_gib = Some(total);
}

/// validate one host config against a runtime.json payload.
pub fn check(cfg: &Value, runtime: &Value, origin: &str) -> Report {
    let raw: Registry = runtime
        .get("models")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let reg = ladder::attach(&raw);
    let hw = get(cfg, "hardware");
    let budget =
        num(get(hw, "ram_gib")).unwrap_or(0.0) - num(get(hw, "reserve_gib")).unwrap_or(0.0);
    let sel = get(cfg, "selection");
    let models_map = get(sel, "models").as_object();
    let mut report = Report {
        findings: vec![],
        registry_models: reg.len(),
        total_entries: models_map.map_or(0, serde_json::Map::len),
        budget_checked: 0,
        context_checked: 0,
        budget_gib: budget,
        resident_aliases: vec![],
        resident_gib: None,
    };
    if num(get(hw, "ram_gib")).is_some() && budget <= 0.0 {
        report.add(
            origin,
            format!(
                "hardware ram_gib minus reserve_gib is {:.1} (must be positive)",
                budget
            ),
        );
    }
    let groups = get(sel, "groups").as_object();
    if let Some(gmap) = groups
        && !gmap.is_empty()
    {
        let defaults = gmap.values().filter(|v| truthy(get(v, "default"))).count();
        if defaults != 1 {
            report.add(
                origin,
                format!(
                    "exactly one group must set default: true, found {}",
                    defaults
                ),
            );
        }
    }
    let serve_slots = match get(cfg, "serve").get("slots") {
        Some(v) => match selection::parse_slots(v) {
            Some(s) => s,
            None => {
                report.add(origin, "serve.slots must be a positive integer");
                1
            }
        },
        None => 1,
    };
    let default_prof = get(get(runtime, "sampling"), "default")
        .as_str()
        .unwrap_or("");
    for (served, entry) in models_map.into_iter().flatten() {
        let where_ = format!("{} {}", origin, served);
        if let Some(v) = entry.get("slots")
            && selection::parse_slots(v).is_none()
        {
            report.add(&where_, "slots must be a positive integer");
        }
        let key = get(entry, "model").as_str().unwrap_or("");
        let Some(m) = reg.get(key) else {
            report.add(&where_, format!("model '{}' is not in the registry", key));
            continue;
        };
        let (want_r, want_q, mut query) = split_quant(entry, serve_slots);
        let matched = if !want_q.is_empty() || !want_r.is_empty() {
            let found = ladder::resolve(&query, m);
            if found.is_empty() {
                let has: Vec<String> = list(get(m, "rungs"))
                    .iter()
                    .map(|q| {
                        let (r, f) = ladder::ident(q);
                        format!("{}:{}", r, f)
                    })
                    .collect();
                report.add(
                    &where_,
                    format!(
                        "no rung matches repo={:?} quant={:?}; has {}",
                        want_r,
                        want_q,
                        has.join(", ")
                    ),
                );
            } else if found.len() > 1 {
                let files: Vec<String> =
                    found.iter().map(|q| ladder::qfile(q).to_string()).collect();
                report.add(
                    &where_,
                    format!(
                        "quant '{}' matches {} rungs of {}; name one of their files: {}",
                        want_q,
                        found.len(),
                        get(&found[0], "repo").as_str().unwrap_or(""),
                        files.join(", ")
                    ),
                );
            }
            found.into_iter().next()
        } else {
            None
        };
        let chosen_engine = match selection::choose_engine(served, entry, m, &query, cfg) {
            Ok(e) => {
                if let Some(obj) = query.as_object_mut() {
                    obj.insert("engine".into(), json!(e));
                }
                Some(e)
            }
            Err(e) => {
                report.add(&where_, e);
                None
            }
        };
        if let Some(raw_ea) = entry.get("engine_args") {
            match raw_ea.as_object() {
                Some(map) => {
                    for (eng_k, val) in map {
                        if !val.is_array() {
                            report.add(
                                &where_,
                                format!("engine_args.{} must be a list of args", eng_k),
                            );
                        }
                    }
                }
                None => report.add(
                    &where_,
                    "engine_args must be a mapping of engine name to arg list",
                ),
            }
        }
        if let Some(raw_adapters) = entry.get("adapters") {
            match selection::parse_adapters(raw_adapters, &want_q) {
                Ok(specs) => {
                    if !specs.is_empty()
                        && let Some(eng) = &chosen_engine
                        && !selection::LORA_ENGINES.contains(&eng.as_str())
                    {
                        report.add(
                            &where_,
                            format!(
                                "adapters only load on llama.cpp or gufo engines, not {}",
                                eng
                            ),
                        );
                    }
                }
                Err(msg) => report.add(&where_, msg),
            }
        }
        if let Some(gmap) = groups {
            for g in list(get(entry, "groups")).iter().filter_map(Value::as_str) {
                if !gmap.contains_key(g) {
                    report.add(
                        &where_,
                        format!("joins group '{}', which this file does not define", g),
                    );
                }
            }
        }
        let sampling = get(m, "sampling");
        if truthy(sampling) {
            let prof = get(entry, "profile")
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or(default_prof);
            if !prof.is_empty() && sampling.get(prof).is_none() {
                let has: Vec<&str> = sampling
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(k, _)| k.as_str())
                    .collect();
                report.add(
                    &where_,
                    format!(
                        "model defines no '{}' profile (has {})",
                        prof,
                        has.join(", ")
                    ),
                );
            }
        }
        let facts = ladder::facts(key, &raw);
        check_entry_context(&where_, entry, facts, &mut report);
        if let Some(q) = &matched {
            check_entry_budget(
                &where_,
                &BudgetCtx {
                    entry,
                    query: &query,
                    model: m,
                    rung: q,
                    facts,
                    runtime,
                },
                budget,
                &mut report,
            );
        }
    }
    check_resident(origin, cfg, serve_slots, &reg, &raw, runtime, &mut report);
    report
}
