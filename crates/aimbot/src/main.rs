//! `aimbot`: a host's model servers from the registry, as one binary.
//!
//! the registry's run-time facts are embedded at build time from
//! docs/runtime.json, so a host needs this file and its own config and
//! nothing else. `--data` reads another runtime.json instead.

mod cache;
mod cleanup;
mod clients;
mod data;
mod links;
mod prefetch;
mod query;

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const RUNTIME: &str = include_str!("../../../docs/runtime.json");
/// the examples a host config may name with `extends`
const EXAMPLES: [(&str, &str); 4] = [
    ("default", include_str!("../../../examples/default.yaml")),
    ("gpu-24", include_str!("../../../examples/gpu-24.yaml")),
    ("mac-64", include_str!("../../../examples/mac-64.yaml")),
    (
        "strix-halo-128",
        include_str!("../../../examples/strix-halo-128.yaml"),
    ),
];
const CONFIG_NAME: &str = "models.yaml";
const OUTPUT_NAME: &str = "llama-swap.yaml";

const USAGE: &str = "usage: aimbot [query flags ...] | aimbot <command> [args ...]

roster query (default when called with no command or with --flags):
  aimbot [--list] [--columns K,...] [--sort K] [--asc|--desc] [--limit N]
         [--grep TEXT] [--modality M,...] [--flag F,...] [--engine E,...]
         [--license L,...] [--publisher P,...] [--min-params B] [--max-params B]
         [--weights W] [--weight K=V ...] [--ram GIB] [--reserve GIB] [--ctx N]
         [--slots N] [--cap C] [--floor F] [--raw] [--no-lazy] [--ladder]
         [--all] [--json|--tsv] [--data JSON]

host commands:
  generate [--config FILE] [--out FILE] [--manifest FILE] [--data RUNTIME_JSON]
             write the server-manager config for a host config
  validate [--config FILE] [--data RUNTIME_JSON] [--json]
             check a host config against the registry and memory budgets
  groups   [--config FILE] [--data RUNTIME_JSON] [--check SWAP_YAML] [--json]
             print derived swap-group membership, or diff against a config
  requirements [--config FILE] [--data RUNTIME_JSON] [--json]
             print engine and llama.cpp build/PR requirements for a host config
  argv     <model> [--quant REPO:TAG] [--profile P] [--engine E] [--json]
             print the runnable server command for one model and rung
  locate   [--single] [--in DIR] owner/repo[:fragment]
             locate cached huggingface files for a repo or quant
  refs     [--config FILE | --swap FILE] [--repos-only] [models ...]
             emit (repo, fragment) TSV referenced by a host or swap config
  prefetch [--config FILE | --swap FILE] [-y] [-f] [-v] [-q] [models_or_repo_specs ...]
             download missing huggingface files referenced by a config or spec
  cleanup  [--config FILE | --swap FILE] [-y] [--dry-run] [--repair]
             prune unreferenced gguf repos, stale quants, and bad pointers
  clients  [--clients-config FILE] [--api-base URL | --config FILE | --swap FILE]
             [--dry-run] [--prefix P] [files ...]
             sync pi, opencode, goose, qwen, and llm client configs
  link     [--config FILE | --swap FILE] [--data FILE] [--prune]
             sync stable local model symlinks into the huggingface hub cache
  data     <update|status|reset> [--tag vX.Y.Z | --pages | --url URL] [--dir DIR]
             refresh, inspect, or reset cached data.json and runtime.json

the host config is read from --config, else ~/.config/aimbot/models.yaml,
else /etc/aimbot/models.yaml. the output goes to --out, else
$XDG_STATE_HOME/aimbot/llama-swap.yaml.";

struct GenerateArgs {
    config: Option<PathBuf>,
    out: Option<PathBuf>,
    manifest: Option<PathBuf>,
    data: Option<PathBuf>,
}

fn parse_generate(argv: &[String]) -> Result<GenerateArgs, String> {
    let mut it = argv.iter();
    let mut args = GenerateArgs {
        config: None,
        out: None,
        manifest: None,
        data: None,
    };
    while let Some(a) = it.next() {
        let mut value = || {
            it.next()
                .map(PathBuf::from)
                .ok_or(format!("{} takes a value", a))
        };
        match a.as_str() {
            "--config" => args.config = Some(value()?),
            "--out" => args.out = Some(value()?),
            "--manifest" => args.manifest = Some(value()?),
            "--data" => args.data = Some(value()?),
            "-h" | "--help" => return Err(USAGE.into()),
            other => return Err(format!("unknown argument {}\n\n{}", other, USAGE)),
        }
    }
    Ok(args)
}

/// write bytes to a sibling temp file and rename atomically so live file
/// watchers never read a partially-written config.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent).map_err(|e| format!("{}: {}", parent.display(), e))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("output");
    let tmp = parent.join(format!(".aimbot-{}-{}.tmp", std::process::id(), name));
    if let Err(e) = std::fs::write(&tmp, bytes) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("{}: {}", tmp.display(), e));
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("{}: {}", path.display(), e));
    }
    Ok(())
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {}", path.display(), e))
}

fn yaml(text: &str, origin: &str) -> Result<Value, String> {
    serde_yaml::from_str(text).map_err(|e| format!("{}: {}", origin, e))
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// the first host config that exists: the user's, then the system's.
fn config_path(given: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(p) = given {
        return Ok(p);
    }
    let candidates = [
        home().map(|h| h.join(".config/aimbot").join(CONFIG_NAME)),
        Some(PathBuf::from("/etc/aimbot").join(CONFIG_NAME)),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|p| p.exists())
        .ok_or_else(|| {
            format!(
                "no host config: pass --config or write ~/.config/aimbot/{}",
                CONFIG_NAME
            )
        })
}

fn output_path(given: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(p) = given {
        return Ok(p);
    }
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(".local/state")))
        .ok_or("no $XDG_STATE_HOME or $HOME to write under; pass --out")?;
    Ok(state.join("aimbot").join(OUTPUT_NAME))
}

/// a host config with the example it names folded underneath.
fn host_config(path: &Path) -> Result<Value, String> {
    let cfg = yaml(&read(path)?, &path.display().to_string())?;
    let Some(name) = cfg.get("extends").and_then(Value::as_str) else {
        return Ok(cfg);
    };
    let (_, text) = EXAMPLES.iter().find(|(n, _)| *n == name).ok_or_else(|| {
        format!(
            "{}: extends {}, which is not an example this build carries \
                                (have: {})",
            path.display(),
            name,
            EXAMPLES.iter().map(|e| e.0).collect::<Vec<_>>().join(", ")
        )
    })?;
    Ok(aimbot_core::overlay(&yaml(text, name)?, &cfg))
}

pub fn load_runtime(data: Option<&Path>) -> Result<Value, String> {
    match data {
        Some(p) => serde_json::from_str(&read(p)?).map_err(|e| format!("{}: {}", p.display(), e)),
        None => {
            if let Some(cached) = data::load_cached_runtime() {
                return Ok(cached);
            }
            serde_json::from_str(RUNTIME).map_err(|e| format!("embedded runtime.json: {}", e))
        }
    }
}

fn generate(args: GenerateArgs) -> Result<(), String> {
    let config = config_path(args.config)?;
    let cfg = host_config(&config)?;
    let runtime = load_runtime(args.data.as_deref())?;
    let (text, models, groups) = aimbot_core::generate(&cfg, &runtime)?;
    let out = output_path(args.out)?;
    write_atomic(&out, text.as_bytes())?;
    if let Some(manifest_path) = args.manifest {
        let swap_doc = yaml(&text, "generated llama-swap.yaml")?;
        let m = aimbot_core::manifest(&cfg, &swap_doc, &runtime)?;
        let body =
            serde_json::to_string_pretty(&m).map_err(|e| format!("manifest json: {}", e))? + "\n";
        write_atomic(&manifest_path, body.as_bytes())?;
    }
    println!(
        "wrote {}: {} models, {} groups",
        out.display(),
        models,
        groups
    );
    Ok(())
}

fn validate_cmd(argv: &[String]) -> Result<bool, String> {
    let (mut config, mut data, mut as_json) = (None, None, false);
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--config" => config = Some(PathBuf::from(it.next().ok_or("--config takes a value")?)),
            "--data" => data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "--json" => as_json = true,
            "-h" | "--help" => return Err(USAGE.into()),
            other => return Err(format!("unknown argument {}\n\n{}", other, USAGE)),
        }
    }
    let path = config_path(config)?;
    let cfg = host_config(&path)?;
    let runtime = load_runtime(data.as_deref())?;
    let origin = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("models.yaml");
    let report = aimbot_core::validate::check(&cfg, &runtime, origin);
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report.findings_json()).unwrap_or_else(|_| "[]".into())
        );
    } else {
        for f in &report.findings {
            eprintln!("!!! {}: {}", f.where_, f.error);
        }
        println!(
            "1 host config against {} registry models, {} error(s); budget checked on {} (weights + f16 kv) and context on {} of {} entries",
            report.registry_models,
            report.findings.len(),
            report.budget_checked,
            report.context_checked,
            report.total_entries
        );
        if let Some(gib) = report.resident_gib
            && report.budget_gib > 0.0
        {
            println!(
                "{}: {} together are {:.1} gib of the {:.1} budget, leaving {:.1} for their prompt caches",
                origin,
                report.resident_aliases.join(", "),
                gib,
                report.budget_gib,
                report.budget_gib - gib
            );
        }
    }
    Ok(report.findings.is_empty())
}

fn groups_cmd(argv: &[String]) -> Result<bool, String> {
    let (mut config, mut data, mut check_path, mut as_json) = (None, None, None, false);
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--config" => config = Some(PathBuf::from(it.next().ok_or("--config takes a value")?)),
            "--data" => data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "--check" => {
                check_path = Some(PathBuf::from(it.next().ok_or("--check takes a value")?))
            }
            "--json" => as_json = true,
            "-h" | "--help" => return Err(USAGE.into()),
            other => return Err(format!("unknown argument {}\n\n{}", other, USAGE)),
        }
    }
    let path = config_path(config)?;
    let cfg = host_config(&path)?;
    let runtime = load_runtime(data.as_deref())?;
    let mut derived: std::collections::BTreeMap<String, Vec<String>> =
        aimbot_core::derive_groups(&cfg, &runtime)?
            .into_iter()
            .map(|(g, mut m)| {
                m.sort();
                (g, m)
            })
            .collect();
    if let Some(swap_path) = check_path {
        let doc = yaml(&read(&swap_path)?, &swap_path.display().to_string())?;
        let mut want: std::collections::BTreeMap<String, Vec<String>> =
            std::collections::BTreeMap::new();
        for (g, v) in doc
            .get("groups")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let mut members: Vec<String> = v
                .get("members")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect();
            members.sort();
            want.insert(g.clone(), members);
        }
        let all_groups: std::collections::BTreeSet<String> =
            want.keys().chain(derived.keys()).cloned().collect();
        let mut bad = 0usize;
        for g in &all_groups {
            let a: std::collections::BTreeSet<&String> =
                want.get(g).into_iter().flatten().collect();
            let b: std::collections::BTreeSet<&String> =
                derived.get(g).into_iter().flatten().collect();
            if a == b {
                println!("  ok    {:<20} {}", g, a.len());
            } else {
                bad += 1;
                let missing: Vec<&str> = a.difference(&b).map(|s| s.as_str()).collect();
                let extra: Vec<&str> = b.difference(&a).map(|s| s.as_str()).collect();
                println!("  DIFF  {:<20} missing={:?} extra={:?}", g, missing, extra);
            }
        }
        println!(
            "\n{} of {} groups reproduce exactly",
            all_groups.len() - bad,
            all_groups.len()
        );
        return Ok(bad == 0);
    }
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&derived).unwrap_or_else(|_| "{}".into())
        );
    } else {
        for (g, members) in derived.iter_mut() {
            println!("{:<20} {}", g, members.len());
            for m in members {
                println!("    {}", m);
            }
        }
    }
    Ok(true)
}

/// load a llama-swap yaml document, either directly from `--swap` or by
/// generating in memory from a host config (`--config`).
pub fn load_swap_doc(
    config: Option<PathBuf>,
    swap: Option<PathBuf>,
    data: Option<&Path>,
) -> Result<Value, String> {
    if let Some(p) = swap {
        return yaml(&read(&p)?, &p.display().to_string());
    }
    let path = config_path(config)?;
    let cfg = host_config(&path)?;
    // if a caller passed a llama-swap.yaml via --config, read it directly
    if cfg.get("models").is_some() && cfg.get("selection").is_none() {
        return Ok(cfg);
    }
    let runtime = load_runtime(data)?;
    let (text, _, _) = aimbot_core::generate(&cfg, &runtime)?;
    yaml(&text, "generated llama-swap.yaml")
}

fn locate_cmd(argv: &[String]) -> Result<u8, String> {
    let (mut single, mut in_dir, mut repo) = (false, None, None);
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--single" => single = true,
            "--in" => in_dir = Some(PathBuf::from(it.next().ok_or("--in takes a value")?)),
            "-h" | "--help" => return Err(USAGE.into()),
            other if other.starts_with('-') => {
                return Err(format!("unknown argument {}\n\n{}", other, USAGE));
            }
            val => repo = Some(val.to_string()),
        }
    }
    let repo = repo.ok_or("locate requires owner/repo[:fragment]")?;
    if single {
        match cache::locate_single_in(&repo, in_dir.as_deref()) {
            cache::Locate::Found(p) => {
                println!("{}", p.display());
                Ok(0)
            }
            cache::Locate::Missing => Ok(cache::EXIT_MISSING),
            cache::Locate::Incomplete => Ok(cache::EXIT_INCOMPLETE),
            cache::Locate::Ambiguous(names) => {
                eprintln!("!!! {} matches {} files, expected one:", repo, names.len());
                for n in names {
                    eprintln!("    {}", n);
                }
                Ok(cache::EXIT_AMBIGUOUS)
            }
            cache::Locate::Partial { declared, missing } => {
                let parts: Vec<String> = missing.iter().map(|n| format!("{:05}", n)).collect();
                eprintln!(
                    "!!! {} is {} shards, missing {} of {} from the cache",
                    repo,
                    declared,
                    parts.join(","),
                    declared
                );
                Ok(cache::EXIT_PARTIAL)
            }
        }
    } else {
        let (files, complete) = cache::locate_all_in(&repo, in_dir.as_deref());
        if files.is_empty() {
            return Ok(cache::EXIT_MISSING);
        }
        for f in &files {
            println!("{}", f.display());
        }
        Ok(if complete { 0 } else { cache::EXIT_INCOMPLETE })
    }
}

fn refs_cmd(argv: &[String]) -> Result<u8, String> {
    let (mut config, mut swap, mut data, mut repos_only) = (None, None, None, false);
    let mut models: Vec<String> = Vec::new();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--config" => config = Some(PathBuf::from(it.next().ok_or("--config takes a value")?)),
            "--swap" => swap = Some(PathBuf::from(it.next().ok_or("--swap takes a value")?)),
            "--data" => data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "--repos-only" => repos_only = true,
            "-h" | "--help" => return Err(USAGE.into()),
            other if other.starts_with('-') => {
                return Err(format!("unknown argument {}\n\n{}", other, USAGE));
            }
            val => models.push(val.to_string()),
        }
    }
    let doc = load_swap_doc(config, swap, data.as_deref())?;
    let filter = (!models.is_empty()).then_some(models.as_slice());
    let refs = match aimbot_core::refs::from_swap(&doc, filter) {
        Ok(r) => r,
        Err(missing) => {
            for m in missing {
                eprintln!("!!! model not found in config: {}", m);
            }
            return Ok(2);
        }
    };
    if repos_only {
        for repo in refs.keys() {
            println!("{}", repo);
        }
        return Ok(0);
    }
    for (repo, frags) in refs {
        if frags.is_empty() {
            println!("{}\t", repo);
        } else {
            for f in frags {
                println!("{}\t{}", repo, f);
            }
        }
    }
    Ok(0)
}

fn format_models_list(v: &Value) -> String {
    v.get("models")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

fn format_pr_meta(
    v: &Value,
    state_k: &str,
    draft_k: &str,
    author_k: &str,
    maint_k: &str,
) -> String {
    let mut tags = Vec::new();
    if let Some(st) = v.get(state_k).and_then(Value::as_str) {
        let draft = v.get(draft_k).and_then(Value::as_bool) == Some(true);
        tags.push(if draft {
            format!("{} draft", st)
        } else {
            st.into()
        });
    }
    if let Some(a) = v.get(author_k).and_then(Value::as_str) {
        tags.push(a.into());
    }
    if v.get(maint_k).and_then(Value::as_bool) == Some(true) {
        tags.push("maintainer".into());
    }
    tags.join(", ")
}

fn format_fork_meta(fork: &Value) -> String {
    let mut parts = Vec::new();
    if let Some(b) = fork.get("branch").and_then(Value::as_str) {
        parts.push(format!("branch {}", b));
    }
    if let Some(p) = fork.get("pin").and_then(Value::as_str) {
        parts.push(format!("pin {}", p));
    }
    if let Some(n) = fork.get("pr").and_then(Value::as_u64) {
        let meta = format_pr_meta(fork, "pr_state", "pr_draft", "pr_author", "pr_maintainer");
        if meta.is_empty() {
            parts.push(format!("pr #{}", n));
        } else {
            parts.push(format!("pr #{} {}", n, meta));
        }
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join(", "))
    }
}

fn print_requirements(req: &Value) {
    let engines: Vec<&str> = req
        .get("engines")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    println!("engines: {}", engines.join(", "));
    let Some(llama) = req.get("llama.cpp").and_then(Value::as_object) else {
        return;
    };
    if let Some(since) = llama.get("min_since").and_then(Value::as_str) {
        println!("llama.cpp mainline: >= {}", since);
    }
    for pr in llama
        .get("prs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let tags = format_pr_meta(pr, "state", "draft", "author", "maintainer");
        let meta = if tags.is_empty() {
            String::new()
        } else {
            format!(" ({})", tags)
        };
        println!(
            "llama.cpp pr #{}{}: {}",
            pr.get("pr").and_then(Value::as_u64).unwrap_or(0),
            meta,
            format_models_list(pr)
        );
    }
    for fork in llama
        .get("forks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        println!(
            "llama.cpp fork {}{}: {}",
            fork.get("fork").and_then(Value::as_str).unwrap_or(""),
            format_fork_meta(fork),
            format_models_list(fork)
        );
    }
    for patch in llama
        .get("patches")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        println!(
            "llama.cpp patch {}: {}",
            patch.get("patch").and_then(Value::as_str).unwrap_or(""),
            format_models_list(patch)
        );
    }
}

fn requirements_cmd(argv: &[String]) -> Result<u8, String> {
    let (mut config, mut data, mut as_json) = (None, None, false);
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--config" => config = Some(PathBuf::from(it.next().ok_or("--config takes a value")?)),
            "--data" => data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "--json" => as_json = true,
            "-h" | "--help" => return Err(USAGE.into()),
            other => return Err(format!("unknown argument {}\n\n{}", other, USAGE)),
        }
    }
    let path = config_path(config)?;
    let cfg = host_config(&path)?;
    let runtime = load_runtime(data.as_deref())?;
    let req = aimbot_core::runtime_requirements(&cfg, &runtime)?;
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&req).unwrap_or_else(|_| "{}".into())
        );
    } else {
        print_requirements(&req);
    }
    Ok(0)
}

fn argv_cmd(argv: &[String]) -> Result<u8, String> {
    let (mut model_arg, mut quant, mut profile, mut engine_override, mut data) =
        (None, None, None, None, None);
    let mut as_json = false;
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--quant" | "--rung" => {
                quant = Some(it.next().ok_or("--quant takes a value")?.to_string())
            }
            "--profile" => profile = Some(it.next().ok_or("--profile takes a value")?.to_string()),
            "--engine" => {
                engine_override = Some(it.next().ok_or("--engine takes a value")?.to_string())
            }
            "--data" => data = Some(PathBuf::from(it.next().ok_or("--data takes a value")?)),
            "--json" => as_json = true,
            "-h" | "--help" => return Err(USAGE.into()),
            other if other.starts_with('-') => {
                return Err(format!("unknown argument {}\n\n{}", other, USAGE));
            }
            val => model_arg = Some(val.to_string()),
        }
    }
    let wanted = model_arg.ok_or("argv requires a model repo or short name")?;
    let runtime = load_runtime(data.as_deref())?;
    let raw: aimbot_core::ladder::Registry = runtime
        .get("models")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let reg = aimbot_core::ladder::attach(&raw);
    let key = if reg.contains_key(&wanted) {
        wanted
    } else {
        let lower = wanted.to_ascii_lowercase();
        reg.iter()
            .find(|(_, m)| {
                m.get("name")
                    .and_then(|n| n.get("short"))
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.to_ascii_lowercase() == lower)
            })
            .map(|(k, _)| k.clone())
            .ok_or_else(|| format!("model '{}' is not in the registry", wanted))?
    };
    let m = &reg[&key];
    let pick = if let Some(q) = &quant {
        let (repo, tag) = if q.contains('/') {
            q.rsplit_once(':').unwrap_or(("", q))
        } else {
            ("", q.as_str())
        };
        let query = if repo.is_empty() {
            serde_json::json!({"quant": tag})
        } else {
            serde_json::json!({"quant": tag, "repo": repo})
        };
        aimbot_core::ladder::resolve(&query, m)
            .into_iter()
            .next()
            .ok_or_else(|| format!("{}: no rung matches {}", key, q))?
    } else {
        m.get("rungs")
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .cloned()
            .ok_or_else(|| format!("{}: no rungs published", key))?
    };
    let engine = match engine_override {
        Some(e) => e,
        None => aimbot_core::engine::recommend(m, Some(&pick))
            .ok_or_else(|| format!("{}: no engine recommended", key))?,
    };
    let prof = profile.unwrap_or_else(|| {
        let sampling = m.get("sampling").and_then(Value::as_object);
        ["tool-use", "thinking", "instruct"]
            .iter()
            .find(|p| sampling.is_some_and(|s| s.contains_key(**p)))
            .map(|p| (*p).to_string())
            .or_else(|| sampling.and_then(|s| s.keys().next().cloned()))
            .unwrap_or_default()
    });
    let mut rt = serde_json::json!({"k": engine});
    if engine == "unslothai/llama.cpp" {
        rt["like"] = serde_json::json!("llama.cpp");
    }
    let role_flags = match engine.as_str() {
        "crispasr" => serde_json::json!({"codec": "--codec-model"}),
        "stable-diffusion.cpp" => {
            serde_json::json!({"vae": "--vae", "audio-vae": "--audio-vae", "llm": "--llm"})
        }
        _ => serde_json::json!({}),
    };
    let mut model_obj = m.clone();
    if let Some(o) = model_obj.as_object_mut() {
        o.insert("repo".into(), serde_json::json!(key));
    }
    let out = aimbot_core::command::build(&model_obj, &rt, Some(&pick), &prof, &role_flags);
    let facts = aimbot_core::ladder::facts(&key, &raw);
    let ctx = facts.get("context_native").and_then(Value::as_f64);
    let kv = aimbot_core::hostmem::kv_gib(facts, ctx);
    if as_json {
        let rt_info = aimbot_core::engine::runtime_info(m, Some(&pick));
        let payload = serde_json::json!({
            "model": key,
            "engine": engine,
            "rung": pick,
            "profile": prof,
            "label": out.get("label"),
            "text": out.get("text"),
            "kv_gib": kv,
            "runtime": rt_info.unwrap_or(Value::Null),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".into())
        );
    } else if let Some(text) = out.get("text").and_then(Value::as_str) {
        println!("{}", text);
    }
    Ok(0)
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let result: Result<u8, String> = match argv.first().map(String::as_str) {
        Some("generate") => parse_generate(&argv[1..]).and_then(generate).map(|()| 0),
        Some("validate") => validate_cmd(&argv[1..]).map(|ok| if ok { 0 } else { 1 }),
        Some("groups") => groups_cmd(&argv[1..]).map(|ok| if ok { 0 } else { 1 }),
        Some("requirements") => requirements_cmd(&argv[1..]),
        Some("argv") => argv_cmd(&argv[1..]),
        Some("locate") => locate_cmd(&argv[1..]),
        Some("refs") => refs_cmd(&argv[1..]),
        Some("prefetch") => prefetch::run(&argv[1..]),
        Some("cleanup") => cleanup::run(&argv[1..]),
        Some("clients") => clients::run(&argv[1..]),
        Some("link") => links::run(&argv[1..]),
        Some("data") => data::run(&argv[1..]),
        Some("query") => query::run(&argv[1..]),
        Some("-V" | "--version") => {
            println!("aimbot {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        Some("-h" | "--help") => {
            println!("{}", USAGE);
            Ok(0)
        }
        None => query::run(&[]),
        Some(flag) if flag.starts_with('-') => query::run(&argv),
        Some(other) => Err(format!("unknown command {}\n\n{}", other, USAGE)),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("!!! {}", e);
            ExitCode::FAILURE
        }
    }
}
