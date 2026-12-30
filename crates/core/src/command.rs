//! operate-tab command builder, shared between native and wasm32.
//!
//! mirrors the flag tables and rules of `swap.rs` so the dashboard and the host
//! generator speak the same argv for every engine.

use crate::engine::crispasr_fact;
use crate::hostmem::{
    DEFAULT_BW_EFF, DEFAULT_FLOPS_EFF, active_b_from_facts, optimal_draft_n_max, pick_bpw,
};
use crate::py::{NULL, get, list, num, truthy};
use crate::swap::IMAGE_FLAG;
use serde_json::{Value, json};

pub const SAMPLER_FLAG: [(&str, &str); 6] = [
    ("temp", "--temp"),
    ("top_p", "--top-p"),
    ("top_k", "--top-k"),
    ("min_p", "--min-p"),
    ("presence_penalty", "--presence-penalty"),
    ("repeat_penalty", "--repeat-penalty"),
];
const HEAD_SERVER_FLAGS: [&str; 2] = ["--embeddings", "--pooling none"];
const AUDIOCPP_TASKS: [&str; 13] = [
    "gen", "tts", "clon", "vc", "svc", "s2s", "asr", "align", "vad", "diar", "sep", "vdes", "midi",
];
const HF_CACHE: &str = "~/.cache/huggingface/hub";
const DECISION_PROFILE: &str = "decisions";

/// js-compatible stringification: `1.0` renders as `"1"`, matching template literals.
fn js_show(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else if let Some(f) = n.as_f64() {
                if f.is_finite() && f.fract() == 0.0 && f.abs() < (1i64 << 53) as f64 {
                    (f as i64).to_string()
                } else {
                    n.to_string()
                }
            } else {
                n.to_string()
            }
        }
        other => other.to_string(),
    }
}

fn hf_tag(q: &Value) -> String {
    let quant = get(q, "quant");
    if truthy(quant) {
        js_show(quant)
    } else {
        js_show(get(q, "file"))
    }
}

fn hf_ref(c: &Value) -> String {
    format!("hf://{}:{}", js_show(get(c, "repo")), hf_tag(c))
}

fn component_note(c: &Value) -> String {
    format!("# also needs ({}): {}", js_show(get(c, "role")), hf_ref(c))
}

fn with_notes(notes: &[String], argv: &[String]) -> String {
    let mut lines: Vec<String> = notes.to_vec();
    lines.push(argv.join(" \\\n  "));
    lines.join("\n")
}

fn readout_of<'a>(m: &'a Value, repo: &str) -> &'a Value {
    for r in list(get(m, "repos")) {
        if get(r, "repo").as_str() == Some(repo) {
            let ro = get(r, "readout");
            if truthy(ro) {
                return ro;
            }
        }
    }
    get(m, "readout")
}

fn server_label(read_kind: Option<&str>, profile: &str) -> String {
    match read_kind {
        Some("native") => "llama-server, answering /v1/systemone itself".into(),
        Some("chat" | "layout") => "llama-server, the backend verdict reads".into(),
        Some("head") => "llama-server, as the embedding endpoint verdict reads".into(),
        _ => format!(
            "llama-server, {} samplers",
            if profile.is_empty() { "no" } else { profile }
        ),
    }
}

fn partition(m: &Value, role_flags: &Value) -> (Vec<String>, Vec<String>) {
    let mut args = Vec::new();
    let mut notes = Vec::new();
    for c in list(get(m, "components")) {
        let role = get(c, "role").as_str().unwrap_or("");
        if let Some(flag) = role_flags.get(role).and_then(Value::as_str) {
            args.push(format!("{} {}", flag, hf_ref(c)));
        } else {
            notes.push(component_note(c));
        }
    }
    (args, notes)
}

fn pr_status_label(rt: &Value) -> String {
    let mut tags = Vec::new();
    if let Some(st) = rt.get("pr_state").and_then(Value::as_str) {
        let draft = rt.get("pr_draft").and_then(Value::as_bool) == Some(true);
        tags.push(if draft {
            format!("{} draft", st)
        } else {
            st.into()
        });
    }
    if let Some(a) = rt.get("pr_author").and_then(Value::as_str) {
        tags.push(a.into());
    }
    if rt.get("pr_maintainer").and_then(Value::as_bool) == Some(true) {
        tags.push("maintainer".into());
    }
    tags.join(", ")
}

fn runtime_requirement_note(m: &Value, pick: Option<&Value>, rt_k: &str) -> Option<String> {
    if let Some(ft) = pick
        .and_then(|q| q.get("forkType").or_else(|| q.get("fork_type")))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        return Some(format!(
            "# requires a llama.cpp fork supporting {} (not in mainline)",
            ft
        ));
    }
    let rt = crate::engine::runtime_info(m, pick)?;
    if rt.get("mainline").and_then(Value::as_bool) != Some(false) {
        return None;
    }
    let str_k = |k: &str| rt.get(k).and_then(Value::as_str).filter(|s| !s.is_empty());
    if str_k("fork").is_none()
        && str_k("patch").is_none()
        && str_k("pr_state") == Some("merged")
        && let Some(pr) = rt.get("pr").and_then(Value::as_u64)
    {
        let url = str_k("tracking").unwrap_or("");
        return Some(format!(
            "# requires llama.cpp master (PR #{} merged, awaiting release tag): {}",
            pr, url
        ));
    }
    let mut parts = Vec::new();
    if let Some(fork) = str_k("fork") {
        let branch = str_k("branch")
            .map(|b| format!(" (branch {})", b))
            .unwrap_or_default();
        parts.push(format!("fork {}{}", fork, branch));
    }
    if let Some(pin) = str_k("pin") {
        parts.push(format!("pin {}", pin));
    }
    if let Some(patch) = str_k("patch") {
        parts.push(format!("patch from https://huggingface.co/{}", patch));
    }
    if let Some(pr) = rt.get("pr").and_then(Value::as_u64) {
        let st = pr_status_label(&rt);
        let url = str_k("tracking").unwrap_or("");
        let meta = if st.is_empty() {
            String::new()
        } else {
            format!(" ({})", st)
        };
        parts.push(format!("PR #{}{}: {}", pr, meta, url));
    } else if let Some(url) = str_k("tracking") {
        parts.push(url.to_string());
    }
    if parts.is_empty() {
        return None;
    }
    let who = if rt_k == "unslothai/llama.cpp" {
        "unslothai/llama.cpp"
    } else {
        "non-mainline llama.cpp"
    };
    Some(format!("# requires {}: {}", who, parts.join(" | ")))
}

fn chat_template_of(m: &Value, pick: Option<&Value>) -> Option<String> {
    if let Some(t) = pick
        .and_then(|q| get(q, "chat_template").as_str())
        .filter(|s| !s.is_empty())
    {
        return Some(t.to_string());
    }
    let repo = pick.and_then(|q| get(q, "repo").as_str())?;
    for r in list(get(m, "repos")) {
        if get(r, "repo").as_str() == Some(repo)
            && let Some(t) = get(r, "chat_template").as_str().filter(|s| !s.is_empty())
        {
            return Some(t.to_string());
        }
    }
    None
}

struct LoraSpec {
    repo: String,
    file: String,
    scale: Option<f64>,
    mismatch: Option<String>,
}

impl LoraSpec {
    fn download_cmd(&self) -> String {
        format!("hf download {} {} --local-dir .", self.repo, self.file)
    }

    fn flag(&self) -> String {
        match self.scale {
            Some(s) => format!("--lora-scaled {}:{}", self.file, crate::py::g(s)),
            None => format!("--lora {}", self.file),
        }
    }
}

fn lora_flag_spec(m: &Value, role_flags: &Value) -> Option<LoraSpec> {
    let raw = match role_flags.get("lora") {
        Some(v) => v,
        None => get(m, "adapter"),
    };
    if !truthy(raw) {
        return None;
    }
    let repo = get(raw, "repo").as_str().filter(|s| !s.is_empty())?;
    let file = get(raw, "file").as_str().filter(|s| !s.is_empty())?;
    let scale = num(get(raw, "scale")).filter(|s| s.is_finite() && *s >= 0.0);
    let mismatch = get(raw, "mismatch")
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Some(LoraSpec {
        repo: repo.to_string(),
        file: file.to_string(),
        scale,
        mismatch,
    })
}

fn llama_command(
    m: &Value,
    pick: Option<&Value>,
    profile: &str,
    role_flags: &Value,
    rt_k: &str,
) -> Value {
    let p = get(get(m, "sampling"), profile);
    let mut cmd = vec!["llama-server".to_string()];
    if let Some(q) = pick {
        cmd.push(format!(
            "--hf-repo {}:{}",
            js_show(get(q, "repo")),
            js_show(get(q, "quant"))
        ));
    }
    let lazy_enabled = role_flags.get("lazy") != Some(&Value::Bool(false));
    let has_lazy_table = pick.is_some_and(|q| {
        q.get("lookupGib")
            .or_else(|| q.get("lookup_gib"))
            .and_then(Value::as_f64)
            .is_some_and(|g| g > 0.0)
    });
    if lazy_enabled && has_lazy_table {
        cmd.push(crate::hostmem::LAZY_ARG.to_string());
    }
    if role_flags.get("mmap") == Some(&Value::Bool(true)) {
        cmd.push("--load-mode mmap".into());
    }
    if role_flags.get("cpu_moe") == Some(&Value::Bool(true)) {
        cmd.push("--cpu-moe".into());
    } else if let Some(n) = role_flags.get("n_cpu_moe").and_then(Value::as_i64)
        && n > 0
    {
        cmd.push(format!("--n-cpu-moe {}", n));
    } else if let Some(ngl) = role_flags.get("ngl").and_then(Value::as_i64)
        && ngl >= 0
    {
        cmd.push(format!("-ngl {}", ngl));
    }
    let mut notes: Vec<String> = Vec::new();
    if let Some(lora) = lora_flag_spec(m, role_flags) {
        if let Some(ref mis) = lora.mismatch {
            notes.push(format!(
                "# warning: LoRA was built for {}; approximate on other quants",
                mis
            ));
        }
        notes.push(lora.download_cmd());
        cmd.push(lora.flag());
    }
    if let Some(req) = runtime_requirement_note(m, pick, rt_k) {
        notes.push(req);
    }
    let chat_tpl = chat_template_of(m, pick);
    if let Some(ref tpl) = chat_tpl {
        notes.push(format!(
            "# note: this gguf embeds a stripped chat template; pass llama.cpp's models/templates/{}",
            tpl
        ));
    }
    notes.extend(list(get(m, "components")).iter().map(component_note));
    let no_spec = pick.is_some_and(|q| get(q, "speculative") == &Value::Bool(false))
        || profile == DECISION_PROFILE;
    let spec = if no_spec {
        &NULL
    } else {
        get(m, "speculative")
    };
    let draft = pick
        .and_then(|q| q.get("draft"))
        .unwrap_or_else(|| get(spec, "draft"));
    if truthy(draft)
        && let Some(q) = pick
        && get(draft, "repo") != get(q, "repo")
    {
        cmd.push(format!(
            "--hf-repo-draft {}:{}",
            js_show(get(draft, "repo")),
            js_show(get(draft, "file"))
        ));
    }
    if truthy(get(spec, "type")) {
        let st = js_show(get(spec, "type"));
        cmd.push(format!("--spec-type {}", st));
        if let Some(n_cap) = num(get(spec, "n_max"))
            .filter(|n| *n > 0.0)
            .map(|n| n as usize)
        {
            let bw = num(get(role_flags, "bandwidth")).unwrap_or(0.0);
            let fl = num(get(role_flags, "flops")).unwrap_or(0.0);
            let bw_eff = num(get(role_flags, "bw_efficiency"))
                .filter(|v| *v > 0.0)
                .unwrap_or(DEFAULT_BW_EFF);
            let fl_eff = num(get(role_flags, "flops_efficiency"))
                .filter(|v| *v > 0.0)
                .unwrap_or(DEFAULT_FLOPS_EFF);
            let n = if bw > 0.0 && fl > 0.0 {
                let facts = get(m, "facts");
                let act = active_b_from_facts(facts).unwrap_or(0.0);
                let bpw = pick.and_then(|q| pick_bpw(q, facts)).unwrap_or(0.0);
                let dgib = num(get(draft, "gib")).unwrap_or(0.0);
                optimal_draft_n_max(&st, n_cap, act, bpw, dgib, bw, fl, bw_eff, fl_eff)
            } else {
                n_cap
            };
            cmd.push(format!("--spec-draft-n-max {}", n));
        }
    }
    let slots = role_flags
        .get("slots")
        .and_then(Value::as_i64)
        .filter(|s| *s > 1);
    let ctx_override = role_flags
        .get("ctx")
        .and_then(Value::as_i64)
        .filter(|c| *c > 0);
    let ctx_native = get(get(m, "facts"), "context_native");
    let ctx_per_slot = ctx_override.or_else(|| ctx_native.as_i64().filter(|c| *c > 0));
    let per_slot_str = ctx_per_slot
        .map(|c| c.to_string())
        .or_else(|| truthy(ctx_native).then(|| js_show(ctx_native)));
    let total_ctx_str = ctx_per_slot
        .map(|c| (c * slots.unwrap_or(1)).to_string())
        .or_else(|| per_slot_str.clone());
    if let Some(s) = slots {
        cmd.push(format!("--parallel {}", s));
    }
    if let Some(ref c) = total_ctx_str {
        cmd.push(format!("-c {}", c));
    }
    let pick_repo = pick.and_then(|q| get(q, "repo").as_str());
    let ro = pick_repo.map(|r| readout_of(m, r)).unwrap_or(&NULL);
    if get(ro, "kind") == "head" {
        cmd.extend(HEAD_SERVER_FLAGS.iter().map(|s| s.to_string()));
        if let Some(ref c) = per_slot_str {
            cmd.push(format!("-b {}", c));
            cmd.push(format!("-ub {}", c));
        }
    }
    for (field, flag) in SAMPLER_FLAG {
        if let Some(v) = p.get(field).filter(|v| !v.is_null()) {
            cmd.push(format!("{} {}", flag, js_show(v)));
        }
    }
    cmd.push("--jinja".into());
    if let Some(tpl) = chat_tpl {
        let path = if tpl.starts_with('/') || tpl.starts_with('~') {
            tpl
        } else {
            format!("models/templates/{}", tpl)
        };
        cmd.push(format!("--chat-template-file {}", path));
    }
    let active_kind = if profile == DECISION_PROFILE {
        Some("chat")
    } else if pick.is_some() {
        get(ro, "kind").as_str()
    } else {
        None
    };
    json!({
        "label": server_label(active_kind, profile),
        "text": with_notes(&notes, &cmd),
        "open": true,
    })
}

fn crispasr_command(m: &Value, pick: Option<&Value>, role_flags: &Value, ref_str: &str) -> Value {
    let backend = crispasr_fact(pick, m, "backend").map(js_show);
    let gate = crispasr_fact(pick, m, "accept_license").map(js_show);
    let speaks = list(get(get(m, "modalities"), "output"))
        .iter()
        .any(|o| o == "audio");
    let reads = list(get(get(m, "crispasr"), "repos"));
    let mine = pick.is_some_and(|q| reads.is_empty() || reads.contains(get(q, "repo")));
    let (args, notes) = partition(m, role_flags);
    let mut cmd = vec!["crispasr".to_string()];
    if let Some(b) = backend {
        cmd.push(format!("--backend {}", b));
    }
    cmd.push(format!("-m {}", if mine { ref_str } else { "auto" }));
    cmd.extend(args);
    if let Some(g) = gate {
        cmd.push(format!("--accept-license {}", g));
    }
    if speaks {
        cmd.extend([
            "--tts \"hello world\"".into(),
            "--tts-output out.wav".into(),
        ]);
    } else {
        cmd.push("-f audio.wav".into());
    }
    let label = format!(
        "crispasr, {}{}",
        if speaks { "synthesis" } else { "transcription" },
        if mine {
            ""
        } else {
            " -- it downloads its own conversion"
        }
    );
    json!({"label": label, "text": with_notes(&notes, &cmd)})
}

fn sd_command(m: &Value, profile: &str, role_flags: &Value, ref_str: &str) -> Value {
    let (args, notes) = partition(m, role_flags);
    let comps = list(get(m, "components"));
    let missing: Vec<String> = role_flags
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(role, _)| !comps.iter().any(|c| get(c, "role").as_str() == Some(role)))
        .map(|(role, flag)| format!("{} <{}>", js_show(flag), role))
        .collect();
    let p = get(get(m, "sampling"), profile);
    let img_args: Vec<String> = IMAGE_FLAG
        .iter()
        .filter_map(|(field, flag)| {
            let v = p.get(*field)?;
            let val = match v {
                Value::Array(a) => a.iter().map(js_show).collect::<Vec<_>>().join(","),
                other => js_show(other),
            };
            Some(format!("{} {}", flag, val))
        })
        .collect();
    let mut cmd = vec!["sd".into(), format!("--diffusion-model {}", ref_str)];
    if role_flags.get("offload_to_cpu") == Some(&Value::Bool(true)) {
        cmd.push("--offload-to-cpu".into());
    }
    cmd.extend(args);
    cmd.extend(missing);
    cmd.extend(img_args);
    cmd.push("-p \"a photograph of a cat\"".into());
    json!({"label": "stable-diffusion.cpp, three files", "text": with_notes(&notes, &cmd)})
}

fn audiocpp_command(m: &Value) -> Value {
    let ac = get(m, "audiocpp");
    let pk = get(ac, "package");
    let task = list(get(ac, "tasks"))
        .iter()
        .filter_map(Value::as_str)
        .find(|t| AUDIOCPP_TASKS.contains(t));
    let mut notes = Vec::new();
    if truthy(get(pk, "repo")) {
        notes.push(format!(
            "# {} is downloaded from {}",
            js_show(get(pk, "id")),
            js_show(get(pk, "repo"))
        ));
    } else {
        notes.push("# audio.cpp publishes no package of these weights".into());
    }
    if let Some(n) = num(get(ac, "packages")).filter(|n| *n > 1.0) {
        notes.push(format!(
            "# {} publishes {} package(s)",
            js_show(get(ac, "family")),
            n as i64
        ));
    }
    if truthy(get(pk, "dir")) {
        notes.push("# --model takes the snapshot directory, not one file".into());
    }
    let pk_id = if truthy(get(pk, "id")) {
        js_show(get(pk, "id"))
    } else {
        "<package>".into()
    };
    let mut lines = notes;
    lines.push(format!(
        "audiocpp_model_manager install {} --models-dir models",
        pk_id
    ));
    let mut cli = vec!["audiocpp_cli".to_string()];
    if let Some(t) = task {
        cli.push(format!("--task {}", t));
    }
    let fam = if truthy(get(ac, "family")) {
        js_show(get(ac, "family"))
    } else {
        "<family>".into()
    };
    cli.push(format!("--family {}", fam));
    let path = if truthy(get(pk, "path")) {
        js_show(get(pk, "path"))
    } else {
        "models/<package>".into()
    };
    cli.push(format!("--model {}", path));
    match task {
        Some("asr") => cli.push("--audio audio.wav".into()),
        Some(_) => cli.extend(["--text \"hello world\"".into(), "--out out.wav".into()]),
        None => {}
    }
    lines.push(cli.join(" \\\n  "));
    let label = format!(
        "audio.cpp, {}",
        get(ac, "family")
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or("family not in the catalog")
    );
    json!({"label": label, "text": lines.join("\n")})
}

fn gufo_cache_path(w: &Value) -> String {
    let repo = get(w, "repo").as_str().unwrap_or("").replace('/', "--");
    let rev = get(w, "revision")
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or("<revision>");
    let mut parts = vec![
        HF_CACHE.to_string(),
        format!("models--{}", repo),
        format!("snapshots/{}", rev),
    ];
    if let Some(f) = get(w, "file").as_str().filter(|s| !s.is_empty()) {
        parts.push(f.to_string());
    }
    parts.join("/")
}

fn gufo_command(m: &Value, pick: Option<&Value>, role_flags: &Value) -> Value {
    let g = get(m, "gufo");
    let rung = list(get(g, "rungs"))
        .iter()
        .find(|r| {
            pick.is_some_and(|q| {
                get(r, "repo") == get(q, "repo") && get(r, "quant") == get(q, "quant")
            })
        })
        .unwrap_or(&NULL);
    let weights = list(get(g, "weights"));
    let w = weights
        .iter()
        .find(|x| get(x, "repo") == get(rung, "repo") && get(x, "file") == get(rung, "file"))
        .or_else(|| weights.first())
        .unwrap_or(&NULL);
    let serve = get(g, "serve");
    let draft_flag = list(get(serve, "flags"))
        .iter()
        .filter_map(Value::as_str)
        .find(|f| *f != "model" && f.ends_with("-model"));
    let mode = get(serve, "speculative").as_str().filter(|s| !s.is_empty());
    let draft = match (mode, draft_flag) {
        (Some(mode), Some(df)) => {
            let part_want = df.trim_end_matches("-model");
            let want_id = get(w, "label")
                .as_str()
                .and_then(|s| s.split_whitespace().next());
            let matches_draft = |x: &&Value| {
                !std::ptr::eq(*x, w)
                    && if let Some(p) = get(x, "part").as_str().filter(|s| !s.is_empty()) {
                        p == part_want || p == mode
                    } else {
                        get(x, "label")
                            .as_str()
                            .unwrap_or("")
                            .to_ascii_lowercase()
                            .contains(&mode.to_ascii_lowercase())
                    }
            };
            want_id
                .and_then(|id| {
                    weights.iter().find(|x| {
                        matches_draft(x)
                            && get(x, "label")
                                .as_str()
                                .and_then(|s| s.split_whitespace().next())
                                == Some(id)
                    })
                })
                .or_else(|| weights.iter().find(matches_draft))
        }
        _ => None,
    };
    let mut notes: Vec<String> = if truthy(get(w, "repo")) {
        let mut dl = vec!["hf download".to_string(), js_show(get(w, "repo"))];
        if let Some(f) = get(w, "file").as_str().filter(|s| !s.is_empty()) {
            dl.push(f.to_string());
        }
        let rev = get(w, "revision")
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or("<revision>");
        dl.push(format!("--revision {}", rev));
        vec![
            "# gufo measured its figures on these bytes:".into(),
            dl.join(" "),
            "# --revision is the directory: skip it and this path is not there".into(),
            "# that is hf download's default cache; HF_HOME moves it".into(),
        ]
    } else {
        vec!["# gufo names no weights for this model".into()]
    };
    let kind = get(serve, "kind")
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or("<kind>");
    let mut cmd = vec![
        format!("gufo serve --port 8080 {}", kind),
        format!(
            "--model {}",
            if truthy(get(w, "repo")) {
                gufo_cache_path(w)
            } else {
                "<weights>".into()
            }
        ),
    ];
    if let Some(m_str) = mode {
        cmd.push(format!("--speculative {}", m_str));
    }
    if let (Some(df), Some(d)) = (draft_flag, draft) {
        cmd.push(format!("--{} {}", df, gufo_cache_path(d)));
    }
    if kind == "llm"
        && let Some(lora) = lora_flag_spec(m, role_flags)
    {
        if let Some(ref mis) = lora.mismatch {
            notes.push(format!(
                "# warning: LoRA was built for {}; approximate on other quants",
                mis
            ));
        }
        notes.push(lora.download_cmd());
        cmd.push(lora.flag());
    }
    let label = if truthy(serve) {
        format!("gufo serve {}, on its own guide", kind)
    } else {
        "gufo, on its own guide".into()
    };
    json!({"label": label, "text": with_notes(&notes, &cmd)})
}

/// build the operate-tab snippet `{label, text, open?}` for one runtime.
pub fn build(
    m: &Value,
    rt: &Value,
    pick: Option<&Value>,
    profile: &str,
    role_flags: &Value,
) -> Value {
    let rt_k = get(rt, "k").as_str().unwrap_or("");
    let like = get(rt, "like")
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or(rt_k);
    if like == "llama.cpp" {
        return llama_command(m, pick, profile, role_flags, rt_k);
    }
    let ref_str = match pick {
        Some(q) => {
            let f = get(q, "file");
            let tag = if truthy(f) {
                js_show(f)
            } else {
                js_show(get(q, "quant"))
            };
            format!("hf://{}:{}", js_show(get(q, "repo")), tag)
        }
        None => "<weights>".into(),
    };
    match rt_k {
        "crispasr" => crispasr_command(m, pick, role_flags, &ref_str),
        "whisper.cpp" => json!({
            "label": "whisper.cpp, the files this repo pins are its own",
            "text": format!("whisper-cli \\\n  -m {} \\\n  -f audio.wav", ref_str),
        }),
        "stable-diffusion.cpp" => sd_command(m, profile, role_flags, &ref_str),
        "TTS.cpp" => {
            let text = [
                "tts-cli".to_string(),
                format!("--model-path {}", ref_str),
                "--prompt \"hello world\"".into(),
                "--save-path out.wav".into(),
            ]
            .join(" \\\n  ");
            json!({"label": "TTS.cpp", "text": text})
        }
        "audio.cpp" => audiocpp_command(m),
        "gufo" => gufo_command(m, pick, role_flags),
        "vllm" => {
            let mut cmd = vec![format!("vllm serve {}", js_show(get(m, "repo")))];
            let ctx_override = role_flags
                .get("ctx")
                .and_then(Value::as_i64)
                .filter(|c| *c > 0);
            let ctx = get(get(m, "facts"), "context_native");
            if let Some(c) = ctx_override {
                cmd.push(format!("--max-model-len {}", c));
            } else if truthy(ctx) {
                cmd.push(format!("--max-model-len {}", js_show(ctx)));
            }
            if let Some(gb) = role_flags.get("cpu_offload_gb").and_then(Value::as_i64)
                && gb > 0
            {
                cmd.push(format!("--cpu-offload-gb {}", gb));
            }
            if let Some(s) = role_flags.get("slots").and_then(Value::as_i64)
                && s > 1
            {
                cmd.push(format!("--max-num-seqs {}", s));
            }
            json!({
                "label": "vllm serve, the base weights rather than a gguf",
                "text": cmd.join(" \\\n  "),
            })
        }
        _ => json!({
            "label": format!("{}, which this page cannot spell a command for", rt_k),
            "text": format!("# {}\n# needs {}; see the registry notes for where it lives", ref_str, rt_k),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn llama_command_omits_same_repo_draft_flag_and_emits_jinja() {
        let m = json!({
            "repo": "p/M",
            "repos": [],
            "facts": {"context_native": 131072},
            "sampling": {"tool-use": {"temp": 1.0, "top_p": 0.95}},
            "speculative": {"type": "draft-dspark", "n_max": 3,
                            "draft": {"repo": "u/M-GGUF", "file": "dspark.gguf"}},
        });
        let pick = json!({"repo": "u/M-GGUF", "quant": "Q8_0"});
        let out = build(
            &m,
            &json!({"k": "llama.cpp"}),
            Some(&pick),
            "tool-use",
            &json!({}),
        );
        let text = out["text"].as_str().unwrap();
        assert!(text.starts_with("llama-server "));
        assert!(!text.contains("--hf-repo-draft"));
        assert!(text.contains("--spec-type draft-dspark"));
        assert!(text.contains("--temp 1\n") || text.contains("--temp 1 "));
        assert!(text.ends_with("--jinja"));
    }

    #[test]
    fn runtime_commands_emit_grounded_offload_flags() {
        let m = json!({
            "repo": "p/M",
            "repos": [],
            "facts": {"context_native": 131072},
            "sampling": {"tool-use": {}},
        });
        let pick = json!({"repo": "u/M-GGUF", "quant": "Q4_K_M"});
        let moe = build(
            &m,
            &json!({"k": "llama.cpp"}),
            Some(&pick),
            "tool-use",
            &json!({"n_cpu_moe": 24, "ctx": 32768}),
        );
        assert!(moe["text"].as_str().unwrap().contains("--n-cpu-moe 24"));
        assert!(moe["text"].as_str().unwrap().contains("-c 32768"));
        let all_moe = build(
            &m,
            &json!({"k": "llama.cpp"}),
            Some(&pick),
            "tool-use",
            &json!({"cpu_moe": true}),
        );
        assert!(all_moe["text"].as_str().unwrap().contains("--cpu-moe"));
        let vllm = build(
            &m,
            &json!({"k": "vllm"}),
            None,
            "",
            &json!({"cpu_offload_gb": 32, "ctx": 32768}),
        );
        assert!(
            vllm["text"]
                .as_str()
                .unwrap()
                .contains("--cpu-offload-gb 32")
        );
        assert!(
            vllm["text"]
                .as_str()
                .unwrap()
                .contains("--max-model-len 32768")
        );
        let sd = build(
            &m,
            &json!({"k": "stable-diffusion.cpp"}),
            Some(&pick),
            "",
            &json!({"offload_to_cpu": true}),
        );
        assert!(sd["text"].as_str().unwrap().contains("--offload-to-cpu"));
        let par_llama = build(
            &m,
            &json!({"k": "llama.cpp"}),
            Some(&pick),
            "tool-use",
            &json!({"ctx": 32768, "slots": 4}),
        );
        assert!(par_llama["text"].as_str().unwrap().contains("--parallel 4"));
        assert!(par_llama["text"].as_str().unwrap().contains("-c 131072"));
        let par_vllm = build(
            &m,
            &json!({"k": "vllm"}),
            None,
            "",
            &json!({"ctx": 32768, "slots": 4}),
        );
        assert!(
            par_vllm["text"]
                .as_str()
                .unwrap()
                .contains("--max-num-seqs 4")
        );
        assert!(
            par_vllm["text"]
                .as_str()
                .unwrap()
                .contains("--max-model-len 32768")
        );
        // per-rung draft overrides model-level draft (built-in null suppresses --hf-repo-draft)
        let builtin_pick = json!({"repo": "unsloth/Model-GGUF", "quant": "Q8_0", "draft": null});
        let builtin_cmd = build(
            &m,
            &json!({"k": "llama.cpp"}),
            Some(&builtin_pick),
            "tool-use",
            &json!({}),
        );
        assert!(
            !builtin_cmd["text"]
                .as_str()
                .unwrap()
                .contains("--hf-repo-draft")
        );
        let xrepo_pick = json!({
            "repo": "other/Model-GGUF",
            "quant": "Q8_0",
            "draft": {"repo": "drafter/Model-GGUF", "file": "mtp:Q4_0", "gib": 1.5}
        });
        let xrepo_cmd = build(
            &m,
            &json!({"k": "llama.cpp"}),
            Some(&xrepo_pick),
            "tool-use",
            &json!({}),
        );
        assert!(
            xrepo_cmd["text"]
                .as_str()
                .unwrap()
                .contains("--hf-repo-draft drafter/Model-GGUF:mtp:Q4_0")
        );
    }

    #[test]
    fn llama_and_gufo_emit_lora_download_and_scaled_flag() {
        let m = json!({
            "repo": "Qwen/Qwen4-35B-A3B",
            "repos": [],
            "facts": {"context_native": 131072},
            "sampling": {"thinking": {"temp": 1.0}},
            "gufo": {
                "serve": {"kind": "llm", "flags": ["model"]},
                "rungs": [{"repo": "unsloth/Qwen4-35B-A3B-GGUF", "quant": "Q8_0", "file": "m-Q8_0.gguf"}],
                "weights": [{"repo": "unsloth/Qwen4-35B-A3B-GGUF", "file": "m-Q8_0.gguf", "revision": "abc123"}]
            }
        });
        let pick = json!({"repo": "unsloth/Qwen4-35B-A3B-GGUF", "quant": "Q8_0"});
        let lora = json!({
            "lora": {
                "repo": "khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF",
                "file": "Qwen4-35B-A3B-hierophant-Q8_0.gguf",
                "scale": 1.07
            }
        });
        let llama_out = build(
            &m,
            &json!({"k": "llama.cpp"}),
            Some(&pick),
            "thinking",
            &lora,
        );
        let ltxt = llama_out["text"].as_str().unwrap();
        assert!(ltxt.contains("hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-Q8_0.gguf --local-dir ."));
        assert!(ltxt.contains("--lora-scaled Qwen4-35B-A3B-hierophant-Q8_0.gguf:1.07"));
        assert!(!ltxt.contains("# warning: LoRA"));

        let gufo_out = build(&m, &json!({"k": "gufo"}), Some(&pick), "thinking", &lora);
        let gtxt = gufo_out["text"].as_str().unwrap();
        assert!(gtxt.contains("hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-Q8_0.gguf --local-dir ."));
        assert!(gtxt.contains("--lora-scaled Qwen4-35B-A3B-hierophant-Q8_0.gguf:1.07"));

        let vllm_out = build(&m, &json!({"k": "vllm"}), None, "", &lora);
        assert!(!vllm_out["text"].as_str().unwrap().contains("--lora"));

        let mis = json!({
            "lora": {
                "repo": "khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF",
                "file": "Qwen4-35B-A3B-hierophant-Q8_0.gguf",
                "scale": 1.07,
                "mismatch": "unsloth/Qwen4-35B-A3B-GGUF:Q8_0"
            }
        });
        let mis_out = build(
            &m,
            &json!({"k": "llama.cpp"}),
            Some(&pick),
            "thinking",
            &mis,
        );
        assert!(
            mis_out["text"]
                .as_str()
                .unwrap()
                .contains("# warning: LoRA was built for unsloth/Qwen4-35B-A3B-GGUF:Q8_0")
        );
    }
}
