//! client configuration updaters (`pi`, `opencode`, `goose`, `qwen`, `llm`)
//! driven from either a live `/v1/models` response or an offline swap config.

use crate::py::{get, show, truthy};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

const PI_THINK_LEVELS: [&str; 7] = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];
const EFFORT_LEVELS: [&str; 3] = ["low", "medium", "high"];
const DEFAULT_TUNED: [&str; 3] = ["instruct", "reason", "code"];

/// strip `//` and `/* ... */` comments outside json strings.
pub fn strip_jsonc(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut in_str = false;
    while i < bytes.len() {
        if in_str {
            let ch = input[i..].chars().next().unwrap();
            out.push(ch);
            if ch == '\\' && i + 1 < bytes.len() {
                i += 1;
                let esc = input[i..].chars().next().unwrap();
                out.push(esc);
                i += esc.len_utf8();
                continue;
            }
            if ch == '"' {
                in_str = false;
            }
            i += ch.len_utf8();
            continue;
        }
        if bytes[i] == b'"' {
            in_str = true;
            out.push('"');
            i += 1;
        } else if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
        } else {
            let ch = input[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

pub fn ensure_v1_url(url: &str) -> String {
    let trimmed = url.trim_end_matches('/');
    if trimmed.ends_with("/v1") {
        trimmed.to_string()
    } else {
        format!("{}/v1", trimmed)
    }
}

fn urls_match(a: &str, b: &str) -> bool {
    fn norm(s: &str) -> &str {
        let t = s.trim_end_matches('/');
        t.strip_suffix("/v1").unwrap_or(t).trim_end_matches('/')
    }
    norm(a) == norm(b)
}

pub fn host_from_url(url: &str) -> Option<&str> {
    let after = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let host_port = after.split('/').next()?;
    let host = host_port.split(':').next()?;
    (!host.is_empty()).then_some(host)
}

fn provider_name_from_url(url: &str) -> String {
    match host_from_url(url) {
        Some(h) if h != "localhost" && h != "127.0.0.1" => h.to_ascii_uppercase(),
        _ => "openai-compatible".into(),
    }
}

fn unique_name(existing: &Map<String, Value>, base: &str) -> String {
    if !existing.contains_key(base) {
        return base.to_string();
    }
    let mut i = 1;
    while existing.contains_key(&format!("{}-{}", base, i)) {
        i += 1;
    }
    format!("{}-{}", base, i)
}

fn split_set(s: &str) -> BTreeSet<String> {
    s.split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

fn llamaswap_meta(m: &Value) -> &Value {
    get(get(m, "meta"), "llamaswap")
}

fn max_tokens(m: &Value) -> Option<i64> {
    let v = get(llamaswap_meta(m), "max_tokens");
    v.as_i64()
        .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
}

fn is_text_model(m: &Value) -> bool {
    let meta = llamaswap_meta(m);
    let modsi = split_set(get(meta, "modsi").as_str().unwrap_or(""));
    let modso = split_set(get(meta, "modso").as_str().unwrap_or(""));
    let tuned = split_set(get(meta, "tuned").as_str().unwrap_or(""));
    modsi.contains("text")
        && modso.contains("text")
        && DEFAULT_TUNED.iter().any(|t| tuned.contains(*t))
}

fn think_map(m: &Value) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for entry in split_set(get(llamaswap_meta(m), "think").as_str().unwrap_or("")) {
        let (lv, val) = match entry.split_once('=') {
            Some((l, v)) => (l, v),
            None => (entry.as_str(), entry.as_str()),
        };
        if PI_THINK_LEVELS.contains(&lv) {
            out.insert(lv.to_string(), val.to_string());
        }
    }
    out
}

fn think_levels(m: &Value) -> Vec<&'static str> {
    let declared = think_map(m);
    PI_THINK_LEVELS
        .iter()
        .copied()
        .filter(|lv| declared.contains_key(*lv))
        .collect()
}

fn reasoning_format(m: &Value) -> &'static str {
    let knob = get(llamaswap_meta(m), "knob").as_str().unwrap_or("");
    if !knob.is_empty() {
        return if knob == "enable_thinking" {
            "qwen-chat-template"
        } else {
            "reasoning-effort"
        };
    }
    let id = get(m, "id").as_str().unwrap_or("");
    if id.starts_with("qwen") {
        "qwen-chat-template"
    } else {
        "reasoning-effort"
    }
}

fn think_kwargs(level: &str, knob: &str, val: &str) -> Value {
    let val = if val.is_empty() { level } else { val };
    if level == "off" && val == "off" {
        return json!({"enable_thinking": false});
    }
    if knob == "enable_thinking" {
        return json!({"enable_thinking": level != "off"});
    }
    let mut obj = Map::new();
    obj.insert("enable_thinking".into(), json!(level != "off"));
    obj.insert(
        if knob.is_empty() {
            "reasoning_effort"
        } else {
            knob
        }
        .into(),
        json!(val),
    );
    Value::Object(obj)
}

fn build_opencode_variants(m: &Value) -> Option<Value> {
    let meta = llamaswap_meta(m);
    if !split_set(get(meta, "tuned").as_str().unwrap_or("")).contains("reason") {
        return None;
    }
    let levels = think_levels(m);
    let values = think_map(m);
    let knob = get(meta, "knob").as_str().unwrap_or("");
    let mut out = Map::new();
    if !levels.is_empty() {
        for lv in levels {
            let val = values.get(lv).map(String::as_str).unwrap_or(lv);
            out.insert(
                lv.into(),
                json!({"chat_template_kwargs": think_kwargs(lv, knob, val)}),
            );
        }
    } else if reasoning_format(m) == "qwen-chat-template" {
        out.insert(
            "off".into(),
            json!({"chat_template_kwargs": {"enable_thinking": false}}),
        );
        out.insert(
            "high".into(),
            json!({"chat_template_kwargs": {"enable_thinking": true}}),
        );
    } else {
        for lv in EFFORT_LEVELS {
            out.insert(
                lv.into(),
                json!({"chat_template_kwargs": {"reasoning_effort": lv}}),
            );
        }
    }
    Some(Value::Object(out))
}

fn build_pi_entry(m: &Value) -> Option<Value> {
    if !is_text_model(m) {
        return None;
    }
    let mid = get(m, "id").as_str()?;
    let meta = llamaswap_meta(m);
    let ctx = max_tokens(m).unwrap_or(0);
    let tuned = split_set(get(meta, "tuned").as_str().unwrap_or(""));
    let modsi = split_set(get(meta, "modsi").as_str().unwrap_or(""));
    let mut inputs = vec!["text".to_string()];
    if modsi.contains("image") {
        inputs.push("image".to_string());
    }
    inputs.sort();
    let reasoning = tuned.contains("reason");
    let levels = think_levels(m);
    let values = think_map(m);
    let knob = get(meta, "knob").as_str().unwrap_or("");
    let mut compat = Map::new();
    compat.insert("maxTokensField".into(), json!("max_completion_tokens"));
    if reasoning && !levels.is_empty() && knob != "enable_thinking" {
        let off_val = values.get("off").map(String::as_str);
        let mut effort = Map::new();
        effort.insert("$var".into(), json!("thinking.effort"));
        if matches!(off_val, None | Some("off")) {
            effort.insert("omitWhenOff".into(), json!(true));
        }
        let mut kwargs = Map::new();
        kwargs.insert(
            "enable_thinking".into(),
            json!({"$var": "thinking.enabled"}),
        );
        kwargs.insert(
            if knob.is_empty() {
                "reasoning_effort"
            } else {
                knob
            }
            .into(),
            Value::Object(effort),
        );
        compat.insert("thinkingFormat".into(), json!("chat-template"));
        compat.insert("chatTemplateKwargs".into(), Value::Object(kwargs));
    } else if reasoning && reasoning_format(m) == "qwen-chat-template" {
        compat.insert("thinkingFormat".into(), json!("qwen-chat-template"));
    }
    let mut entry = Map::new();
    entry.insert("id".into(), json!(mid));
    entry.insert("name".into(), json!(mid));
    entry.insert("reasoning".into(), json!(reasoning));
    entry.insert("input".into(), json!(inputs));
    entry.insert(
        "cost".into(),
        json!({"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0}),
    );
    entry.insert("compat".into(), Value::Object(compat));
    if reasoning && !levels.is_empty() {
        let mut lmap = Map::new();
        for lv in PI_THINK_LEVELS {
            lmap.insert(
                lv.into(),
                values.get(lv).map(|v| json!(v)).unwrap_or(Value::Null),
            );
        }
        entry.insert("thinkingLevelMap".into(), Value::Object(lmap));
    }
    if ctx > 0 {
        entry.insert("contextWindow".into(), json!(ctx));
        entry.insert("maxTokens".into(), json!(ctx));
    }
    Some(Value::Object(entry))
}

/// derive `/v1/models`-shaped entries directly from a llama-swap yaml document.
pub fn models_from_swap(doc: &Value) -> Vec<Value> {
    let defaults = get(doc, "macros").as_object();
    let mut out = Vec::new();
    for (name, block) in get(doc, "models").as_object().into_iter().flatten() {
        if truthy(get(block, "unlisted")) {
            continue;
        }
        let own = get(block, "macros").as_object();
        let val = |k: &str| {
            own.and_then(|o| o.get(k))
                .or_else(|| defaults.and_then(|d| d.get(k)))
        };
        let mut meta = Map::new();
        if let Some(v) = val("ctx") {
            meta.insert("max_tokens".into(), json!(show(v)));
        }
        for k in [
            "modsi", "modso", "tuned", "think", "knob", "voices", "diarizes", "registry",
        ] {
            if let Some(v) = val(k) {
                meta.insert(k.into(), json!(show(v)));
            }
        }
        out.push(json!({"id": name, "meta": {"llamaswap": Value::Object(meta)}}));
    }
    out
}

pub fn detect_format(path: &str, config: &Value) -> Option<&'static str> {
    let base = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    if base.ends_with(".yaml") || base.ends_with(".yml") {
        return Some("llm");
    }
    if base.contains("opencode") {
        return Some("opencode");
    }
    if base == "models.json" && config.get("providers").is_some() {
        return Some("pi");
    }
    if config.is_array() {
        return Some("llm");
    }
    if let Some(obj) = config.as_object() {
        if obj.contains_key("security") && obj.contains_key("$version") {
            return Some("qwen");
        }
        if obj.get("providers").is_some_and(Value::is_object) {
            return Some("pi");
        }
        if obj.contains_key("provider") {
            return Some("opencode");
        }
        if obj.contains_key("models")
            || obj.contains_key("base_url")
            || obj.contains_key("host")
            || obj.contains_key("apiKey")
        {
            return Some("goose");
        }
    }
    None
}

pub fn process_pi(config: &mut Value, models: &[Value], api_base: &str) -> bool {
    process_pi_named(config, models, api_base, None)
}

pub fn process_pi_named(
    config: &mut Value,
    models: &[Value],
    api_base: &str,
    provider_name: Option<&str>,
) -> bool {
    let base_url = ensure_v1_url(api_base);
    let Some(root) = config.as_object_mut() else {
        return false;
    };
    let providers = root
        .entry("providers")
        .or_insert_with(|| Value::Object(Map::new()));
    let Some(pmap) = providers.as_object_mut() else {
        return false;
    };
    let exists = pmap.values().any(|c| {
        c.get("baseUrl")
            .and_then(Value::as_str)
            .is_some_and(|u| urls_match(u, api_base))
    });
    if !exists {
        let base_name = provider_name
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| provider_name_from_url(api_base));
        let name = unique_name(pmap, &base_name);
        pmap.insert(
            name,
            json!({"baseUrl": base_url, "api": "openai-completions", "apiKey": "fake", "models": []}),
        );
    }
    let new_models: Vec<Value> = models.iter().filter_map(build_pi_entry).collect();
    let mut updated = false;
    for cfg in pmap.values_mut() {
        let Some(cobj) = cfg.as_object_mut() else {
            continue;
        };
        if let Some(bu) = cobj.get("baseUrl").and_then(Value::as_str)
            && !urls_match(bu, api_base)
        {
            continue;
        }
        if cobj.remove("compat").is_some() {
            updated = true;
        }
        let next = Value::Array(new_models.clone());
        if cobj.get("models") != Some(&next) {
            cobj.insert("models".into(), next);
            updated = true;
        }
    }
    updated
}

pub fn process_opencode(config: &mut Value, models: &[Value], api_base: &str) -> bool {
    process_opencode_named(config, models, api_base, None)
}

pub fn process_opencode_named(
    config: &mut Value,
    models: &[Value],
    api_base: &str,
    provider_name: Option<&str>,
) -> bool {
    let base_url = ensure_v1_url(api_base);
    let Some(root) = config.as_object_mut() else {
        return false;
    };
    let providers = root
        .entry("provider")
        .or_insert_with(|| Value::Object(Map::new()));
    let Some(pmap) = providers.as_object_mut() else {
        return false;
    };
    let exists = pmap.values().any(|c| {
        get(get(c, "options"), "baseURL")
            .as_str()
            .is_some_and(|u| urls_match(u, api_base))
    });
    if !exists {
        let base_name = provider_name
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| provider_name_from_url(api_base));
        let name = unique_name(pmap, &base_name);
        pmap.insert(
            name.clone(),
            json!({
                "npm": "@ai-sdk/openai-compatible",
                "name": name,
                "options": {"baseURL": base_url, "timeout": 14400000},
                "models": {}
            }),
        );
    }
    let mut new_models = Map::new();
    for m in models {
        if !is_text_model(m) {
            continue;
        }
        let Some(ctx) = max_tokens(m) else { continue };
        let Some(mid) = get(m, "id").as_str() else {
            continue;
        };
        let mut entry = Map::new();
        entry.insert("limit".into(), json!({"context": ctx, "output": 0}));
        if let Some(variants) = build_opencode_variants(m) {
            entry.insert("variants".into(), variants);
        }
        new_models.insert(mid.to_string(), Value::Object(entry));
    }
    let next = Value::Object(new_models);
    let mut updated = false;
    for cfg in pmap.values_mut() {
        if get(cfg, "npm") != "@ai-sdk/openai-compatible" {
            continue;
        }
        let bu = get(get(cfg, "options"), "baseURL")
            .as_str()
            .unwrap_or("http://localhost:7860/v1");
        if !urls_match(bu, api_base) {
            continue;
        }
        if cfg.get("models") != Some(&next)
            && let Some(cobj) = cfg.as_object_mut()
        {
            cobj.insert("models".into(), next.clone());
            updated = true;
        }
    }
    updated
}

pub fn process_goose(config: &mut Value, models: &[Value]) -> bool {
    let mut new_models = Vec::new();
    for m in models {
        if !is_text_model(m) {
            continue;
        }
        if let (Some(mid), Some(ctx)) = (get(m, "id").as_str(), max_tokens(m)) {
            new_models.push(json!({"name": mid, "context_limit": ctx}));
        }
    }
    let next = Value::Array(new_models);
    if config.get("models") != Some(&next)
        && let Some(obj) = config.as_object_mut()
    {
        obj.insert("models".into(), next);
        return true;
    }
    false
}

pub fn process_qwen(config: &mut Value, models: &[Value], api_base: &str) -> bool {
    let base_url = ensure_v1_url(api_base);
    let mut new_models = Vec::new();
    for m in models {
        if !is_text_model(m) {
            continue;
        }
        let Some(mid) = get(m, "id").as_str() else {
            continue;
        };
        let mut entry = Map::new();
        entry.insert("id".into(), json!(mid));
        entry.insert("name".into(), json!(mid));
        entry.insert("baseUrl".into(), json!(base_url));
        entry.insert("envKey".into(), json!("TERM"));
        if let Some(ctx) = max_tokens(m) {
            entry.insert(
                "generationConfig".into(),
                json!({"contextWindowSize": ctx, "timeout": 14400000}),
            );
        }
        new_models.push(Value::Object(entry));
    }
    let Some(root) = config.as_object_mut() else {
        return false;
    };
    let mp = root
        .entry("modelProviders")
        .or_insert_with(|| Value::Object(Map::new()));
    let mut merged = Vec::new();
    let mut inserted = false;
    if let Some(existing) = mp.get("openai").and_then(Value::as_array) {
        for item in existing {
            let matches = item
                .get("baseUrl")
                .and_then(Value::as_str)
                .is_some_and(|bu| urls_match(bu, api_base));
            if matches {
                if !inserted {
                    merged.extend(new_models.iter().cloned());
                    inserted = true;
                }
            } else {
                merged.push(item.clone());
            }
        }
    }
    if !inserted {
        merged.extend(new_models);
    }
    let next = Value::Array(merged);
    if mp.get("openai") != Some(&next)
        && let Some(mp_obj) = mp.as_object_mut()
    {
        mp_obj.insert("openai".into(), next);
        return true;
    }
    false
}

fn split_llm_blocks(raw: &str) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut cur = String::new();
    for line in raw.lines() {
        if line.starts_with("- ") {
            if !cur.trim().is_empty() {
                blocks.push(cur.trim_end().to_string());
            }
            cur = line.to_string();
        } else if !cur.is_empty() {
            cur.push('\n');
            cur.push_str(line);
        }
    }
    if !cur.trim().is_empty() {
        blocks.push(cur.trim_end().to_string());
    }
    blocks
}

fn llm_block_api_base(block: &str) -> Option<&str> {
    block.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("api_base:")?.trim();
        Some(rest.trim_matches(|c| c == '"' || c == '\''))
    })
}

/// merge rendered blocks for one `api_base` into an existing `extra-openai-models.yaml`,
/// preserving blocks from other endpoints in place.
pub fn merge_llm_yaml(
    existing: &str,
    models: &[Value],
    api_base: &str,
    prefix: Option<&str>,
) -> String {
    let fresh = render_llm_yaml(models, api_base, prefix);
    let fresh_blocks = split_llm_blocks(&fresh);
    let mut out = Vec::new();
    let mut inserted = false;
    for block in split_llm_blocks(existing) {
        if llm_block_api_base(&block).is_some_and(|bu| urls_match(bu, api_base)) {
            if !inserted {
                out.extend(fresh_blocks.iter().cloned());
                inserted = true;
            }
        } else {
            out.push(block);
        }
    }
    if !inserted {
        out.extend(fresh_blocks);
    }
    if out.is_empty() {
        String::new()
    } else {
        out.join("\n") + "\n"
    }
}

pub fn render_llm_yaml(models: &[Value], api_base: &str, prefix: Option<&str>) -> String {
    let base_url = ensure_v1_url(api_base);
    let mut pfx = match prefix {
        Some(p) => p.to_string(),
        None => match host_from_url(&base_url) {
            Some(h) if h != "localhost" && h != "127.0.0.1" => h.to_string(),
            _ => "localhost".into(),
        },
    };
    if !pfx.is_empty() && !pfx.ends_with('/') {
        pfx.push('/');
    }
    let mut blocks = Vec::new();
    for m in models {
        if !is_text_model(m) || max_tokens(m).is_none() {
            continue;
        }
        let Some(mid) = get(m, "id").as_str() else {
            continue;
        };
        let meta = llamaswap_meta(m);
        let modsi = split_set(get(meta, "modsi").as_str().unwrap_or(""));
        let modso = split_set(get(meta, "modso").as_str().unwrap_or(""));
        let tuned = split_set(get(meta, "tuned").as_str().unwrap_or(""));
        let audio = modsi.contains("audio") || modso.contains("audio");
        let vision = modsi.contains("image");
        let tools = tuned.contains("tools");
        blocks.push(format!(
            "- model_id: {}{}\n  model_name: {}\n  api_base: \"{}\"\n  audio: {}\n  vision: {}\n  supports_schema: true\n  supports_tools: {}\n  can_stream: true",
            pfx, mid, mid, base_url, audio, vision, tools
        ));
    }
    if blocks.is_empty() {
        String::new()
    } else {
        blocks.join("\n") + "\n"
    }
}
