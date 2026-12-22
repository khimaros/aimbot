//! a host config's served lines, each resolved to an engine and a server.
//!
//! the host config states policy: which models under which served names, at
//! what context, on which engine. everything that follows from a registry
//! fact is derived here: the server binary, the solo line drawn from the
//! residents, and every candidate engine the registry says can load a model.

use crate::engine;
use crate::groups;
use crate::hostmem::{COMPUTE_RESERVE_GIB, companions_gib, entry_gib};
use crate::ladder::{self, Registry};
use crate::py::{get, list, num, or, str_of, truthy};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const LLAMA_ENGINES: [&str; 2] = ["llama.cpp", "unslothai/llama.cpp"];
pub const GUFO_ENGINE: &str = "gufo";
pub const LORA_ENGINES: [&str; 3] = ["llama.cpp", "unslothai/llama.cpp", "gufo"];
/// the swap group every text model lands in, whose solo line is one number
const DEFAULT_GROUP: &str = "default";
/// a floor nothing reaches, so the first derivation puts nobody in `solo`
const UNREACHABLE_GIB: f64 = 1e6;
const ADAPTER_FIELDS: [&str; 4] = ["repo", "file", "quant", "scale"];

#[derive(Debug, Clone, PartialEq)]
pub struct AdapterSpec {
    pub repo: String,
    pub fragment: String,
    pub scale: Option<f64>,
}

fn parse_adapter_scale(val: &Value) -> Result<f64, String> {
    let s = num(val).ok_or_else(|| format!("adapter scale {} must be a positive number", val))?;
    if s.is_finite() && s > 0.0 {
        Ok(s)
    } else {
        Err(format!("adapter scale {} must be positive", s))
    }
}

fn check_adapter_frag(frag: &str, origin: &str) -> Result<String, String> {
    if frag.is_empty() {
        return Err(format!(
            "adapter '{}' needs file/quant when entry sets no quant",
            origin
        ));
    }
    if frag.contains(':') || frag.contains(',') {
        return Err(format!(
            "adapter fragment '{}' must not contain ':' or ','",
            frag
        ));
    }
    Ok(frag.to_string())
}

fn parse_adapter_str(raw: &str, default_quant: &str) -> Result<AdapterSpec, String> {
    let s = raw.trim().strip_prefix("hf://").unwrap_or(raw.trim());
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() > 3 || parts[0].is_empty() || !parts[0].contains('/') {
        return Err(format!(
            "adapter '{}' must be owner/repo[:fragment[:scale]]",
            raw
        ));
    }
    let frag = parts
        .get(1)
        .copied()
        .filter(|f| !f.is_empty())
        .unwrap_or(default_quant);
    let fragment = check_adapter_frag(frag, raw)?;
    let scale = match parts.get(2) {
        Some(st) => {
            let n: f64 = st
                .parse()
                .map_err(|_| format!("adapter scale '{}' must be a positive number", st))?;
            if !n.is_finite() || n <= 0.0 {
                return Err(format!("adapter scale '{}' must be positive", st));
            }
            Some(n)
        }
        None => None,
    };
    Ok(AdapterSpec {
        repo: parts[0].to_string(),
        fragment,
        scale,
    })
}

fn parse_adapter_item(v: &Value, default_quant: &str) -> Result<AdapterSpec, String> {
    if let Some(raw) = v.as_str() {
        return parse_adapter_str(raw, default_quant);
    }
    let Some(map) = v.as_object() else {
        return Err(format!("adapter {} must be a string or mapping", v));
    };
    let unknown: Vec<&str> = map
        .keys()
        .map(String::as_str)
        .filter(|k| !ADAPTER_FIELDS.contains(k))
        .collect();
    if !unknown.is_empty() {
        return Err(format!(
            "unknown adapter field(s): {} (known: {})",
            unknown.join(", "),
            ADAPTER_FIELDS.join(", ")
        ));
    }
    let repo = map
        .get("repo")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|r| !r.is_empty() && r.contains('/'))
        .ok_or_else(|| format!("adapter {} needs repo 'owner/name'", v))?;
    let frag = map
        .get("file")
        .or_else(|| map.get("quant"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .unwrap_or(default_quant);
    let fragment = check_adapter_frag(frag, repo)?;
    let scale = map.get("scale").map(parse_adapter_scale).transpose()?;
    Ok(AdapterSpec {
        repo: repo.to_string(),
        fragment,
        scale,
    })
}

/// parse a host entry's `adapters:` list, defaulting omitted fragments to `default_quant`.
pub fn parse_adapters(raw: &Value, default_quant: &str) -> Result<Vec<AdapterSpec>, String> {
    if raw.is_null() {
        return Ok(vec![]);
    }
    let Some(arr) = raw.as_array() else {
        return Err("adapters must be a list".into());
    };
    arr.iter()
        .map(|item| parse_adapter_item(item, default_quant))
        .collect()
}

/// parse a positive integer slot count from `serve.slots` or an entry's `slots`.
pub fn parse_slots(v: &Value) -> Option<i64> {
    let n = num(v)?;
    if n >= 1.0 && n.fract() == 0.0 {
        Some(n as i64)
    } else {
        None
    }
}

pub struct Selection {
    /// (served, line) in the host config's order
    pub items: Vec<(String, Value)>,
    pub groups: Vec<(String, Value)>,
    pub together: Vec<String>,
    pub budget: f64,
    pub memory: f64,
    pub bandwidth_gbs: f64,
    pub flops_tflops: f64,
    pub serve_slots: i64,
    /// request fields a cloning backend is answered with
    pub clone_params: Map<String, Value>,
}

impl Selection {
    /// (served name, line) in served-name order.
    pub fn entries(&self) -> Vec<(String, &Value)> {
        let mut out: Vec<(String, &Value)> =
            self.items.iter().map(|(s, i)| (s.clone(), i)).collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// the served names the resident list names (alias first, then served name).
    fn residents(&self, sorted: bool) -> Vec<String> {
        let mut by_alias = BTreeMap::new();
        let mut by_served = BTreeSet::new();
        let items: Vec<(String, &Value)> = if sorted {
            self.entries()
        } else {
            self.items.iter().map(|(s, i)| (s.clone(), i)).collect()
        };
        for (s, i) in items {
            by_served.insert(s.clone());
            for a in list(get(i, "aliases")).iter().filter_map(Value::as_str) {
                by_alias.insert(a.to_string(), s.clone());
            }
        }
        self.together
            .iter()
            .filter_map(|name| {
                by_alias
                    .get(name)
                    .cloned()
                    .or_else(|| by_served.contains(name).then(|| name.clone()))
            })
            .collect()
    }

    pub fn group(&self, name: &str) -> Option<&Value> {
        self.groups.iter().find(|(g, _)| g == name).map(|(_, v)| v)
    }

    pub fn groups_value(&self) -> Value {
        Value::Object(self.groups.iter().cloned().collect())
    }
}

/// the registry's sampling profile a line names, or {}.
pub fn profile<'a>(m: &'a Value, item: &Value) -> &'a Value {
    get(
        get(m, "sampling"),
        get(item, "sampling").as_str().unwrap_or(""),
    )
}

fn die<T>(msg: String) -> Result<T, String> {
    Err(msg)
}

fn enabled(e: &Value) -> bool {
    get(e, "enabled") != &Value::Bool(false)
}

pub fn binary(engine: &Value, default: &str) -> String {
    format!(
        "{}{}",
        get(engine, "binary_prefix").as_str().unwrap_or(""),
        or(get(engine, "binary"), &json!(default))
            .as_str()
            .unwrap_or(default)
    )
}

/// the engine a line runs on: its `engine:`, else the rung's recommended one
/// under the host's `substitute:` name for it. either has to load the rung
/// and be enabled here, and neither is ever swapped for another silently.
pub fn choose_engine(
    served: &str,
    entry: &Value,
    model: &Value,
    query: &Value,
    cfg: &Value,
) -> Result<String, String> {
    let has_quant = get(query, "quant").as_str().is_some_and(|s| !s.is_empty())
        || get(query, "repo").as_str().is_some_and(|s| !s.is_empty());
    let gufo_ckpt = str_of(get(entry, "engine")) == Some(GUFO_ENGINE)
        && !has_quant
        && truthy(get(model, "gufo"))
        && list(get(get(model, "gufo"), "rungs")).is_empty();
    let rung = if gufo_ckpt {
        None
    } else {
        ladder::resolve(query, model).into_iter().next()
    };
    let capable = engine::capable(model, rung.as_ref());
    let on = |e: &str| get(cfg, "engines").get(e).is_some_and(enabled);
    let usable: Vec<&str> = capable
        .iter()
        .map(String::as_str)
        .filter(|e| on(e))
        .collect();
    if let Some(want) = str_of(get(entry, "engine")) {
        if !usable.contains(&want) {
            return die(format!(
                "{}: engine {} cannot load it here; candidates {:?}",
                served, want, usable
            ));
        }
        return Ok(want.to_string());
    }
    let rec = engine::recommend(model, rung.as_ref())
        .ok_or_else(|| format!("{}: no engine the registry knows loads it", served))?;
    let want = str_of(get(get(cfg, "substitute"), &rec))
        .unwrap_or(&rec)
        .to_string();
    if usable.contains(&want.as_str()) {
        return Ok(want);
    }
    let via = if want == rec {
        String::new()
    } else {
        format!(" (substituted by {})", want)
    };
    die(format!(
        "{}: the registry recommends {}{}, which is not enabled here or cannot load \
                 it; enabled engines that load it: {:?}; set `engine:` on the line or \
                 `substitute:` on the host",
        served, rec, via, usable
    ))
}

/// the server macro a line runs under.
pub fn server_for(key: &str, model: &Value, cfg: &Value) -> Result<String, String> {
    let engine = get(get(cfg, "engines"), key);
    if LLAMA_ENGINES.contains(&key) {
        return Ok(binary(engine, "llama-server"));
    }
    let speaks = list(get(get(model, "modalities"), "output"))
        .iter()
        .any(|o| o == "audio");
    match key {
        "crispasr" => Ok(if speaks {
            "crispasr-tts-server"
        } else {
            "crispasr-server"
        }
        .into()),
        "stable-diffusion.cpp" => Ok("sd-server".into()),
        "audio.cpp" => Ok("audiocpp-server".into()),
        "gufo" => {
            let kind = get(get(get(model, "gufo"), "serve"), "kind")
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or("llm");
            Ok(format!("gufo-{}", kind))
        }
        _ => die(format!("engine {}: no server known for it here", key)),
    }
}

/// one served line from one host config entry.
fn select_entry(served: &str, e: &Value, model: &Value, cfg: &Value) -> Result<Value, String> {
    let quant = get(e, "quant").as_str().unwrap_or("");
    let (repo, tag) = if quant.contains('/') {
        quant.rsplit_once(':').unwrap_or(("", quant))
    } else {
        ("", quant)
    };
    let query = if repo.is_empty() {
        json!({"quant": tag})
    } else {
        json!({"quant": tag, "repo": repo})
    };
    let key = choose_engine(served, e, model, &query, cfg)?;
    let server = server_for(&key, model, cfg)?;
    let mut out = Map::new();
    out.insert("model".into(), get(e, "model").clone());
    out.insert("quant".into(), json!(tag));
    out.insert(
        "context".into(),
        if e.get("ctx").is_some() {
            get(e, "ctx").clone()
        } else {
            json!(4096)
        },
    );
    if !repo.is_empty() {
        out.insert("repo".into(), json!(repo));
    }
    if server != "llama-server" {
        out.insert("server".into(), json!(server));
    }
    let serve_slots = get(cfg, "serve")
        .get("slots")
        .map(|v| parse_slots(v).ok_or_else(|| "serve.slots must be a positive integer".to_string()))
        .transpose()?
        .unwrap_or(1);
    let entry_slots = e
        .get("slots")
        .map(|v| {
            parse_slots(v).ok_or_else(|| format!("{}: slots must be a positive integer", served))
        })
        .transpose()?;
    if LLAMA_ENGINES.contains(&key.as_str()) || key == GUFO_ENGINE {
        out.insert("slots".into(), json!(entry_slots.unwrap_or(serve_slots)));
    }
    if let Some(raw_adapters) = e.get("adapters") {
        let specs =
            parse_adapters(raw_adapters, tag).map_err(|err| format!("{}: {}", served, err))?;
        if !specs.is_empty() && !LORA_ENGINES.contains(&key.as_str()) {
            return die(format!(
                "{}: adapters only load on llama.cpp or gufo engines, not {}",
                served, key
            ));
        }
        out.insert("adapters".into(), raw_adapters.clone());
    }
    for (new, old) in [
        ("profile", "sampling"),
        ("aliases", "aliases"),
        ("args", "args"),
        ("groups", "groups"),
        ("extended", "extended"),
        ("speculative", "speculative"),
        ("lazy", "lazy"),
        ("preserve_thinking", "preserve_thinking"),
        ("unlisted", "unlisted"),
        ("check_endpoint", "checkEndpoint"),
        ("use_model_name", "useModelName"),
    ] {
        if let Some(v) = e.get(new) {
            out.insert(old.into(), v.clone());
        }
    }
    if let Some(raw_ea) = e.get("engine_args") {
        let Some(map) = raw_ea.as_object() else {
            return die(format!(
                "{}: engine_args must be a mapping of engine name to arg list",
                served
            ));
        };
        let extra = map.get(&key).or_else(|| {
            if LLAMA_ENGINES.contains(&key.as_str()) {
                map.get("llama.cpp")
            } else {
                None
            }
        });
        if let Some(val) = extra {
            let Some(arr) = val.as_array() else {
                return die(format!(
                    "{}: engine_args.{} must be a list of args",
                    served, key
                ));
            };
            let mut merged = list(out.get("args").unwrap_or(&Value::Null)).to_vec();
            merged.extend(arr.iter().cloned());
            out.insert("args".into(), Value::Array(merged));
        }
    }
    if truthy(get(e, "timeouts")) {
        out.insert(
            "timeouts".into(),
            json!({"responseHeader": get(get(e, "timeouts"), "response_header")}),
        );
    }
    // sd-server answers only `/`, and gufo exposes readiness on `/ready`
    if server == "sd-server" && !out.contains_key("checkEndpoint") {
        out.insert("checkEndpoint".into(), json!("/"));
    } else if key == GUFO_ENGINE && !out.contains_key("checkEndpoint") {
        out.insert("checkEndpoint".into(), json!("/ready"));
    }
    out.insert("engine".into(), json!(key));
    Ok(Value::Object(out))
}

/// the budget less what the residents beside a default-group model occupy.
fn solo_line(
    sel: &Selection,
    reg: &Registry,
    raw: &Registry,
    runtime: &Value,
) -> Result<f64, String> {
    let homes = groups::homes(&groups::derive(sel, reg, raw, runtime));
    let together = sel.residents(false);
    let resident: BTreeMap<String, Option<f64>> = sel
        .items
        .iter()
        .filter(|(s, _)| together.contains(s))
        .map(|(s, i)| {
            let key = get(i, "model").as_str().unwrap_or("");
            (
                s.clone(),
                entry_gib(
                    reg.get(key).unwrap_or(&crate::py::NULL),
                    i,
                    get(runtime, "sizes"),
                    ladder::facts(key, raw),
                    get(runtime, "tensors"),
                ),
            )
        })
        .collect();
    let beside = together
        .iter()
        .find(|s| homes.get(*s).is_some_and(|g| g.contains(DEFAULT_GROUP)))
        .ok_or_else(|| {
            format!(
                "no resident in the {} group to draw the solo line from",
                DEFAULT_GROUP
            )
        })?;
    let companions = companions_gib(beside, &together, &homes, &sel.groups_value(), &resident);
    Ok(((sel.budget - companions) * 10.0).trunc() / 10.0)
}

/// the host config's served lines, each with its engine and server resolved.
pub fn translate(
    cfg: &Value,
    reg: &Registry,
    raw: &Registry,
    runtime: &Value,
) -> Result<Selection, String> {
    let hw = get(cfg, "hardware");
    let selection = get(cfg, "selection");
    let budget =
        num(get(hw, "ram_gib")).unwrap_or(0.0) - num(get(hw, "reserve_gib")).unwrap_or(0.0);
    let bandwidth_gbs = num(get(hw, "bandwidth_gbs"))
        .or_else(|| num(get(hw, "bandwidth")))
        .filter(|v| *v > 0.0)
        .unwrap_or(0.0);
    let flops_tflops = num(get(hw, "flops_tflops"))
        .or_else(|| num(get(hw, "flops")))
        .filter(|v| *v > 0.0)
        .unwrap_or(0.0);
    let mut items = vec![];
    for (served, e) in get(selection, "models").as_object().into_iter().flatten() {
        let model = reg
            .get(get(e, "model").as_str().unwrap_or(""))
            .unwrap_or(&crate::py::NULL);
        items.push((served.clone(), select_entry(served, e, model, cfg)?));
    }
    let clone_params = ["consent_attestation", "spoken_disclaimer"]
        .iter()
        .filter(|k| !get(cfg, k).is_null())
        .map(|k| (k.to_string(), get(cfg, k).clone()))
        .collect();
    let serve_slots = get(cfg, "serve")
        .get("slots")
        .map(|v| parse_slots(v).ok_or_else(|| "serve.slots must be a positive integer".to_string()))
        .transpose()?
        .unwrap_or(1);
    let mut sel = Selection {
        items,
        groups: get(selection, "groups")
            .as_object()
            .into_iter()
            .flatten()
            .map(|(g, a)| (g.clone(), a.clone()))
            .collect(),
        together: list(get(selection, "resident"))
            .iter()
            .filter_map(Value::as_str)
            .map(String::from)
            .collect(),
        budget,
        memory: budget + COMPUTE_RESERVE_GIB,
        bandwidth_gbs,
        flops_tflops,
        serve_slots,
        clone_params,
    };
    if sel.group("solo").is_some() {
        set_floor(&mut sel, json!(UNREACHABLE_GIB));
        let line = match num(get(selection, "solo_min_gib")).filter(|v| *v != 0.0) {
            Some(v) => v,
            None => solo_line(&sel, reg, raw, runtime)?,
        };
        set_floor(&mut sel, json!(line));
    }
    Ok(sel)
}

fn set_floor(sel: &mut Selection, floor: Value) {
    if let Some((_, v)) = sel.groups.iter_mut().find(|(g, _)| g == "solo")
        && let Some(o) = v.as_object_mut()
    {
        o.insert("min_gib".into(), floor);
    }
}

impl Selection {
    /// the residents in served-name order, as the cache rooms read them.
    pub fn residents_sorted(&self) -> Vec<String> {
        self.residents(true)
    }
}
