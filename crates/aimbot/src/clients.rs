//! `aimbot clients`: sync client configs (`pi`, `opencode`, `goose`, `qwen`,
//! `llm`) from live `/v1/models` endpoints, offline host configs, or a
//! declarative `~/.config/aimbot/clients.yaml`.

use crate::{load_swap_doc, write_atomic};
use aimbot_core::clients;
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const DEFAULT_API_BASE: &str = "http://localhost:7860/v1";
const CLIENTS_CONFIG_NAME: &str = "clients.yaml";
const HTTP_CONNECT_TIMEOUT_SECS: u64 = 3;
const HTTP_IO_TIMEOUT_SECS: u64 = 10;

struct FileTarget {
    path: String,
    source: Option<String>,
}

struct SourceSpec {
    name: Option<String>,
    api_base: String,
    prefix: Option<String>,
    local: bool,
    config: Option<PathBuf>,
    swap: Option<PathBuf>,
    optional: bool,
}

struct ResolvedSource {
    name: Option<String>,
    api_base: String,
    prefix: Option<String>,
    models: Vec<Value>,
}

struct ClientsArgs {
    clients_config: Option<PathBuf>,
    api_base: Option<String>,
    config: Option<PathBuf>,
    swap: Option<PathBuf>,
    data: Option<PathBuf>,
    prefix: Option<String>,
    dry_run: bool,
    paths: Vec<String>,
    help: bool,
}

fn expand_tilde(raw: &str) -> String {
    if raw == "~" {
        return std::env::var("HOME").unwrap_or_else(|_| raw.to_string());
    }
    if let Some(rest) = raw.strip_prefix("~/")
        && let Ok(home) = std::env::var("HOME")
    {
        return format!("{}/{}", home.trim_end_matches('/'), rest);
    }
    raw.to_string()
}

fn default_clients_config() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("aimbot").join(CLIENTS_CONFIG_NAME));
    }
    std::env::var_os("HOME").map(|h| {
        PathBuf::from(h)
            .join(".config/aimbot")
            .join(CLIENTS_CONFIG_NAME)
    })
}

fn decode_chunked(body: &str) -> String {
    let mut out = String::new();
    let mut rest = body;
    while let Some((size_line, after)) = rest.split_once("\r\n") {
        let hex = size_line.split(';').next().unwrap_or("").trim();
        let Ok(len) = usize::from_str_radix(hex, 16) else {
            break;
        };
        if len == 0 || len > after.len() {
            break;
        }
        out.push_str(&after[..len]);
        rest = after[len..].strip_prefix("\r\n").unwrap_or(&after[len..]);
    }
    out
}

fn connect_with_timeout(addr: &str, url: &str) -> Result<TcpStream, String> {
    let addrs: Vec<_> = addr
        .to_socket_addrs()
        .map_err(|e| format!("{}: {}", url, e))?
        .collect();
    let timeout = Duration::from_secs(HTTP_CONNECT_TIMEOUT_SECS);
    let mut last_err = None;
    for sock in addrs {
        match TcpStream::connect_timeout(&sock, timeout) {
            Ok(stream) => {
                let io_timeout = Some(Duration::from_secs(HTTP_IO_TIMEOUT_SECS));
                let _ = stream.set_read_timeout(io_timeout);
                let _ = stream.set_write_timeout(io_timeout);
                return Ok(stream);
            }
            Err(e) => last_err = Some(e),
        }
    }
    Err(format!(
        "{}: {}",
        url,
        last_err
            .map(|e| e.to_string())
            .unwrap_or_else(|| "no resolved addresses".into())
    ))
}

/// zero-dependency HTTP/1.1 GET for `http://`, with `curl` fallback for `https://`.
fn http_get(url: &str) -> Result<String, String> {
    if url.starts_with("https://") {
        let connect = HTTP_CONNECT_TIMEOUT_SECS.to_string();
        let max_time = HTTP_IO_TIMEOUT_SECS.to_string();
        let out = Command::new("curl")
            .args([
                "-fsSL",
                "--connect-timeout",
                &connect,
                "--max-time",
                &max_time,
                url,
            ])
            .output()
            .map_err(|e| format!("curl {}: {}", url, e))?;
        if !out.status.success() {
            return Err(format!(
                "GET {}: {}",
                url,
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let after = url
        .strip_prefix("http://")
        .ok_or_else(|| format!("unsupported url scheme: {}", url))?;
    let (host_port, path) = match after.split_once('/') {
        Some((hp, p)) => (hp, format!("/{}", p)),
        None => (after, "/".to_string()),
    };
    let addr = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{}:80", host_port)
    };
    let mut stream = connect_with_timeout(&addr, url)?;
    let req = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nAccept: application/json\r\n\r\n",
        path, host_port
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("{}: {}", url, e))?;
    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .map_err(|e| format!("{}: {}", url, e))?;
    let raw = String::from_utf8_lossy(&buf);
    let (head, body) = raw
        .split_once("\r\n\r\n")
        .ok_or_else(|| format!("{}: malformed http response", url))?;
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("0");
    if status != "200" {
        return Err(format!("{}: http status {}", url, status));
    }
    let chunked = head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked");
    Ok(if chunked {
        decode_chunked(body)
    } else {
        body.to_string()
    })
}

fn fetch_models(api_base: &str) -> Result<Vec<Value>, String> {
    let url = format!("{}/models", api_base.trim_end_matches('/'));
    let body = http_get(&url)?;
    let parsed: Value =
        serde_json::from_str(&body).map_err(|e| format!("{}: invalid json: {}", url, e))?;
    Ok(parsed
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

fn parse_args(argv: &[String]) -> Result<ClientsArgs, String> {
    let mut args = ClientsArgs {
        clients_config: None,
        api_base: None,
        config: None,
        swap: None,
        data: None,
        prefix: None,
        dry_run: false,
        paths: Vec::new(),
        help: false,
    };
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--clients-config" => {
                args.clients_config = Some(PathBuf::from(
                    it.next().ok_or("--clients-config takes a value")?,
                ))
            }
            "--api-base" => {
                args.api_base = Some(it.next().ok_or("--api-base takes a value")?.to_string())
            }
            "--config" => {
                args.config = Some(PathBuf::from(it.next().ok_or("--config takes a value")?))
            }
            "--swap" => args.swap = Some(PathBuf::from(it.next().ok_or("--swap takes a value")?)),
            "--data" => args.data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "--prefix" => {
                args.prefix = Some(it.next().ok_or("--prefix takes a value")?.to_string())
            }
            "--dry-run" => args.dry_run = true,
            "-h" | "--help" => args.help = true,
            other if other.starts_with('-') => return Err(format!("unknown argument {}", other)),
            val => args.paths.push(expand_tilde(val)),
        }
    }
    Ok(args)
}

fn parse_file_entry(item: &Value, origin: &str) -> Result<FileTarget, String> {
    if let Some(s) = item.as_str() {
        return Ok(FileTarget {
            path: expand_tilde(s),
            source: None,
        });
    }
    let Some(obj) = item.as_object() else {
        return Err(format!("{}: files entry must be a path or mapping", origin));
    };
    let path = obj
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{}: files entry missing 'path'", origin))?;
    let source = obj
        .get("source")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    Ok(FileTarget {
        path: expand_tilde(path),
        source,
    })
}

fn parse_source_entry(
    item: &Value,
    origin: &str,
    extra_files: &mut Vec<FileTarget>,
) -> Result<SourceSpec, String> {
    let Some(obj) = item.as_object() else {
        return Err(format!("{}: sources entry must be a mapping", origin));
    };
    let name = obj
        .get("name")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let local = obj.get("local").and_then(Value::as_bool).unwrap_or(false);
    let config = obj
        .get("config")
        .and_then(Value::as_str)
        .map(|s| PathBuf::from(expand_tilde(s)));
    let swap = obj
        .get("swap")
        .and_then(Value::as_str)
        .map(|s| PathBuf::from(expand_tilde(s)));
    let api_base = match obj.get("api_base").and_then(Value::as_str) {
        Some(u) => u.to_string(),
        None if local || config.is_some() || swap.is_some() => DEFAULT_API_BASE.to_string(),
        None => {
            return Err(format!(
                "{}: source '{}' needs api_base, local: true, config, or swap",
                origin,
                name.as_deref().unwrap_or("<unnamed>")
            ));
        }
    };
    let prefix = obj
        .get("prefix")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let optional = obj.get("optional").and_then(Value::as_bool).unwrap_or(true);
    if let Some(files) = obj.get("files").and_then(Value::as_array) {
        for f in files {
            let mut target = parse_file_entry(f, origin)?;
            if target.source.is_none() {
                target.source = name.clone();
            }
            extra_files.push(target);
        }
    }
    Ok(SourceSpec {
        name,
        api_base,
        prefix,
        local,
        config,
        swap,
        optional,
    })
}

fn load_clients_config(path: &Path) -> Result<(Vec<FileTarget>, Vec<SourceSpec>), String> {
    let origin = path.display().to_string();
    let raw = fs::read_to_string(path).map_err(|e| format!("{}: {}", origin, e))?;
    let doc: Value = serde_yaml::from_str(&raw).map_err(|e| format!("{}: {}", origin, e))?;
    let mut files = Vec::new();
    if let Some(arr) = doc.get("files").and_then(Value::as_array) {
        for item in arr {
            files.push(parse_file_entry(item, &origin)?);
        }
    }
    let mut sources = Vec::new();
    if let Some(arr) = doc.get("sources").and_then(Value::as_array) {
        for item in arr {
            sources.push(parse_source_entry(item, &origin, &mut files)?);
        }
    }
    if sources.is_empty() {
        sources.push(SourceSpec {
            name: Some("local".into()),
            api_base: DEFAULT_API_BASE.to_string(),
            prefix: None,
            local: true,
            config: None,
            swap: None,
            optional: false,
        });
    }
    let known: HashSet<&str> = sources.iter().filter_map(|s| s.name.as_deref()).collect();
    for f in &files {
        if let Some(ref sname) = f.source
            && !known.contains(sname.as_str())
        {
            return Err(format!(
                "{}: file '{}' references unknown source '{}'",
                origin, f.path, sname
            ));
        }
    }
    Ok((files, sources))
}

fn resolve_source(
    spec: &SourceSpec,
    data: Option<&Path>,
) -> Result<Option<ResolvedSource>, String> {
    let label = spec.name.as_deref().unwrap_or(&spec.api_base);
    let models = if spec.local {
        match fetch_models(&spec.api_base) {
            Ok(m) => m,
            Err(live_err) => match load_swap_doc(spec.config.clone(), spec.swap.clone(), data) {
                Ok(doc) => {
                    eprintln!(
                        "note: source {}: live {} unreachable ({}); using offline host config",
                        label, spec.api_base, live_err
                    );
                    clients::models_from_swap(&doc)
                }
                Err(off_err) => {
                    let msg = format!(
                        "source {}: live {} failed ({}) and offline fallback failed ({})",
                        label, spec.api_base, live_err, off_err
                    );
                    if spec.optional {
                        eprintln!("warning: skipping unreachable {}", msg);
                        return Ok(None);
                    }
                    return Err(msg);
                }
            },
        }
    } else if spec.config.is_some() || spec.swap.is_some() {
        let doc = load_swap_doc(spec.config.clone(), spec.swap.clone(), data)?;
        clients::models_from_swap(&doc)
    } else {
        match fetch_models(&spec.api_base) {
            Ok(m) => m,
            Err(e) => {
                if spec.optional {
                    eprintln!("warning: skipping unreachable source {}: {}", label, e);
                    return Ok(None);
                }
                return Err(format!("source {}: {}", label, e));
            }
        }
    };
    Ok(Some(ResolvedSource {
        name: spec.name.clone(),
        api_base: spec.api_base.clone(),
        prefix: spec.prefix.clone(),
        models,
    }))
}

fn sync_target(
    target: &FileTarget,
    resolved: &[ResolvedSource],
    total_sources: usize,
    dry_run: bool,
) -> Result<(), String> {
    let applicable: Vec<&ResolvedSource> = match target.source.as_deref() {
        Some(sname) => resolved
            .iter()
            .filter(|s| s.name.as_deref() == Some(sname))
            .collect(),
        None => resolved.iter().collect(),
    };
    if applicable.is_empty() {
        return Ok(());
    }
    let path = &target.path;
    let raw = if Path::new(path).exists() {
        fs::read_to_string(path).map_err(|e| format!("{}: {}", path, e))?
    } else {
        String::new()
    };
    let is_yaml = path.ends_with(".yaml") || path.ends_with(".yml");
    let mut cfg = if raw.trim().is_empty() {
        if is_yaml {
            Value::Array(vec![])
        } else {
            Value::Object(serde_json::Map::new())
        }
    } else if is_yaml {
        serde_yaml::from_str(&raw).map_err(|e| format!("{}: {}", path, e))?
    } else {
        let clean = clients::strip_jsonc(&raw);
        serde_json::from_str(&clean).map_err(|e| format!("{}: {}", path, e))?
    };
    let Some(fmt) = clients::detect_format(path, &cfg) else {
        eprintln!("!!! could not determine format for {}", path);
        return Ok(());
    };
    if fmt == "llm" {
        let mut rendered = raw.clone();
        for src in &applicable {
            let pfx = src.prefix.as_deref().or(src.name.as_deref());
            rendered = clients::merge_llm_yaml(&rendered, &src.models, &src.api_base, pfx);
        }
        if rendered != raw {
            if dry_run {
                println!("DRY RUN: would write {}", path);
            } else {
                write_atomic(Path::new(path), rendered.as_bytes())?;
                println!("updated {}", path);
            }
        }
        return Ok(());
    }
    if fmt == "goose" && target.source.is_none() && total_sources > 1 {
        eprintln!(
            "warning: skipping {} (goose is single-endpoint; bind it with 'source:' in clients.yaml)",
            path
        );
        return Ok(());
    }
    let mut changed = false;
    for src in &applicable {
        let step = match fmt {
            "pi" => {
                clients::process_pi_named(&mut cfg, &src.models, &src.api_base, src.name.as_deref())
            }
            "opencode" => clients::process_opencode_named(
                &mut cfg,
                &src.models,
                &src.api_base,
                src.name.as_deref(),
            ),
            "goose" => clients::process_goose(&mut cfg, &src.models),
            "qwen" => clients::process_qwen(&mut cfg, &src.models, &src.api_base),
            _ => false,
        };
        changed |= step;
    }
    if !changed {
        return Ok(());
    }
    if dry_run {
        println!("DRY RUN: would write {}", path);
    } else {
        let text = serde_json::to_string_pretty(&cfg)
            .map_err(|e| format!("{}: encode json: {}", path, e))?;
        write_atomic(Path::new(path), (text + "\n").as_bytes())?;
        println!("updated {}", path);
    }
    Ok(())
}

pub fn run(argv: &[String]) -> Result<u8, String> {
    let args = parse_args(argv)?;
    if args.help {
        println!(
            "usage: aimbot clients [--clients-config FILE] [--api-base URL | --config FILE | --swap FILE] [--dry-run] [--prefix P] [files ...]"
        );
        return Ok(0);
    }
    let has_cli_source = args.api_base.is_some() || args.config.is_some() || args.swap.is_some();
    let use_config_file = args.clients_config.is_some() || args.paths.is_empty();

    let (mut files, mut sources) = if use_config_file {
        let cfg_path = match args.clients_config {
            Some(p) => p,
            None => default_clients_config()
                .filter(|p| p.exists())
                .ok_or_else(|| {
                    "clients requires <files ...> or ~/.config/aimbot/clients.yaml (or --clients-config FILE)"
                        .to_string()
                })?,
        };
        load_clients_config(&cfg_path)?
    } else {
        (Vec::new(), Vec::new())
    };

    if !args.paths.is_empty() {
        files = args
            .paths
            .into_iter()
            .map(|path| FileTarget { path, source: None })
            .collect();
    }
    if has_cli_source || sources.is_empty() {
        sources = vec![SourceSpec {
            name: None,
            api_base: args
                .api_base
                .unwrap_or_else(|| DEFAULT_API_BASE.to_string()),
            prefix: args.prefix,
            local: false,
            config: args.config,
            swap: args.swap,
            optional: false,
        }];
    } else if let Some(pfx) = args.prefix
        && sources.len() == 1
    {
        sources[0].prefix = Some(pfx);
    }
    if files.is_empty() {
        return Err("clients config defines no target files".into());
    }

    let total_sources = sources.len();
    let mut resolved = Vec::new();
    for spec in &sources {
        if let Some(src) = resolve_source(spec, args.data.as_deref())? {
            resolved.push(src);
        }
    }
    for target in &files {
        sync_target(target, &resolved, total_sources, args.dry_run)?;
    }
    Ok(0)
}
