//! `aimbot` terminal roster query cli, backed by `aimbot_core::roster` and
//! embedded `docs/data.json`.

use aimbot_core::roster::{QuerySettings, Roster};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::PathBuf;

const DATA_JSON: &str = include_str!("../../../docs/data.json");

#[derive(Default)]
struct QueryArgs {
    list: bool,
    columns: Vec<String>,
    limit: Option<usize>,
    as_json: bool,
    as_tsv: bool,
    data: Option<PathBuf>,
    settings: QuerySettings,
}

fn split_csv(s: &str) -> Vec<String> {
    s.split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

fn parse_billions(v: &str, flag: &str) -> Result<f64, String> {
    let clean = v.trim().to_ascii_lowercase();
    let trimmed = clean.trim_end_matches('b');
    trimmed
        .parse::<f64>()
        .map_err(|_| format!("{} '{}' is not a parameter count, try 4b", flag, v))
}

fn parse_args(argv: &[String]) -> Result<QueryArgs, String> {
    let mut args = QueryArgs::default();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        let mut need = |flag: &str| -> Result<String, String> {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{} takes a value", flag))
        };
        let (flag, inline) = match a.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_string())),
            _ => (a.as_str(), None),
        };
        let mut val = |f: &str| -> Result<String, String> {
            match inline.clone() {
                Some(v) => Ok(v),
                None => need(f),
            }
        };
        match flag {
            "--list" => args.list = true,
            "--columns" => args.columns = split_csv(&val(flag)?),
            "--sort" => args.settings.sort = Some(val(flag)?),
            "--asc" => {
                if args.settings.asc == Some(false) {
                    return Err("--asc and --desc cannot be combined".into());
                }
                args.settings.asc = Some(true);
            }
            "--desc" => {
                if args.settings.asc == Some(true) {
                    return Err("--asc and --desc cannot be combined".into());
                }
                args.settings.asc = Some(false);
            }
            "--limit" => {
                let raw = val(flag)?;
                args.limit = Some(
                    raw.parse::<usize>()
                        .map_err(|_| format!("--limit '{}' is not an integer", raw))?,
                );
            }
            "--grep" => args.settings.grep = Some(val(flag)?),
            "--modality" => args.settings.modalities = split_csv(&val(flag)?),
            "--flag" => args.settings.flags = split_csv(&val(flag)?),
            "--engine" => args.settings.engines = split_csv(&val(flag)?),
            "--license" => args.settings.licenses = split_csv(&val(flag)?),
            "--all" => args.settings.all = true,
            "--publisher" => args.settings.publishers = split_csv(&val(flag)?),
            "--min-params" => {
                args.settings.min_params = Some(parse_billions(&val(flag)?, flag)?);
            }
            "--max-params" => {
                args.settings.max_params = Some(parse_billions(&val(flag)?, flag)?);
            }
            "--weights" => args.settings.weights = Some(val(flag)?),
            "--weight" => {
                let raw = val(flag)?;
                let (k, v) = raw
                    .split_once('=')
                    .ok_or_else(|| format!("--weight '{}' must be KEY=VAL", raw))?;
                let num = v
                    .parse::<f64>()
                    .map_err(|_| format!("--weight '{}' value is not a number", raw))?;
                if !num.is_finite() || num < 0.0 {
                    return Err(format!("--weight '{}' value must be >= 0", raw));
                }
                args.settings
                    .weight_overrides
                    .push((k.trim().to_string(), num));
            }
            "--hardware" => args.settings.hardware = Some(val(flag)?),
            "--ram" => {
                let raw = val(flag)?;
                args.settings.ram = Some(
                    raw.parse::<f64>()
                        .map_err(|_| format!("--ram '{}' is not a number", raw))?,
                );
            }
            "--sram" => {
                let raw = val(flag)?;
                args.settings.sram = Some(
                    raw.parse::<f64>()
                        .map_err(|_| format!("--sram '{}' is not a number", raw))?,
                );
            }
            "--sram-bw" => {
                let raw = val(flag)?;
                args.settings.sram_bw = Some(
                    raw.parse::<f64>()
                        .map_err(|_| format!("--sram-bw '{}' is not a number", raw))?,
                );
            }
            "--nvme-bw" => {
                let raw = val(flag)?;
                args.settings.nvme_bw = Some(
                    raw.parse::<f64>()
                        .map_err(|_| format!("--nvme-bw '{}' is not a number", raw))?,
                );
            }
            "--fit" => args.settings.fit_mode = Some(val(flag)?),
            "--offload" => args.settings.offload = Some(split_csv(&val(flag)?)),
            "--reserve" => {
                let raw = val(flag)?;
                args.settings.reserve = Some(
                    raw.parse::<f64>()
                        .map_err(|_| format!("--reserve '{}' is not a number", raw))?,
                );
            }
            "--ctx" => {
                let raw = val(flag)?;
                args.settings.ctx = Some(
                    raw.parse::<i64>()
                        .map_err(|_| format!("--ctx '{}' is not an integer", raw))?
                        as f64,
                );
            }
            "--slots" => {
                let raw = val(flag)?;
                let n = raw
                    .parse::<i64>()
                    .map_err(|_| format!("--slots '{}' is not an integer", raw))?;
                if n < 1 {
                    return Err(format!("--slots '{}' must be >= 1", raw));
                }
                args.settings.slots = Some(n as f64);
            }
            "--cap" => args.settings.cap = Some(val(flag)?),
            "--floor" => args.settings.floor = Some(val(flag)?),
            "--raw" => args.settings.raw = Some(true),
            "--lazy" => args.settings.lazy = Some(true),
            "--no-lazy" => args.settings.lazy = Some(false),
            "--ladder" => args.settings.ladder = Some(true),
            "--best-perf" => args.settings.best_perf = Some(true),
            "--json" => {
                if args.as_tsv {
                    return Err("--json and --tsv cannot be combined".into());
                }
                args.as_json = true;
            }
            "--tsv" => {
                if args.as_json {
                    return Err("--json and --tsv cannot be combined".into());
                }
                args.as_tsv = true;
            }
            "--data" => args.data = Some(PathBuf::from(val(flag)?)),
            other => return Err(format!("unknown argument {}", other)),
        }
    }
    Ok(args)
}

fn check_vocab(args: &QueryArgs, vocab: &Value) -> Vec<String> {
    let keys_of = |field: &str| -> Vec<String> {
        vocab
            .get(field)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| {
                v.as_str()
                    .or_else(|| v.get("k").and_then(Value::as_str))
                    .map(String::from)
            })
            .collect()
    };
    let mut mods = keys_of("modalities");
    if let Some(ren) = vocab
        .get("renamed")
        .and_then(|r| r.get("modalities"))
        .and_then(Value::as_object)
    {
        for k in ren.keys() {
            mods.push(k.clone());
        }
    }
    let cols = keys_of("columns");
    let flags = keys_of("flags");
    let engines = keys_of("engines");
    let pubs = keys_of("publishers");
    let lics = keys_of("licenses");
    let caps = keys_of("caps");
    let floors = keys_of("floors");
    let presets = keys_of("presets");
    let hw_presets = keys_of("hardware_presets");
    let fit_modes = keys_of("fit_modes");
    let offloads = keys_of("offloads");

    let mut bad = Vec::new();
    let mut check_many = |label: &str, given: &[String], known: &[String]| {
        for n in given {
            if !known.contains(n) {
                bad.push(format!(
                    "{} '{}' is not one of: {}",
                    label,
                    n,
                    known.join(", ")
                ));
            }
        }
    };
    check_many("column", &args.columns, &cols);
    check_many("modalitie", &args.settings.modalities, &mods);
    check_many("flag", &args.settings.flags, &flags);
    check_many("engine", &args.settings.engines, &engines);
    check_many("license", &args.settings.licenses, &lics);
    check_many("publisher", &args.settings.publishers, &pubs);
    if let Some(off) = &args.settings.offload {
        check_many("offload", off, &offloads);
    }
    if let Some(s) = &args.settings.sort
        && !cols.contains(s)
    {
        bad.push(format!("column '{}' is not one of: {}", s, cols.join(", ")));
    }
    let is_bpw = |s: &str| {
        s.parse::<f64>()
            .ok()
            .is_some_and(|v| v.is_finite() && v >= 0.0)
    };
    if let Some(c) = &args.settings.cap
        && !caps.contains(c)
        && !is_bpw(c)
    {
        bad.push(format!("cap '{}' is not one of: {}", c, caps.join(", ")));
    }
    if let Some(f) = &args.settings.floor
        && !floors.contains(f)
        && !is_bpw(f)
    {
        bad.push(format!(
            "floor '{}' is not one of: {}",
            f,
            floors.join(", ")
        ));
    }
    if let Some(w) = &args.settings.weights
        && !presets.contains(w)
    {
        bad.push(format!(
            "weighting '{}' is not one of: {}",
            w,
            presets.join(", ")
        ));
    }
    if let Some(h) = &args.settings.hardware
        && !hw_presets.contains(h)
    {
        bad.push(format!(
            "hardware preset '{}' is not one of: {}",
            h,
            hw_presets.join(", ")
        ));
    }
    if let Some(fm) = &args.settings.fit_mode
        && !fit_modes.contains(fm)
    {
        bad.push(format!(
            "fit mode '{}' is not one of: {}",
            fm,
            fit_modes.join(", ")
        ));
    }
    bad
}

fn show_list(vocab: &Value) {
    let sections = [
        ("columns", "columns", true),
        ("modalities", "modalities", true),
        ("flags", "flags", true),
        ("weightings", "presets", false),
        ("hardware presets", "hardware_presets", false),
        ("licence tiers", "licenses", true),
    ];
    for (title, field, has_help) in sections {
        println!("{}:", title);
        for r in vocab
            .get(field)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let k = r.get("k").and_then(Value::as_str).unwrap_or("");
            let t = r.get("t").and_then(Value::as_str).unwrap_or("");
            let help = if has_help {
                r.get("help").and_then(Value::as_str).unwrap_or("")
            } else {
                ""
            };
            let trunc: String = help.chars().take(90).collect();
            println!("  {:<12} {:<22} {}", k, t, trunc);
        }
        println!();
    }
    for name in [
        "engines",
        "publishers",
        "caps",
        "floors",
        "fit_modes",
        "offloads",
    ] {
        let items: Vec<&str> = vocab
            .get(name)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        println!("{}: {}", name, items.join(", "));
    }
}

fn fmt_g(v: f64) -> String {
    if (v - v.trunc()).abs() < 1e-9 {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}

fn render_table(d: &Value, tsv: bool, limit: Option<usize>) {
    let mut heads: HashMap<String, String> = HashMap::new();
    let mut nums: HashSet<String> = HashSet::new();
    for c in d
        .get("vocab")
        .and_then(|v| v.get("columns"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(k) = c.get("k").and_then(Value::as_str) {
            heads.insert(
                k.to_string(),
                c.get("t").and_then(Value::as_str).unwrap_or(k).to_string(),
            );
            if c.get("num").and_then(Value::as_bool).unwrap_or(false) {
                nums.insert(k.to_string());
            }
        }
    }
    let keys: Vec<String> = d
        .get("keys")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(String::from)
        .collect();
    let all_rows = d
        .get("rows")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let rows = match limit {
        Some(n) if n > 0 => &all_rows[..n.min(all_rows.len())],
        _ => all_rows,
    };
    let mut table: Vec<Vec<String>> = Vec::with_capacity(rows.len() + 1);
    table.push(
        keys.iter()
            .map(|k| heads.get(k).cloned().unwrap_or_else(|| k.clone()))
            .collect(),
    );
    for r in rows {
        table.push(
            keys.iter()
                .map(|k| {
                    r.get(k)
                        .and_then(|c| c.get("text"))
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string()
                })
                .collect(),
        );
    }
    if tsv {
        for line in &table {
            println!("{}", line.join("\t"));
        }
        return;
    }
    let wide: Vec<usize> = (0..keys.len())
        .map(|i| table.iter().map(|row| row[i].len()).max().unwrap_or(0))
        .collect();
    for (n, line) in table.iter().enumerate() {
        let cells: Vec<String> = line
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if nums.contains(&keys[i]) {
                    format!("{:>width$}", c, width = wide[i])
                } else {
                    format!("{:<width$}", c, width = wide[i])
                }
            })
            .collect();
        println!("{}", cells.join("  ").trim_end());
        if n == 0 {
            let rule: Vec<String> = wide.iter().map(|&w| "-".repeat(w)).collect();
            println!("{}", rule.join("  "));
        }
    }
}

pub fn run(argv: &[String]) -> Result<u8, String> {
    let args = parse_args(argv)?;
    let payload: Value = match &args.data {
        Some(p) => {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {}", p.display(), e))?;
            serde_json::from_str(&text).map_err(|e| format!("{}: {}", p.display(), e))?
        }
        None => match crate::data::load_cached_roster() {
            Some(v) => v,
            None => serde_json::from_str(DATA_JSON)
                .map_err(|e| format!("embedded docs/data.json: {}", e))?,
        },
    };
    let mut roster = Roster::from_value(&payload)?;
    let vocab = roster.vocabulary_json();
    let bad = check_vocab(&args, &vocab);
    if !bad.is_empty() {
        return Err(bad.join("\n!!! "));
    }
    if args.list {
        show_list(&vocab);
        return Ok(0);
    }
    roster.apply_settings(&args.settings);
    let d = roster.query_json(&args.columns);
    if args.as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&d).unwrap_or_else(|_| "{}".into())
        );
        return Ok(0);
    }
    render_table(&d, args.as_tsv, args.limit);
    if args.as_tsv {
        return Ok(0);
    }
    let _ = std::io::stdout().flush();
    let rows_len = d
        .get("rows")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    let shown_n = match args.limit {
        Some(n) if n > 0 => n.min(rows_len),
        _ => rows_len,
    };
    let total = d.get("total").and_then(Value::as_u64).unwrap_or(0);
    let hw = d.get("hardware").unwrap_or(&Value::Null);
    let hw_desc = match hw.get("budget").and_then(Value::as_f64) {
        None => "no vram budget".to_string(),
        Some(b) => {
            let r = hw.get("reserve").and_then(Value::as_f64).unwrap_or(0.0);
            let ctx = hw.get("minCtx").and_then(Value::as_f64).unwrap_or(0.0);
            let s = hw.get("slots").and_then(Value::as_i64).unwrap_or(1);
            let slot_s = if s > 1 {
                format!(" x {} slots", s)
            } else {
                String::new()
            };
            format!(
                "{} gib less {} reserved, at {}k{}",
                fmt_g(b),
                fmt_g(r),
                (ctx / 1024.0) as i64,
                slot_s
            )
        }
    };
    eprintln!("\n{} of {} models, {}", shown_n, total, hw_desc);
    let biting: Vec<(&str, u64)> = d
        .get("filters")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let dropped = f.get("dropped")?.as_u64()?;
            if dropped == 0 {
                return None;
            }
            Some((f.get("t")?.as_str()?, dropped))
        })
        .collect();
    let wide = biting.iter().map(|(t, _)| t.len()).max().unwrap_or(0);
    for (t, dropped) in &biting {
        eprintln!(
            "  {:<width$} hides {:3} of {}",
            t,
            dropped,
            total,
            width = wide
        );
    }
    if !biting.is_empty() {
        eprintln!("  --all drops all of them");
    }
    Ok(0)
}
