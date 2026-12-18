//! aimbot's run-time decisions with no io: which rung a host's line runs, what
//! it costs resident, which group it lands in and the argv that starts it. the
//! same code builds for the binary and for wasm32, so the page and a host
//! agree by construction.

pub mod clients;
pub mod command;
pub mod engine;
pub mod groups;
pub mod hostmem;
pub mod ladder;
pub mod links;
pub mod py;
pub mod refs;
pub mod roster;
pub mod selection;
pub mod swap;
pub mod validate;

use serde_json::{Map, Value};

/// the shape of `runtime.json` this build reads
pub const RUNTIME_VERSION: u64 = 1;

/// a host config over the example it extends: mappings merge, the host's
/// values win and a list replaces the example's whole.
pub fn overlay(base: &Value, over: &Value) -> Value {
    match (base, over) {
        (Value::Object(b), Value::Object(o)) => {
            let mut out: Map<String, Value> = b.clone();
            for (k, v) in o {
                let merged = match b.get(k) {
                    Some(bv) => overlay(bv, v),
                    None => v.clone(),
                };
                out.insert(k.clone(), merged);
            }
            Value::Object(out)
        }
        (_, over) => over.clone(),
    }
}

/// the whole server-manager config for a host config, against a runtime file.
pub fn generate(cfg: &Value, runtime: &Value) -> Result<(String, usize, usize), String> {
    let version = runtime.get("version").and_then(Value::as_u64);
    if version != Some(RUNTIME_VERSION) {
        return Err(format!(
            "runtime.json is version {:?} and this build reads {}",
            version, RUNTIME_VERSION
        ));
    }
    let raw: ladder::Registry = runtime
        .get("models")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let reg = ladder::attach(&raw);
    let sel = selection::translate(cfg, &reg, &raw, runtime)?;
    let text = swap::generate(cfg, &sel, &reg, &raw, runtime)?;
    Ok((text, sel.items.len(), sel.groups.len()))
}

/// derived swap-group membership for a host config.
pub fn derive_groups(cfg: &Value, runtime: &Value) -> Result<Vec<(String, Vec<String>)>, String> {
    let version = runtime.get("version").and_then(Value::as_u64);
    if version != Some(RUNTIME_VERSION) {
        return Err(format!(
            "runtime.json is version {:?} and this build reads {}",
            version, RUNTIME_VERSION
        ));
    }
    let raw: ladder::Registry = runtime
        .get("models")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let reg = ladder::attach(&raw);
    let sel = selection::translate(cfg, &reg, &raw, runtime)?;
    Ok(groups::derive(&sel, &reg, &raw, runtime))
}

/// resolved runtime metadata for one translated host selection line.
fn entry_runtime(item: &Value, reg: &ladder::Registry) -> Option<Value> {
    let key = py::get(item, "model").as_str()?;
    let m = reg.get(key)?;
    let q = ladder::resolve(item, m).into_iter().next();
    engine::runtime_info(m, q.as_ref())
}

/// engine and llama.cpp build requirements for a host config.
pub fn runtime_requirements(cfg: &Value, runtime: &Value) -> Result<Value, String> {
    let version = runtime.get("version").and_then(Value::as_u64);
    if version != Some(RUNTIME_VERSION) {
        return Err(format!(
            "runtime.json is version {:?} and this build reads {}",
            version, RUNTIME_VERSION
        ));
    }
    let raw: ladder::Registry = runtime
        .get("models")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let reg = ladder::attach(&raw);
    let sel = selection::translate(cfg, &reg, &raw, runtime)?;
    let rows: Vec<(String, String, Option<Value>)> = sel
        .entries()
        .into_iter()
        .map(|(served, item)| {
            let eng = py::get(item, "engine").as_str().unwrap_or("").to_string();
            (served, eng, entry_runtime(item, &reg))
        })
        .collect();
    Ok(engine::summarize_requirements(&rows))
}

/// neutral json host manifest derived from a host config and generated swap doc.
pub fn manifest(cfg: &Value, swap_doc: &Value, runtime: &Value) -> Result<Value, String> {
    let raw: ladder::Registry = runtime
        .get("models")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let reg = ladder::attach(&raw);
    let sel = selection::translate(cfg, &reg, &raw, runtime)?;
    let membership = groups::derive(&sel, &reg, &raw, runtime);
    let homes = groups::homes(&membership);
    let swap_models = py::get(swap_doc, "models");
    let mut entries = Vec::new();
    let mut req_rows = Vec::new();
    for (served, item) in sel.entries() {
        let block = py::get(swap_models, &served);
        let unlisted = py::truthy(py::get(block, "unlisted"));
        let model_refs = refs::from_swap(swap_doc, Some(std::slice::from_ref(&served)))
            .unwrap_or_default()
            .into_iter()
            .flat_map(|(repo, frags)| {
                if frags.is_empty() {
                    vec![serde_json::json!({"repo": repo, "fragment": ""})]
                } else {
                    frags
                        .into_iter()
                        .map(|f| serde_json::json!({"repo": repo, "fragment": f}))
                        .collect()
                }
            })
            .collect::<Vec<_>>();
        let mut group_list: Vec<String> =
            homes.get(&served).into_iter().flatten().cloned().collect();
        group_list.sort();
        let rt = entry_runtime(item, &reg);
        let eng = py::get(item, "engine").as_str().unwrap_or("").to_string();
        req_rows.push((served.clone(), eng, rt.clone()));
        entries.push(serde_json::json!({
            "id": served,
            "model": py::get(item, "model"),
            "engine": py::get(item, "engine"),
            "quant": py::get(item, "quant"),
            "repo": py::get(item, "repo"),
            "ctx": py::get(item, "context"),
            "slots": py::get(item, "slots"),
            "unlisted": unlisted,
            "aliases": py::get(item, "aliases"),
            "groups": group_list,
            "refs": model_refs,
            "macros": py::get(block, "macros"),
            "runtime": rt.unwrap_or(Value::Null),
        }));
    }
    let requirements = engine::summarize_requirements(&req_rows);
    Ok(serde_json::json!({"version": 1, "requirements": requirements, "models": entries}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_host_overrides_its_example_and_a_list_replaces() {
        let base = json!({"hardware": {"ram_gib": 128, "reserve_gib": 8}, "args": ["a"]});
        let over = json!({"hardware": {"reserve_gib": 11}, "args": ["b"]});
        assert_eq!(
            overlay(&base, &over),
            json!({"hardware": {"ram_gib": 128, "reserve_gib": 11}, "args": ["b"]})
        );
    }
}
