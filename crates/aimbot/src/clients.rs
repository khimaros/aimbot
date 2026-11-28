//! `aimbot clients`: sync client configs (`pi`, `opencode`, `goose`, `qwen`,
//! `llm`) from a live `/v1/models` endpoint or offline from a host config.

use crate::{load_swap_doc, write_atomic};
use aimbot_core::clients;
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Command;

const DEFAULT_API_BASE: &str = "http://localhost:7860/v1";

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

/// zero-dependency HTTP/1.1 GET for `http://`, with `curl` fallback for `https://`.
fn http_get(url: &str) -> Result<String, String> {
    if url.starts_with("https://") {
        let out = Command::new("curl")
            .args(["-fsSL", url])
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
    let mut stream = TcpStream::connect(&addr).map_err(|e| format!("{}: {}", url, e))?;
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

pub fn run(argv: &[String]) -> Result<u8, String> {
    let (mut api_base, mut config, mut swap, mut data, mut prefix) = (None, None, None, None, None);
    let mut dry_run = false;
    let mut paths: Vec<String> = Vec::new();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--api-base" => {
                api_base = Some(it.next().ok_or("--api-base takes a value")?.to_string())
            }
            "--config" => config = Some(PathBuf::from(it.next().ok_or("--config takes a value")?)),
            "--swap" => swap = Some(PathBuf::from(it.next().ok_or("--swap takes a value")?)),
            "--data" => data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "--prefix" => prefix = Some(it.next().ok_or("--prefix takes a value")?.to_string()),
            "--dry-run" => dry_run = true,
            "-h" | "--help" => {
                println!(
                    "usage: aimbot clients [--api-base URL | --config FILE | --swap FILE] [--dry-run] [--prefix P] <files ...>"
                );
                return Ok(0);
            }
            other if other.starts_with('-') => return Err(format!("unknown argument {}", other)),
            val => paths.push(val.to_string()),
        }
    }
    if paths.is_empty() {
        return Err("clients requires at least one client config file".into());
    }
    let effective_base = api_base
        .clone()
        .unwrap_or_else(|| DEFAULT_API_BASE.to_string());
    let models = if config.is_some() || swap.is_some() {
        let doc = load_swap_doc(config, swap, data.as_deref())?;
        clients::models_from_swap(&doc)
    } else {
        fetch_models(&effective_base)?
    };

    for path in paths {
        let raw = if std::path::Path::new(&path).exists() {
            fs::read_to_string(&path).map_err(|e| format!("{}: {}", path, e))?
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
        let Some(fmt) = clients::detect_format(&path, &cfg) else {
            eprintln!("!!! could not determine format for {}", path);
            continue;
        };
        if fmt == "llm" {
            let rendered = clients::render_llm_yaml(&models, &effective_base, prefix.as_deref());
            if rendered != raw {
                if dry_run {
                    println!("DRY RUN: would write {}", path);
                } else {
                    write_atomic(Path::new(&path), rendered.as_bytes())?;
                    println!("updated {}", path);
                }
            }
            continue;
        }
        let changed = match fmt {
            "pi" => clients::process_pi(&mut cfg, &models, &effective_base),
            "opencode" => clients::process_opencode(&mut cfg, &models, &effective_base),
            "goose" => clients::process_goose(&mut cfg, &models),
            "qwen" => clients::process_qwen(&mut cfg, &models, &effective_base),
            _ => false,
        };
        if !changed {
            continue;
        }
        if dry_run {
            println!("DRY RUN: would write {}", path);
        } else {
            let text = serde_json::to_string_pretty(&cfg)
                .map_err(|e| format!("{}: encode json: {}", path, e))?;
            write_atomic(Path::new(&path), (text + "\n").as_bytes())?;
            println!("updated {}", path);
        }
    }
    Ok(0)
}
