//! a llama-swap config from a host config and the registry.
//!
//! the server macros carry the engine's argv once, with samplers as macros so
//! one block serves every model. each model entry then states only what
//! differs from those defaults, and every weight, drafter, backend and head
//! flag is generated from a registry fact rather than typed.

use crate::engine::crispasr_fact;
use crate::groups;
use crate::hostmem::{
    DEFAULT_BW_EFF, DEFAULT_FLOPS_EFF, LAZY_ARG, active_b_from_facts, companions_gib,
    drafter_gib_for, entry_gib, gufo_sidecar, gufo_supports_stream_experts, gufo_weight_for,
    item_slots, optimal_draft_n_max, prompt_cache_gib,
};
use crate::ladder::{self, Registry, qfile};
use crate::links;
use crate::py::{self, dumps, get, list, num, show, str_of, truthy};
use crate::selection::{LLAMA_ENGINES, Selection, binary, profile};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// what each weight is loaded as, in argv order
const ROLE_FLAG: [(&str, &str); 10] = [
    ("diffusion", "--diffusion-model"),
    ("uncond", "--uncond-diffusion-model"),
    ("vae", "--vae"),
    ("llm", "--llm"),
    ("model", "--model"),
    ("model-path", "--model-path"),
    ("codec", "--codec-model"),
    ("diarize-embedder", "--diarize-embedder"),
    ("diarize-segment", "--sherpa-segment-model"),
    ("diarize-model", "--diarize-model"),
];
const BACKEND_SERVERS: [&str; 2] = ["crispasr-server", "crispasr-tts-server"];
const FAMILY_SERVERS: [&str; 1] = ["audiocpp-server"];
const CLONING_CAP: &str = "voice cloning";
const LLAMA_SERVERS: [&str; 2] = ["llama-server", "unsloth-llama-server"];
const GUFO_LLM_SERVERS: [&str; 1] = ["gufo-llm"];
const LORA_SERVERS: [&str; 3] = ["llama-server", "unsloth-llama-server", "gufo-llm"];
const PRESERVE_THINKING_LLAMA_ARG: &str = "--reasoning-preserve";
const PRESERVE_THINKING_GUFO_ARG: &str = "--preserve-thinking on";

fn is_gufo_server(server: &str) -> bool {
    server.starts_with("gufo-")
}
const HEAD_RAW: [&str; 2] = ["--embeddings", "--embd-normalize -1"];
/// the architectures whose native head is read over a prompt evaluated in one batch
const NATIVE_ONE_BATCH: [&str; 2] = ["clef", "modern-bert"];
const SAMPLER_MACRO: [(&str, &str); 6] = [
    ("temp", "temp"),
    ("top_p", "top_p"),
    ("top_k", "top_k"),
    ("min_p", "min_p"),
    ("presence_penalty", "pp"),
    ("repeat_penalty", "rp"),
];
pub const IMAGE_FLAG: [(&str, &str); 7] = [
    ("steps", "--steps"),
    ("cfg_scale", "--cfg-scale"),
    ("guidance", "--guidance"),
    ("flow_shift", "--flow-shift"),
    ("sampling_method", "--sampling-method"),
    ("scheduler", "--scheduler"),
    ("sigmas", "--sigmas"),
];
const IMAGE_SERVERS: [&str; 1] = ["sd-server"];
const DEFAULT_CTX: i64 = 4096;
const CTX_SIZE_MACRO: &str = "ctx_size";
const SLOTS_MACRO: &str = "slots";
const CACHE_RAM_MACRO: &str = "cache_ram";
/// the thinking levels clients ask for, and a template's other words for them
const PI_LEVELS: [&str; 7] = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];
const LEVEL_ALIAS: [(&str, &str); 3] = [("none", "off"), ("no_think", "off"), ("disabled", "off")];
const GLOBALS: [(&str, &str); 4] = [
    ("health_check_timeout", "healthCheckTimeout"),
    ("log_level", "logLevel"),
    ("log_to_stdout", "logToStdout"),
    ("start_port", "startPort"),
];

/// the metadata every host shares, which an entry's macros fill in
const GENERIC_META: &str = r#"default_metadata: &default_metadata
  max_tokens: "${ctx}"
  modsi: "${modsi}"
  modso: "${modso}"
  tuned: "${tuned}"
  think: "${think}"
  knob: "${knob}"
  voices: "${voices}"
  diarizes: "${diarizes}"
  registry: "${registry}"

macros:
"#;

const GENERIC_MACROS_TAIL: &str = r#"  "temp": 0.8
  "min_p": 0.1
  "top_p": 0.9
  "top_k": 40
  "pp": 0.0
  "rp": 1.0
  "cache_ram": 0
  "modsi": "text"
  "modso": "text"
  "tuned": "instruct,chat"
  "think": ""
  "knob": ""
  "voices": ""
  "diarizes": ""
  "registry": ""
"#;

fn base_defaults(serve_slots: i64) -> Map<String, Value> {
    let mut m = Map::new();
    for (k, v) in [
        ("ctx", json!(DEFAULT_CTX)),
        (CTX_SIZE_MACRO, json!(DEFAULT_CTX * serve_slots)),
        (SLOTS_MACRO, json!(serve_slots)),
        ("temp", json!(0.8)),
        ("min_p", json!(0.1)),
        ("top_p", json!(0.9)),
        ("top_k", json!(40)),
        ("pp", json!(0.0)),
        ("rp", json!(1.0)),
        ("cache_ram", json!(0)),
        ("modsi", json!("text")),
        ("modso", json!("text")),
        ("tuned", json!("instruct,chat")),
        ("think", json!("")),
        ("knob", json!("")),
        ("voices", json!("")),
        ("diarizes", json!("")),
        ("registry", json!("")),
    ] {
        m.insert(k.into(), v);
    }
    m
}

fn flag(role: &str) -> Option<&'static str> {
    ROLE_FLAG.iter().find(|(r, _)| *r == role).map(|(_, f)| *f)
}

fn head(arg: &str) -> &str {
    arg.split(' ').next().unwrap_or(arg)
}

/// `${name}` from the host config's own vars, never from the environment.
fn expand(value: &str, vars: &Value) -> String {
    let mut out = value.to_string();
    for (k, v) in vars.as_object().into_iter().flatten() {
        out = out.replace(&format!("${{{}}}", k), &show(v));
    }
    out
}

/// llama.cpp's argv for this host: samplers by macro, the rest from `serve`.
fn llama_macro(engine: &Value, serve: &Value) -> Vec<String> {
    let mut lines: Vec<String> = [binary(engine, "llama-server")]
        .into_iter()
        .chain(
            [
                "--port ${PORT}",
                "--temp ${temp}",
                "--min-p ${min_p}",
                "--top-p ${top_p}",
                "--top-k ${top_k}",
                "--presence-penalty ${pp}",
                "--repeat-penalty ${rp}",
            ]
            .map(String::from),
        )
        .collect();
    if get(serve, "offload").as_str().unwrap_or("all") == "all" {
        lines.push("--fit off".into());
    }
    lines.extend([
        format!("--ctx-size ${{{}}}", CTX_SIZE_MACRO),
        "--n-gpu-layers all".into(),
        "--n-gpu-layers-draft all".into(),
        format!("--parallel ${{{}}}", SLOTS_MACRO),
        format!("--cache-ram ${{{}}}", CACHE_RAM_MACRO),
    ]);
    let kv = get(serve, "kv_type").as_str().unwrap_or("f16");
    if kv != "f16" {
        lines.extend([
            format!("--cache-type-k {}", kv),
            format!("--cache-type-v {}", kv),
        ]);
    }
    lines
}

/// crispasr serves both directions from one binary, as two macros.
fn crispasr_macros(engine: &Value, vars: &Value) -> Vec<(String, Vec<String>)> {
    let mut head = vec![
        binary(engine, "crispasr"),
        "--server".into(),
        "--port ${PORT}".into(),
    ];
    if let Some(t) = num(get(engine, "threads")).filter(|t| *t != 0.0) {
        head.push(format!("--threads {}", t as i64));
    }
    let (asr, tts) = (get(engine, "asr"), get(engine, "tts"));
    let mut a = head.clone();
    if let Some(vad) = str_of(get(asr, "vad_model")).filter(|v| !v.is_empty()) {
        a.extend([
            "--vad".to_string(),
            format!("--vad-model {}", links::rewrite_hf_uris(&expand(vad, vars))),
        ]);
    }
    for (field, flag) in [
        ("diarize_method", "--diarize-method"),
        ("diarize_model", "--diarize-model"),
        ("segment_model", "--sherpa-segment-model"),
        ("diarize_embedder", "--diarize-embedder"),
    ] {
        if truthy(get(asr, field)) {
            let val = links::rewrite_hf_uris(&expand(&show(get(asr, field)), vars));
            a.push(format!("{} {}", flag, val));
        }
    }
    let mut t = head;
    if truthy(get(tts, "voice_dir")) {
        t.push(format!(
            "--voice-dir {}",
            expand(&show(get(tts, "voice_dir")), vars)
        ));
    }
    // crispasr refuses one of these without the other
    let mark = get(tts, "watermark");
    if mark == &Value::Bool(false) || mark == "off" {
        t.extend([
            "--accept-marking-responsibility".to_string(),
            "--no-watermark".into(),
        ]);
    }
    vec![
        ("crispasr-server".into(), a),
        ("crispasr-tts-server".into(), t),
    ]
}

/// gufo server macros for every gufo modality used by this host (defaulting to `gufo-llm`).
fn gufo_macros(engine: &Value, sel: &Selection, extra: &[String]) -> Vec<(String, Vec<String>)> {
    let mut kinds: Vec<String> = sel
        .items
        .iter()
        .filter_map(|(_, item)| get(item, "server").as_str())
        .filter_map(|s| s.strip_prefix("gufo-"))
        .map(String::from)
        .collect();
    kinds.sort();
    kinds.dedup();
    if kinds.is_empty() {
        kinds.push("llm".into());
    }
    let has_host = extra.iter().any(|a| matches!(head(a), "--host" | "-i"));
    kinds
        .into_iter()
        .map(|kind| {
            let mut argv = vec![binary(engine, "gufo"), "serve".into(), kind.clone()];
            if !has_host {
                argv.push("--host 127.0.0.1".into());
            }
            argv.push("--port ${PORT}".into());
            if kind == "llm" {
                argv.extend(
                    [
                        "--context ${ctx}",
                        "--sessions ${slots}",
                        "--temperature ${temp}",
                        "--top-p ${top_p}",
                        "--top-k ${top_k}",
                        "--min-p ${min_p}",
                        "--presence-penalty ${pp}",
                        "--repeat-penalty ${rp}",
                    ]
                    .into_iter()
                    .map(String::from),
                );
            }
            (format!("gufo-{}", kind), argv)
        })
        .collect()
}

/// {macro name: argv lines} for every enabled engine, in the config's order.
fn server_macros(cfg: &Value, sel: &Selection) -> Result<Vec<(String, Vec<String>)>, String> {
    let (vars, serve) = (get(cfg, "vars"), get(cfg, "serve"));
    let mut out: Vec<(String, Vec<String>)> = vec![];
    let mut put = |name: String, argv: Vec<String>| match out.iter_mut().find(|(n, _)| *n == name) {
        Some(slot) => slot.1 = argv,
        None => out.push((name, argv)),
    };
    for (key, engine) in get(cfg, "engines").as_object().into_iter().flatten() {
        if get(engine, "enabled") == &Value::Bool(false) {
            continue;
        }
        let extra: Vec<String> = list(get(engine, "args"))
            .iter()
            .map(|a| links::rewrite_hf_uris(&expand(&show(a), vars)))
            .collect();
        let with = |mut argv: Vec<String>| {
            argv.extend(extra.iter().cloned());
            argv
        };
        if LLAMA_ENGINES.contains(&key.as_str()) {
            put(
                binary(engine, "llama-server"),
                with(llama_macro(engine, serve)),
            );
        } else if key == "crispasr" {
            for (name, argv) in crispasr_macros(engine, vars) {
                put(name, with(argv));
            }
        } else if key == "stable-diffusion.cpp" {
            put(
                "sd-server".into(),
                with(vec![
                    binary(engine, "sd-server"),
                    "--listen-port ${PORT}".into(),
                ]),
            );
        } else if key == "audio.cpp" {
            let mut argv = vec![binary(engine, "audiocpp_server"), "--port ${PORT}".into()];
            if let Some(b) = str_of(get(engine, "backend")).filter(|b| !b.is_empty()) {
                argv.push(format!("--backend {}", b));
            }
            if let Some(t) = num(get(engine, "threads")).filter(|t| *t != 0.0) {
                argv.push(format!("--threads {}", t as i64));
            }
            put("audiocpp-server".into(), with(argv));
        } else if key == "gufo" {
            for (name, argv) in gufo_macros(engine, sel, &extra) {
                put(name, with(argv));
            }
        } else {
            return Err(format!("engine {}: no argv known for it here", key));
        }
    }
    Ok(out)
}

/// the global settings, the shared defaults and every server macro.
fn base_text(
    cfg: &Value,
    macros: &[(String, Vec<String>)],
    serve_slots: i64,
    models_dir: &str,
) -> Result<String, String> {
    let sm = get(cfg, "server_manager");
    let kind = get(sm, "kind").as_str().unwrap_or("llama-swap");
    if kind != "llama-swap" {
        return Err(format!(
            "server_manager {}: only llama-swap is emitted",
            kind
        ));
    }
    let lines: Vec<String> = GLOBALS
        .iter()
        .filter(|(new, _)| sm.get(*new).is_some())
        .map(|(new, old)| format!("{}: {}", old, dumps(get(sm, new))))
        .collect();
    let mut out = format!(
        "{}\n\n{}  \"ctx\": {}\n  \"{}\": {}\n  \"{}\": {}\n{}",
        lines.join("\n"),
        GENERIC_META,
        DEFAULT_CTX,
        CTX_SIZE_MACRO,
        DEFAULT_CTX * serve_slots,
        SLOTS_MACRO,
        serve_slots,
        GENERIC_MACROS_TAIL
    );
    if let Some(home) = get(get(cfg, "vars"), "home")
        .as_str()
        .filter(|h| !h.is_empty())
    {
        out += &format!("  \"home\": {}\n", dumps(&json!(home)));
    }
    out += &format!(
        "  \"{}\": {}\n",
        links::MODELS_DIR_MACRO,
        dumps(&json!(models_dir))
    );
    for (name, argv) in macros {
        out += &format!("\n  \"{}\": |\n", name);
        out += &argv
            .iter()
            .map(|a| format!("    {}\n", a))
            .collect::<String>();
    }
    Ok(out)
}

struct Ctx<'a> {
    cfg: &'a Value,
    reg: &'a Registry,
    raw: &'a Registry,
    runtime: &'a Value,
    base: Map<String, Value>,
    sel: &'a Selection,
}

/// whether the served GGUF repo carries an mmproj projector file.
fn repo_has_mmproj(m: &Value, q: &Value, runtime: &Value) -> bool {
    let Some(repo) = str_of(get(q, "repo")).filter(|r| !r.is_empty()) else {
        return false;
    };
    if list(get(m, "rows"))
        .iter()
        .any(|r| get(r, "repo").as_str() == Some(repo) && truthy(get(r, "mmproj")))
    {
        return true;
    }
    get(get(runtime, "sizes"), repo)
        .as_object()
        .is_some_and(|files| {
            files
                .keys()
                .any(|k| k.to_ascii_lowercase().starts_with("mmproj"))
        })
}

/// emit `--chat-template-file` when a repo declares a llama.cpp template override
/// and the host configures `templates_dir` (and does not override it in `args:`).
fn chat_template_arg(
    ctx: &Ctx,
    item: &Value,
    q: Option<&Value>,
    args: &[String],
) -> Option<String> {
    if args
        .iter()
        .any(|a| matches!(head(a), "--chat-template-file" | "--chat-template"))
    {
        return None;
    }
    let name = q
        .and_then(|q| str_of(get(q, "chat_template")))
        .filter(|s| !s.is_empty())?;
    if name.starts_with('/') || name.starts_with('~') {
        return Some(format!("--chat-template-file {}", name));
    }
    let vars = get(ctx.cfg, "vars");
    let eng_key = str_of(get(item, "engine")).unwrap_or("llama.cpp");
    let dir = str_of(get(get(get(ctx.cfg, "engines"), eng_key), "templates_dir"))
        .or_else(|| str_of(get(vars, "templates_dir")))
        .map(|d| expand(d, vars))
        .filter(|d| !d.is_empty())?;
    Some(format!(
        "--chat-template-file {}/{}",
        dir.trim_end_matches('/'),
        name
    ))
}

impl Ctx<'_> {
    fn facts(&self, key: &str) -> &Value {
        ladder::facts(key, self.raw)
    }
}

/// the licence crispasr makes the caller name before it will fetch, or None.
fn licence_gate(
    ctx: &Ctx,
    backend: &str,
    declared: Option<&Value>,
    model: &str,
) -> Result<Option<String>, String> {
    let published = get(get(get(ctx.runtime, "crispasr"), "accept_license"), backend);
    if let Some(d) = declared {
        if truthy(published) && d != published {
            return Err(format!(
                "{}: the registry names `--accept-license {}` for backend {} \
                                but crispasr's catalog names {}",
                model,
                show(d),
                backend,
                show(published)
            ));
        }
        return Ok(Some(show(d)));
    }
    Ok(str_of(published)
        .filter(|p| !p.is_empty())
        .map(String::from))
}

/// the filters carrying this host's answers for a cloning backend, or None.
fn clone_filters(ctx: &Ctx, backend: &str) -> Option<Value> {
    let caps = list(get(get(get(ctx.runtime, "crispasr"), "caps"), backend));
    let params = &ctx.sel.clone_params;
    if params.is_empty() || !caps.iter().any(|c| c == CLONING_CAP) {
        return None;
    }
    Some(json!({"setParams": params}))
}

fn voices_for(ctx: &Ctx, q: Option<&Value>) -> Vec<String> {
    let Some(q) = q else { return vec![] };
    let key = format!("{}:{}", get(q, "repo").as_str().unwrap_or(""), qfile(q));
    list(get(get(ctx.runtime, "voices"), &key))
        .iter()
        .map(show)
        .collect()
}

/// whether the server macro already passes `flag want`; a disagreement stops.
fn macro_pins(
    ctx: &Ctx,
    server: &str,
    flag: &str,
    want: &str,
    model: &str,
) -> Result<bool, String> {
    let body = ctx.base.get(server).and_then(Value::as_str).unwrap_or("");
    for line in body.lines() {
        let (h, val) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        if h == flag {
            if val.trim() != want {
                return Err(format!(
                    "{}: the {} macro pins `{} {}` but the registry names {}",
                    model,
                    server,
                    flag,
                    val.trim(),
                    want
                ));
            }
            return Ok(true);
        }
    }
    Ok(false)
}

/// the chat-template kwarg a model's thinking is set through, or None.
fn thinking_knob(facts: &Value) -> Option<String> {
    let knobs: Vec<&str> = list(get(get(facts, "thinking"), "knob"))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let graded: Vec<&str> = knobs
        .iter()
        .copied()
        .filter(|k| *k != "enable_thinking")
        .collect();
    graded.first().or(knobs.first()).map(|k| k.to_string())
}

/// thinking levels the template accepts, in the clients' ascending order, as
/// `level` or `level=word` where the template's word differs.
fn accepted_levels(facts: &Value, m: &Value) -> Vec<String> {
    let t = get(facts, "thinking");
    if get(t, "value_type") == "float" {
        return vec![];
    }
    let levels: Vec<String> = if truthy(get(t, "levels")) {
        list(get(t, "levels")).iter().rev().map(show).collect()
    } else {
        list(get(get(m, "thinking"), "accepts"))
            .iter()
            .map(show)
            .collect()
    };
    let toggle = truthy(get(t, "toggle"));
    if levels.is_empty() {
        return if toggle {
            vec!["off".into(), "high".into()]
        } else {
            vec![]
        };
    }
    let mut pairs: BTreeMap<usize, (String, String)> = BTreeMap::new();
    if toggle {
        pairs.insert(0, ("off".into(), "off".into()));
    }
    for lv in levels {
        let pi = LEVEL_ALIAS
            .iter()
            .find(|(w, _)| *w == lv)
            .map(|(_, p)| p.to_string())
            .unwrap_or_else(|| lv.clone());
        if let Some(i) = PI_LEVELS.iter().position(|p| *p == pi) {
            pairs.insert(i, (pi, lv));
        }
    }
    pairs
        .into_values()
        .map(|(pi, lv)| {
            if pi == lv {
                pi
            } else {
                format!("{}={}", pi, lv)
            }
        })
        .collect()
}

/// the argv that makes a server hand out the states this model's head reads.
fn head_args(
    item: &Value,
    m: &Value,
    q: Option<&Value>,
    server: &str,
) -> Result<Vec<String>, String> {
    let qv = q.unwrap_or(&py::NULL);
    let readout = py::or(get(qv, "readout"), get(m, "readout"));
    let ctx = num(get(item, "context"))
        .filter(|c| *c != 0.0)
        .map(|c| c as i64);
    let batch: Vec<String> = ctx
        .map(|c| {
            vec![
                format!("--batch-size {}", c),
                format!("--ubatch-size {}", c),
            ]
        })
        .unwrap_or_default();
    if get(readout, "kind") == "native" {
        let arch = get(py::or(get(qv, "runtime"), get(m, "runtime")), "arch");
        return Ok(if NATIVE_ONE_BATCH.iter().any(|a| arch == *a) {
            batch
        } else {
            vec![]
        });
    }
    let reads = get(get(readout, "head"), "reads");
    let model = show(get(item, "model"));
    if !truthy(reads) {
        let embeds = list(get(get(m, "modalities"), "output"))
            .iter()
            .any(|o| o == "embeddings");
        return Ok(if embeds && LLAMA_SERVERS.contains(&server) {
            std::iter::once("--embeddings".to_string())
                .chain(batch)
                .collect()
        } else {
            vec![]
        });
    }
    if !LLAMA_SERVERS.contains(&server) {
        return Err(format!(
            "{}: its head reads hidden states and {} has no argv for that",
            model, server
        ));
    }
    let pooling = match get(reads, "states").as_str() {
        Some("last") => "--pooling last",
        Some("all") => "--pooling none",
        other => {
            return Err(format!(
                "{}: readout.head.reads.states {:?} has no {} argv \
                                     (known: all, last)",
                model, other, server
            ));
        }
    };
    Ok(HEAD_RAW
        .iter()
        .map(|s| s.to_string())
        .chain([pooling.to_string()])
        .chain(batch)
        .collect())
}

/// the adapters this entry loads over its weights (registry `adapter` + host `adapters`).
fn lora_args(item: &Value, m: &Value, server: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let lora = get(m, "adapter");
    if truthy(lora) {
        if !LORA_SERVERS.contains(&server) {
            return Err(format!(
                "{}: its lora loads on llama-server or gufo-llm, and {} takes none",
                show(get(item, "model")),
                server
            ));
        }
        let scale = num(get(lora, "scale")).unwrap_or(1.0);
        out.push(format!(
            "--lora-scaled {}:{}",
            links::swap_path(&show(get(lora, "repo")), &show(get(lora, "file"))),
            py::g(scale)
        ));
    }
    let default_quant = get(item, "quant").as_str().unwrap_or("");
    let host_adapters = crate::selection::parse_adapters(get(item, "adapters"), default_quant)?;
    if !host_adapters.is_empty() {
        if !LORA_SERVERS.contains(&server) {
            return Err(format!(
                "{}: adapters load on llama-server or gufo-llm, and {} takes none",
                show(get(item, "model")),
                server
            ));
        }
        for a in host_adapters {
            let path = links::swap_path(&a.repo, &a.fragment);
            match a.scale {
                Some(scale) => out.push(format!("--lora-scaled {}:{}", path, py::g(scale))),
                None => out.push(format!("--lora {}", path)),
            }
        }
    }
    Ok(out)
}

/// model, sidecar, alias, and runtime flags for a `gufo-*` server entry.
#[allow(clippy::too_many_arguments)]
fn gufo_entry_args(
    served: &str,
    item: &Value,
    m: &Value,
    q: Option<&Value>,
    prof: &Value,
    server: &str,
    room: Option<f64>,
    args: &[String],
) -> Vec<String> {
    let has = |f: &str| args.iter().any(|a| head(a) == f);
    let mut out = Vec::new();
    if !has("--model") && !has("-m") {
        let w = gufo_weight_for(m, q);
        if let Some(w) = w
            && let Some(repo) = get(w, "repo").as_str().filter(|s| !s.is_empty())
        {
            let file = get(w, "file").as_str().unwrap_or("");
            out.push(format!("--model {}", links::swap_path(repo, file)));
        } else if let Some(q) = q {
            out.push(format!(
                "--model {}",
                links::swap_path(&show(get(q, "repo")), qfile(q))
            ));
        } else if let Some(repo) = get(item, "model").as_str().filter(|s| !s.is_empty()) {
            out.push(format!("--model {}", links::swap_path(repo, "")));
        }
    }
    if !has("--served-model-name") {
        out.push(format!("--served-model-name {}", served));
        for alias in list(get(item, "aliases")).iter().filter_map(Value::as_str) {
            if alias != served {
                out.push(format!("--served-model-name {}", alias));
            }
        }
    }
    if GUFO_LLM_SERVERS.contains(&server) {
        if !has("--mmproj")
            && let Some(mm) = gufo_sidecar(m, q, &["mmproj"])
            && let (Some(r), Some(f)) = (get(mm, "repo").as_str(), get(mm, "file").as_str())
        {
            out.push(format!("--mmproj {}", links::swap_path(r, f)));
        }
        let spec_off = get(item, "speculative") == &Value::Bool(false)
            || q.is_some_and(|q| get(q, "speculative") == &Value::Bool(false));
        let serve = get(get(m, "gufo"), "serve");
        if !spec_off
            && !has("--speculative")
            && let Some(mode) = get(serve, "speculative").as_str().filter(|s| !s.is_empty())
        {
            let draft_flag = list(get(serve, "flags"))
                .iter()
                .filter_map(Value::as_str)
                .find(|f| *f != "model" && f.ends_with("-model"));
            let parts: &[&str] = match mode {
                "dflash2" | "dflash" => &["dflash2", "dflash"],
                "dspark" => &["dspark"],
                "mtp" => &["mtp"],
                other => &[other],
            };
            if let (Some(df), Some(d)) = (draft_flag, gufo_sidecar(m, q, parts))
                && let (Some(r), Some(f)) = (get(d, "repo").as_str(), get(d, "file").as_str())
            {
                out.push(format!("--speculative {}", mode));
                out.push(format!("--{} {}", df, links::swap_path(r, f)));
            }
        }
        if !has("--think") && get(prof, "thinking").as_str() == Some("off") {
            out.push("--think off".into());
        }
        if truthy(get(item, "preserve_thinking")) && !has("--preserve-thinking") {
            out.push(PRESERVE_THINKING_GUFO_ARG.into());
        }
        if gufo_supports_stream_experts(m)
            && room.is_some_and(|r| r < 0.0)
            && !has("--stream-experts")
            && !has("--expert-cache-bytes")
        {
            out.push("--stream-experts".into());
        }
    }
    out
}

/// the generation flags an image profile sets, less any argv already sets.
fn image_args(
    item: &Value,
    prof: &Value,
    server: &str,
    args: &[String],
) -> Result<Vec<String>, String> {
    let fields: Vec<(&str, &str)> = IMAGE_FLAG
        .iter()
        .copied()
        .filter(|(f, _)| prof.get(*f).is_some())
        .collect();
    if fields.is_empty() {
        return Ok(vec![]);
    }
    if !IMAGE_SERVERS.contains(&server) {
        return Err(format!(
            "{}: its image profile sets {} for sd-server, and {} draws nothing",
            show(get(item, "model")),
            fields.iter().map(|f| f.0).collect::<Vec<_>>().join(", "),
            server
        ));
    }
    let typed: Vec<&str> = args.iter().map(|a| head(a)).collect();
    Ok(fields
        .iter()
        .filter(|(_, flag)| !typed.contains(flag))
        .map(|(f, flag)| {
            let v = get(prof, f);
            let val = match v {
                Value::Array(a) => a.iter().map(show).collect::<Vec<_>>().join(","),
                other => show(other),
            };
            format!("{} {}", flag, val)
        })
        .collect())
}

/// --rope-scaling flags for a context beyond the model's own window.
fn rope_args(item: &Value, facts: &Value) -> Vec<String> {
    let Some(ctx) = num(get(item, "context")).filter(|c| *c != 0.0) else {
        return vec![];
    };
    if !truthy(get(item, "extended")) {
        return vec![];
    }
    let native = ["context_native", "context_gguf"]
        .iter()
        .filter_map(|k| num(get(facts, k)).filter(|v| *v != 0.0))
        .reduce(f64::min);
    let orig = num(get(get(facts, "rope"), "original"))
        .filter(|v| *v != 0.0)
        .or(native);
    match (native, orig) {
        (Some(native), Some(orig)) if ctx > native => vec![
            "--rope-scaling yarn".into(),
            format!("--yarn-orig-ctx {}", orig as i64),
            format!("--rope-scale {}", py::g(py::round(ctx / orig, 4))),
        ],
        _ => vec![],
    }
}

/// the prompt cache this entry's server keeps, or None for the default.
fn cache_ram_mib(ctx: &Ctx, item: &Value, server: &str, room: Option<f64>) -> Option<i64> {
    let body = ctx.base.get(server).and_then(Value::as_str).unwrap_or("");
    if !body.contains(&format!("${{{}}}", CACHE_RAM_MACRO)) {
        return None;
    }
    let key = get(item, "model").as_str().unwrap_or("");
    let gib = prompt_cache_gib(
        ctx.facts(key),
        num(get(item, "context")),
        item_slots(item),
        room,
    )?;
    Some((gib * 1024.0 - 1e-6).ceil() as i64)
}

/// {served: gib its prompt cache may take}: the budget less the entry and the
/// residents beside it.
fn cache_rooms(ctx: &Ctx, membership: &[(String, Vec<String>)]) -> BTreeMap<String, f64> {
    let sel = ctx.sel;
    let resident: BTreeMap<String, Option<f64>> = sel
        .entries()
        .into_iter()
        .map(|(s, i)| {
            let key = get(i, "model").as_str().unwrap_or("");
            (
                s,
                entry_gib(
                    ctx.reg.get(key).unwrap_or(&py::NULL),
                    i,
                    get(ctx.runtime, "sizes"),
                    ctx.facts(key),
                    get(ctx.runtime, "tensors"),
                ),
            )
        })
        .collect();
    let together = sel.residents_sorted();
    let homes = groups::homes(membership);
    let groups = sel.groups_value();
    resident
        .iter()
        .filter_map(|(s, r)| {
            r.map(|r| {
                (
                    s.clone(),
                    sel.budget - r - companions_gib(s, &together, &homes, &groups, &resident),
                )
            })
        })
        .collect()
}

struct Block {
    unlisted: bool,
    aliases: Option<Value>,
    check_endpoint: Option<Value>,
    use_model_name: Option<Value>,
    timeouts: Option<Value>,
    filters: Option<Value>,
    macros: Vec<(String, Value)>,
    cmd: Vec<String>,
}

/// one llama-swap model entry.
fn model_block(ctx: &Ctx, served: &str, item: &Value, room: Option<f64>) -> Result<Block, String> {
    let key = get(item, "model").as_str().unwrap_or("");
    let m = ctx.reg.get(key).unwrap_or(&py::NULL);
    let facts = ctx.facts(key);
    let prof = profile(m, item);
    let mods = get(m, "modalities");
    let server = get(item, "server")
        .as_str()
        .unwrap_or("llama-server")
        .to_string();
    let gufo = is_gufo_server(&server);
    let gufo_checkpoint = gufo && list(get(get(m, "gufo"), "rungs")).is_empty();
    let has_quant = get(item, "quant").as_str().is_some_and(|s| !s.is_empty())
        || get(item, "repo").as_str().is_some_and(|s| !s.is_empty());
    let found = ladder::resolve(item, m);
    let q = if gufo_checkpoint && !has_quant {
        None
    } else {
        found.first()
    };
    if q.is_none() && truthy(get(m, "rungs")) && !gufo_checkpoint {
        let has: Vec<String> = list(get(m, "rungs"))
            .iter()
            .map(|w| {
                let (r, f) = ladder::ident(w);
                format!("{}:{}", r, f)
            })
            .collect();
        return Err(format!(
            "{}: no rung matches repo={:?} quant={:?}; has {}",
            key,
            get(item, "repo").as_str(),
            get(item, "quant").as_str(),
            has.join(", ")
        ));
    }

    // only a macro that differs from the shared default is written
    let mut macros: Vec<(String, Value)> = vec![];
    let mut put = |k: &str, v: Option<Value>| {
        if let Some(v) = v
            && !ctx.base.get(k).is_some_and(|b| py::eq(b, &v))
        {
            macros.push((k.to_string(), v));
        }
    };
    let server_body = ctx.base.get(&server).and_then(Value::as_str).unwrap_or("");
    put("ctx", item.get("context").filter(|v| !v.is_null()).cloned());
    if server_body.contains(&format!("${{{}}}", CTX_SIZE_MACRO)) {
        let slots = num(get(item, "slots"))
            .map(|s| s as i64)
            .unwrap_or(ctx.sel.serve_slots)
            .max(1);
        let per_slot_ctx = num(get(item, "context"))
            .map(|c| c as i64)
            .unwrap_or(DEFAULT_CTX);
        put(CTX_SIZE_MACRO, Some(json!(per_slot_ctx * slots)));
        put(SLOTS_MACRO, Some(json!(slots)));
    } else if server_body.contains(&format!("${{{}}}", SLOTS_MACRO)) {
        let slots = num(get(item, "slots"))
            .map(|s| s as i64)
            .unwrap_or(ctx.sel.serve_slots)
            .max(1);
        put(SLOTS_MACRO, Some(json!(slots)));
    }
    for (field, macro_) in SAMPLER_MACRO {
        if let Some(v) = prof.get(field) {
            put(macro_, Some(v.clone()));
        }
    }
    let kind = get(m, "kind").as_str().unwrap_or("text");
    if kind == "text" {
        let levels = accepted_levels(facts, m);
        put(
            "think",
            (!levels.is_empty()).then(|| json!(levels.join(","))),
        );
        put(
            "knob",
            if levels.is_empty() {
                None
            } else {
                thinking_knob(facts).map(Value::from)
            },
        );
    }
    let tuned = list(get(prof, "tuned"));
    put(
        "tuned",
        if !tuned.is_empty() {
            Some(json!(tuned.iter().map(show).collect::<Vec<_>>().join(",")))
        } else if kind != "text" {
            Some(json!("base"))
        } else {
            None
        },
    );
    let llama = LLAMA_SERVERS.contains(&server.as_str());
    let mut args: Vec<String> = list(get(item, "args"))
        .iter()
        .map(|a| links::rewrite_hf_uris(&show(a)))
        .collect();
    let has_mmproj_arg = args
        .iter()
        .any(|a| matches!(head(a), "--mmproj" | "--mmproj-url"));
    let drop_mm =
        llama && !has_mmproj_arg && q.is_some_and(|q| !repo_has_mmproj(m, q, ctx.runtime));
    for (k, side) in [("modsi", "input"), ("modso", "output")] {
        let vals: Vec<String> = list(get(mods, side))
            .iter()
            .map(show)
            .filter(|v| {
                !(k == "modsi" && drop_mm && matches!(v.as_str(), "image" | "video" | "audio"))
            })
            .collect();
        put(k, (!vals.is_empty()).then(|| json!(vals.join(","))));
    }
    let voices = voices_for(ctx, q);
    put(
        "voices",
        (!voices.is_empty()).then(|| json!(voices.join(","))),
    );
    if truthy(get(get(m, "crispasr"), "labels_speakers")) {
        put("diarizes", Some(json!("native")));
    }
    put("registry", Some(json!(key)));
    put(
        CACHE_RAM_MACRO,
        cache_ram_mib(ctx, item, &server, room).map(Value::from),
    );

    let mut cmd = vec![format!("${{{}}}", server)];
    let mut filters = None;
    if let Some(backend) = crispasr_fact(q, m, "backend").map(show)
        && BACKEND_SERVERS.contains(&server.as_str())
    {
        cmd.push(format!("--backend {}", backend));
        filters = clone_filters(ctx, &backend);
        let gate = licence_gate(ctx, &backend, crispasr_fact(q, m, "accept_license"), key)?;
        if let Some(gate) = gate
            && !macro_pins(ctx, &server, "--accept-license", &gate, key)?
        {
            cmd.push(format!("--accept-license {}", gate));
        }
    }
    let family = if FAMILY_SERVERS.contains(&server.as_str()) {
        str_of(get(m, "audiocpp"))
            .filter(|f| !f.is_empty())
            .map(String::from)
    } else {
        None
    };
    if let Some(f) = &family {
        cmd.push(format!("--family {}", f));
    }

    // weights the registry knows the role of are generated, main weights first
    let mut weights: Vec<&Value> = q
        .into_iter()
        .chain(list(get(m, "components")))
        .filter(|w| truthy(get(w, "role")))
        .collect();
    let mut unknown: Vec<String> = weights
        .iter()
        .map(|w| show(get(w, "role")))
        .filter(|r| flag(r).is_none())
        .collect();
    unknown.sort();
    unknown.dedup();
    if !unknown.is_empty() {
        return Err(format!(
            "{}: no argv flag for registry role {}",
            key,
            unknown.join(", ")
        ));
    }
    let order = |w: &&Value| ROLE_FLAG.iter().position(|(r, _)| get(w, "role") == *r);
    weights.sort_by_key(order);
    for w in &weights {
        let (f, r) = (
            flag(&show(get(w, "role"))).unwrap_or(""),
            links::swap_path(&show(get(w, "repo")), qfile(w)),
        );
        if !macro_pins(ctx, &server, f, &r, key)? {
            cmd.push(format!("{} {}", f, r));
        }
    }
    if !weights.is_empty() {
        let generated: Vec<&str> = weights
            .iter()
            .filter_map(|w| flag(&show(get(w, "role"))))
            .collect();
        args.retain(|a| !generated.contains(&head(a)));
    }
    let weight_flags: Vec<&str> = ROLE_FLAG.iter().map(|(_, f)| *f).chain(["-m"]).collect();
    let resolves_own = !weights.is_empty() || args.iter().any(|a| weight_flags.contains(&head(a)));
    if gufo {
        cmd.extend(gufo_entry_args(
            served, item, m, q, prof, &server, room, &args,
        ));
    } else if let (Some(q), false) = (q, resolves_own) {
        cmd.push(format!("--hf-repo {}:{}", show(get(q, "repo")), qfile(q)));
    }
    // a drafter is a property of the gguf, and a line can still opt out or override n_max
    let mut spec = get(m, "speculative");
    let off = &Value::Bool(false);
    let item_spec = get(item, "speculative");
    if item_spec == off || q.is_some_and(|q| get(q, "speculative") == off) {
        spec = &py::NULL;
    }
    if truthy(spec) && llama && !resolves_own {
        let own_repo = q.map(|q| get(q, "repo")).unwrap_or(&py::NULL);
        if truthy(get(spec, "repo"))
            && get(spec, "repo") != own_repo
            && !args.iter().any(|a| head(a) == "--hf-repo-draft")
        {
            cmd.push(format!(
                "--hf-repo-draft {}:{}",
                show(get(spec, "repo")),
                show(get(spec, "quant"))
            ));
        }
        let spec_type = get(item_spec, "type")
            .as_str()
            .filter(|s| !s.is_empty())
            .or_else(|| get(spec, "type").as_str().filter(|s| !s.is_empty()));
        if let Some(st) = spec_type {
            if !args.iter().any(|a| head(a) == "--spec-type") {
                cmd.push(format!("--spec-type {}", st));
            }
            let explicit_n = num(get(item_spec, "n_max"));
            let n_max = if let Some(n) = explicit_n {
                Some(n as i64)
            } else if let Some(n_cap) = num(get(spec, "n_max"))
                .filter(|n| *n > 0.0)
                .map(|n| n as usize)
            {
                let tuned = if ctx.sel.bandwidth_gbs > 0.0 && ctx.sel.flops_tflops > 0.0 {
                    let act = active_b_from_facts(facts).unwrap_or(0.0);
                    let total = num(get(facts, "params_total_b"))
                        .filter(|v| *v > 0.0)
                        .unwrap_or(act);
                    let sizes = get(ctx.runtime, "sizes");
                    let bpw = q
                        .and_then(|q| ladder::size(q, sizes))
                        .filter(|bytes| *bytes > 0.0 && total > 0.0)
                        .map(|bytes| bytes * 8.0 / (total * 1e9))
                        .unwrap_or(0.0);
                    let dgib =
                        drafter_gib_for(m, q.and_then(|q| get(q, "repo").as_str()), sizes, true);
                    optimal_draft_n_max(
                        st,
                        n_cap,
                        act,
                        bpw,
                        dgib,
                        ctx.sel.bandwidth_gbs,
                        ctx.sel.flops_tflops,
                        DEFAULT_BW_EFF,
                        DEFAULT_FLOPS_EFF,
                    )
                } else {
                    n_cap
                };
                Some(tuned as i64)
            } else {
                None
            };
            if let Some(n) = n_max.filter(|n| *n > 0)
                && !args.iter().any(|a| head(a) == "--spec-draft-n-max")
            {
                cmd.push(format!("--spec-draft-n-max {}", n));
            }
        }
    }
    if llama {
        cmd.extend(rope_args(item, facts));
        if let Some(arg) = chat_template_arg(ctx, item, q, &args) {
            cmd.push(arg);
        }
        if truthy(get(item, "lazy")) && !args.iter().any(|a| head(a) == "--lazy-mode") {
            cmd.push(LAZY_ARG.into());
        }
        if truthy(get(item, "preserve_thinking"))
            && !args.iter().any(|a| head(a) == PRESERVE_THINKING_LLAMA_ARG)
        {
            cmd.push(PRESERVE_THINKING_LLAMA_ARG.into());
        }
    }
    cmd.extend(lora_args(item, m, &server)?);
    let typed: Vec<String> = args.iter().map(|a| head(a).to_string()).collect();
    cmd.extend(
        head_args(item, m, q, &server)?
            .into_iter()
            .filter(|a| !typed.iter().any(|t| t == head(a))),
    );
    cmd.extend(image_args(item, prof, &server, &args)?);
    cmd.extend(args);

    let opt = |k: &str| item.get(k).filter(|v| !v.is_null()).cloned();
    Ok(Block {
        unlisted: truthy(get(item, "unlisted")),
        aliases: opt("aliases").filter(truthy),
        check_endpoint: opt("checkEndpoint"),
        use_model_name: opt("useModelName").or(family.map(Value::from)),
        timeouts: opt("timeouts"),
        filters,
        macros,
        cmd,
    })
}

fn emit(base: &str, models: &[(String, Block)], groups: &[(String, Value)]) -> String {
    let mut out = vec![
        base.trim_end_matches('\n').to_string(),
        String::new(),
        "models:".into(),
    ];
    for (name, b) in models {
        out.push(format!("  \"{}\":", name));
        if b.unlisted {
            out.push("    unlisted: true".into());
        }
        for (f, v) in [
            ("aliases", &b.aliases),
            ("checkEndpoint", &b.check_endpoint),
            ("useModelName", &b.use_model_name),
        ] {
            if let Some(v) = v {
                out.push(format!("    {}: {}", f, dumps(v)));
            }
        }
        if let Some(t) = &b.timeouts {
            out.push("    timeouts:".into());
            for (k, v) in t.as_object().into_iter().flatten() {
                out.push(format!("      {}: {}", k, show(v)));
            }
        }
        for (kind, params) in b
            .filters
            .as_ref()
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            out.extend(["    filters:".to_string(), format!("      {}:", kind)]);
            for (k, v) in params.as_object().into_iter().flatten() {
                out.push(format!("        {}: {}", k, dumps(v)));
            }
        }
        let macros: Vec<String> = b
            .macros
            .iter()
            .map(|(k, v)| format!("{}: {}", k, if v.is_string() { dumps(v) } else { show(v) }))
            .collect();
        out.push(format!("    macros: {{{}}}", macros.join(", ")));
        out.push("    metadata: *default_metadata".into());
        out.push("    cmd: |".into());
        out.extend(b.cmd.iter().map(|l| format!("      {}", l)));
        out.push(String::new());
    }
    out.push("groups:".into());
    for (gname, g) in groups {
        out.push(format!("  \"{}\":", gname));
        for k in ["persistent", "exclusive", "swap"] {
            if let Some(v) = g.get(k) {
                out.push(format!(
                    "    {}: {}",
                    k,
                    if truthy(v) { "true" } else { "false" }
                ));
            }
        }
        let members = list(get(g, "members"));
        if members.is_empty() {
            out.push("    members: []".into());
        } else {
            out.push("    members:".into());
            out.extend(members.iter().map(|m| format!("    - \"{}\"", show(m))));
        }
        out.push(String::new());
    }
    out.join("\n").trim_end_matches('\n').to_string() + "\n"
}

/// the whole llama-swap config for a host config.
pub fn generate(
    cfg: &Value,
    sel: &Selection,
    reg: &Registry,
    raw: &Registry,
    runtime: &Value,
) -> Result<String, String> {
    let macros = server_macros(cfg, sel)?;
    let models_dir = links::host_models_dir(cfg);
    let base_text = base_text(cfg, &macros, sel.serve_slots, &models_dir)?;
    let mut base = base_defaults(sel.serve_slots);
    if let Some(home) = get(get(cfg, "vars"), "home")
        .as_str()
        .filter(|h| !h.is_empty())
    {
        base.insert("home".into(), json!(home));
    }
    base.insert(links::MODELS_DIR_MACRO.into(), json!(models_dir));
    for (name, argv) in &macros {
        base.insert(
            name.clone(),
            json!(argv.iter().map(|a| format!("{}\n", a)).collect::<String>()),
        );
    }
    let ctx = Ctx {
        cfg,
        reg,
        raw,
        runtime,
        base,
        sel,
    };
    let membership = groups::derive(sel, reg, raw, runtime);
    let rooms = if sel.budget != 0.0 {
        cache_rooms(&ctx, &membership)
    } else {
        BTreeMap::new()
    };
    let models = sel
        .entries()
        .into_iter()
        .map(|(served, item)| {
            model_block(&ctx, &served, item, rooms.get(&served).copied()).map(|b| (served, b))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let groups: Vec<(String, Value)> = sel
        .groups
        .iter()
        .map(|(g, attrs)| {
            let mut o: Map<String, Value> = ["persistent", "exclusive", "swap"]
                .iter()
                .filter_map(|k| attrs.get(*k).map(|v| (k.to_string(), v.clone())))
                .collect();
            let mut members: Vec<String> = membership
                .iter()
                .find(|(n, _)| n == g)
                .map(|(_, m)| m.clone())
                .unwrap_or_default();
            members.sort();
            o.insert("members".into(), json!(members));
            (g.clone(), Value::Object(o))
        })
        .collect();
    Ok(emit(&base_text, &models, &groups))
}
