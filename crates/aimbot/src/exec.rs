//! `aimbot exec`: resolve `hf://` arguments to local cache paths, write any
//! launch-time config a server needs (such as `audiocpp_server`), and exec.

use crate::cache::{self, Locate};
use serde_json::{Map, Value, json};
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const HF_SCHEME: &str = "hf://";
const AUDIOCPP_BIN: &str = "audiocpp_server";
const AUDIOCPP_FLAGS: [&str; 6] = [
    "--family",
    "--model",
    "--id",
    "--task",
    "--mode",
    "--session-option",
];

pub const EXEC_USAGE: &str = "usage: aimbot exec [--fetch] [--verbose] [--] command [args ...]

rewrite hf://owner/repo[:fragment[:scale]] arguments to local huggingface cache
paths, then exec the command. flags must precede the command; `--` ends them.

  -f, --fetch      download a ref that is not cached yet (default: fail)
  -v, --verbose    report each ref as it resolves";

pub struct ExecArgs {
    pub fetch: bool,
    pub verbose: bool,
    pub command: Vec<String>,
}

/// split our own flags off the front; stop at the first unrecognized token so
/// the wrapped command stays free to accept flags of the same name.
pub fn parse_args(argv: &[String]) -> Result<ExecArgs, String> {
    let (mut fetch, mut verbose) = (false, false);
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--" => {
                i += 1;
                break;
            }
            "-f" | "--fetch" => fetch = true,
            "-v" | "--verbose" => verbose = true,
            "-h" | "--help" => return Err(EXEC_USAGE.into()),
            _ => break,
        }
        i += 1;
    }
    let command = argv[i..].to_vec();
    if command.is_empty() {
        return Err(EXEC_USAGE.into());
    }
    Ok(ExecArgs {
        fetch,
        verbose,
        command,
    })
}

fn is_scale(text: &str) -> bool {
    text.parse::<f64>().is_ok_and(f64::is_finite)
}

fn report_locate_error(ref_str: &str, found: &Locate, fetch: bool) -> String {
    match found {
        Locate::Ambiguous(names) => {
            eprintln!(
                "!!! {} matches {} files, expected one:",
                ref_str,
                names.len()
            );
            for n in names {
                eprintln!("    {}", n);
            }
            format!("could not resolve {}{}", HF_SCHEME, ref_str)
        }
        Locate::Partial { declared, missing } => {
            let parts: Vec<String> = missing.iter().map(|n| format!("{:05}", n)).collect();
            eprintln!(
                "!!! {} is {} shards, missing {} of {} from the cache",
                ref_str,
                declared,
                parts.join(","),
                declared
            );
            let hint = if fetch {
                ""
            } else {
                " (not cached; pass --fetch or prefetch the model)"
            };
            format!("could not resolve {}{}{}", HF_SCHEME, ref_str, hint)
        }
        Locate::Incomplete => format!(
            "could not resolve {}{} (a partial download is in the way; delete the matching *.incomplete blob under ~/.cache/huggingface/hub and refetch)",
            HF_SCHEME, ref_str
        ),
        Locate::Missing => {
            let hint = if fetch {
                ""
            } else {
                " (not cached; pass --fetch or prefetch the model)"
            };
            format!("could not resolve {}{}{}", HF_SCHEME, ref_str, hint)
        }
        Locate::Found(_) => unreachable!(),
    }
}

fn resolve_ref(ref_str: &str, fetch: bool, verbose: bool) -> Result<String, String> {
    let mut found = cache::locate_single(ref_str);
    let fetchable = matches!(found, Locate::Missing | Locate::Partial { .. });
    if fetchable && fetch {
        eprintln!(">>> fetching {} ...", ref_str);
        cache::fetch_ref(ref_str, verbose)?;
        found = cache::locate_single(ref_str);
    }
    match found {
        Locate::Found(path) => {
            let text = path.to_string_lossy().into_owned();
            if verbose {
                eprintln!(">>> {}{} -> {}", HF_SCHEME, ref_str, text);
            }
            Ok(text)
        }
        other => Err(report_locate_error(ref_str, &other, fetch)),
    }
}

/// rewrite every `hf://` item in one argument, keeping any trailing `:scale`.
fn rewrite_arg(arg: &str, fetch: bool, verbose: bool) -> Result<String, String> {
    if !arg.starts_with(HF_SCHEME) {
        return Ok(arg.to_string());
    }
    let mut out = Vec::new();
    for item in arg.split(',') {
        let Some(raw) = item.strip_prefix(HF_SCHEME) else {
            out.push(item.to_string());
            continue;
        };
        // only a third colon-separated field is a scale: `repo:fragment` stays whole
        let (ref_str, scale) = match raw.rsplit_once(':') {
            Some((head, tail)) if head.matches(':').count() == 1 && is_scale(tail) => {
                (head, Some(tail))
            }
            _ => (raw, None),
        };
        let path = resolve_ref(ref_str, fetch, verbose)?;
        match scale {
            Some(s) => out.push(format!("{}:{}", path, s)),
            None => out.push(path),
        }
    }
    Ok(out.join(","))
}

fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("aimbot")
}

/// audiocpp_server reads its models only from a json `--config`, so translate
/// `--family`/`--model` flags into a per-port config file under `$XDG_RUNTIME_DIR/aimbot`.
fn maybe_audiocpp_config(resolved: Vec<String>) -> Result<Vec<String>, String> {
    let bin = Path::new(&resolved[0])
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    let args = &resolved[1..];
    let has_model_flag = args.iter().any(|a| a == "--family" || a == "--model");
    if bin != AUDIOCPP_BIN || !has_model_flag || args.iter().any(|a| a == "--config") {
        return Ok(resolved);
    }
    let mut fields: Map<String, Value> = Map::new();
    let mut session_opts: Map<String, Value> = Map::new();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        if AUDIOCPP_FLAGS.contains(&flag) {
            let val = args
                .get(i + 1)
                .ok_or_else(|| format!("{} needs a value", flag))?;
            if flag == "--session-option" {
                let (k, v) = val.split_once('=').unwrap_or((val.as_str(), ""));
                session_opts.insert(k.to_string(), json!(v));
            } else {
                fields.insert(flag.to_string(), json!(val));
            }
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    let family = fields
        .get("--family")
        .and_then(Value::as_str)
        .ok_or("--family is required")?;
    let model = fields
        .get("--model")
        .and_then(Value::as_str)
        .ok_or("--model is required")?;
    let mut entry = Map::new();
    entry.insert(
        "id".into(),
        json!(fields.get("--id").and_then(Value::as_str).unwrap_or(family)),
    );
    entry.insert("family".into(), json!(family));
    entry.insert("path".into(), json!(model));
    entry.insert(
        "task".into(),
        json!(
            fields
                .get("--task")
                .and_then(Value::as_str)
                .unwrap_or("tts")
        ),
    );
    entry.insert(
        "mode".into(),
        json!(
            fields
                .get("--mode")
                .and_then(Value::as_str)
                .unwrap_or("offline")
        ),
    );
    entry.insert("lazy".into(), json!(false));
    if !session_opts.is_empty() {
        entry.insert("session_options".into(), Value::Object(session_opts));
    }
    let port = rest
        .windows(2)
        .find(|w| w[0] == "--port")
        .map(|w| w[1].as_str())
        .unwrap_or("default");
    let dir = runtime_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {}", dir.display(), e))?;
    let cfg_path = dir.join(format!("audiocpp.{}.json", port));
    let body = serde_json::to_string_pretty(&json!({"models": [Value::Object(entry)]}))
        .map_err(|e| format!("audiocpp config json: {}", e))?;
    fs::write(&cfg_path, body).map_err(|e| format!("{}: {}", cfg_path.display(), e))?;
    let mut out = vec![
        resolved[0].clone(),
        "--config".into(),
        cfg_path.to_string_lossy().into_owned(),
    ];
    out.extend(rest);
    Ok(out)
}

pub fn run(argv: &[String]) -> Result<(), String> {
    let args = parse_args(argv)?;
    let resolved: Vec<String> = args
        .command
        .iter()
        .map(|a| rewrite_arg(a, args.fetch, args.verbose))
        .collect::<Result<_, _>>()?;
    let final_argv = maybe_audiocpp_config(resolved)?;
    // exec rather than spawn so the server inherits this pid and receives stop signals directly
    let err = Command::new(&final_argv[0]).args(&final_argv[1..]).exec();
    Err(format!("failed to exec {}: {}", final_argv[0], err))
}
