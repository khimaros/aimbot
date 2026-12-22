//! what a model costs resident, shared by the generator, the groups and the
//! validator so the three cannot drift. it reads the geometry the registry
//! derives and returns gibibytes.

use crate::ladder::{self, repo_of};
use crate::py::{get, list, num, truthy};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub const GIB: f64 = (1u64 << 30) as f64;
/// f16 keys and values, llama.cpp's default: every figure is the worst case
const KV_BYTES: f64 = 2.0;
/// llama.cpp's compute buffers, an allowance rather than a measurement
pub const COMPUTE_RESERVE_GIB: f64 = 2.0;
/// the share of an entry's kv its prompt cache may keep, and llama.cpp's own cap
const PROMPT_CACHE_SHARE: f64 = 0.50;
const PROMPT_CACHE_CAP_GIB: f64 = 8.0;
/// the argument that leaves a lookup table on disk; `auto` resolves to off on an igpu
pub const LAZY_ARG: &str = "--lazy-mode on";
/// default hardware efficiency factors, matching registry/dashboard.yaml `speed:`
pub const DEFAULT_BW_EFF: f64 = 0.65;
pub const DEFAULT_FLOPS_EFF: f64 = 0.35;
const DFLASH_ACCEPT: f64 = 0.70;
const MTP_ACCEPT: f64 = 0.65;
const DRAFT_BYTES_PER_PARAM: f64 = 0.65;
const BPW_DISAGREE: f64 = 0.30;

/// what the cache costs at this context, from the model's own geometry.
///
/// latent attention caches one compressed vector per token per layer, and a
/// windowed layer holds at most its window. None where geometry or context is
/// missing, which a caller treats as unknown rather than zero.
pub fn kv_gib(facts: &Value, ctx: Option<f64>) -> Option<f64> {
    let a = get(facts, "attn");
    let ctx = ctx.filter(|c| *c != 0.0)?;
    if !truthy(a) {
        return None;
    }
    let n = |k: &str| num(get(a, k)).unwrap_or(0.0);
    let per_tok = if truthy(get(a, "latent")) {
        n("latent") * KV_BYTES
    } else {
        2.0 * n("kv_heads") * n("head_dim") * KV_BYTES
    };
    let windowed = if truthy(get(a, "window")) {
        n("other_layers") * ctx.min(n("window"))
    } else {
        0.0
    };
    Some(per_tok * (n("full_layers") * ctx + windowed) / GIB)
}

/// parallel slot count carried by an entry (defaults to 1).
pub fn item_slots(item: &Value) -> f64 {
    num(get(item, "slots")).filter(|s| *s >= 1.0).unwrap_or(1.0)
}

/// total kv cache across `slots` parallel slots, each with `ctx` tokens.
pub fn kv_gib_slots(facts: &Value, ctx: Option<f64>, slots: f64) -> Option<f64> {
    kv_gib(facts, ctx).map(|k| k * slots.max(1.0))
}

/// the `--cache-ram` an entry keeps: a share of its kv, under the ceiling and
/// under `room`, what the budget leaves it.
pub fn prompt_cache_gib(
    facts: &Value,
    ctx: Option<f64>,
    slots: f64,
    room: Option<f64>,
) -> Option<f64> {
    let kv = kv_gib_slots(facts, ctx, slots).filter(|k| *k != 0.0)?;
    let room = room.map(|r| r.max(0.0)).unwrap_or(PROMPT_CACHE_CAP_GIB);
    Some(
        (kv * PROMPT_CACHE_SHARE)
            .min(PROMPT_CACHE_CAP_GIB)
            .min(room),
    )
}

pub type Homes = BTreeMap<String, BTreeSet<String>>;

/// what the residents beside this entry occupy. one it shares a swapping
/// group with is replaced rather than added, and an exclusive entry has
/// nothing beside it at all.
pub fn companions_gib(
    served: &str,
    together: &[String],
    homes: &Homes,
    groups: &Value,
    resident: &BTreeMap<String, Option<f64>>,
) -> f64 {
    let empty = BTreeSet::new();
    let mine = homes.get(served).unwrap_or(&empty);
    if mine
        .iter()
        .any(|g| truthy(get(get(groups, g), "exclusive")))
    {
        return 0.0;
    }
    let swaps: BTreeSet<&String> = mine
        .iter()
        .filter(|g| get(get(groups, g), "swap") != &Value::Bool(false))
        .collect();
    together
        .iter()
        .filter(|m| {
            m.as_str() != served
                && !homes
                    .get(*m)
                    .unwrap_or(&empty)
                    .iter()
                    .any(|g| swaps.contains(g))
        })
        .map(|m| resident.get(m).copied().flatten().unwrap_or(0.0))
        .fold(0.0, |a, b| a + b)
}

fn sidecar_gib(repo: &str, kind: &str, sizes: &Value) -> Option<f64> {
    let mut found: Vec<(f64, &str)> = vec![];
    for (key, size) in get(sizes, repo).as_object().into_iter().flatten() {
        if key.to_lowercase().starts_with(kind) {
            found.push((num(size).unwrap_or(0.0), key));
        }
    }
    if found.is_empty() {
        return None;
    }
    let concrete: Vec<_> = found
        .iter()
        .filter(|f| f.1.contains(".gguf") || f.1.contains(':'))
        .copied()
        .collect();
    let pool = if concrete.is_empty() {
        &found
    } else {
        &concrete
    };
    pool.iter()
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)))
        .map(|f| f.0 / GIB)
}

/// what a declared drafter costs beside the weights for a specific repo (or the
/// model's primary repo when `repo` is None).
pub fn drafter_gib_for(model: &Value, repo: Option<&str>, sizes: &Value, enabled: bool) -> f64 {
    let spec = get(model, "speculative");
    let kind = get(spec, "type")
        .as_str()
        .unwrap_or("")
        .replace("draft-", "");
    if !enabled || kind.is_empty() {
        return 0.0;
    }
    if let Some(r) = repo {
        let disabled = list(get(model, "repos"))
            .iter()
            .any(|e| repo_of(e) == r && get(e, "speculative") == &Value::Bool(false));
        if disabled {
            return 0.0;
        }
    }
    let named = get(
        get(sizes, get(spec, "repo").as_str().unwrap_or("")),
        get(spec, "quant").as_str().unwrap_or(""),
    );
    if let Some(n) = num(named).filter(|n| *n != 0.0) {
        return n / GIB;
    }
    if let Some(r) = repo {
        if let Some(g) = sidecar_gib(r, &kind, sizes) {
            return g;
        }
        if kind == "mtp" {
            return 0.0;
        }
    }
    for e in list(get(model, "repos")) {
        if get(e, "speculative") == &Value::Bool(false) {
            continue;
        }
        let r = repo_of(e);
        if get(sizes, r).as_object().is_none_or(|m| m.is_empty()) {
            continue;
        }
        if let Some(g) = sidecar_gib(r, &kind, sizes) {
            return g;
        }
        if kind == "mtp" {
            return 0.0;
        }
    }
    0.0
}

/// what a declared drafter costs beside the weights, discovered from the
/// model's own repos rather than inferred from the method.
pub fn drafter_gib(model: &Value, sizes: &Value, enabled: bool) -> f64 {
    drafter_gib_for(model, None, sizes, enabled)
}

/// whether a gufo guide supports streaming routed experts from SSD.
pub fn gufo_supports_stream_experts(model: &Value) -> bool {
    list(get(get(get(model, "gufo"), "serve"), "flags"))
        .iter()
        .any(|f| f.as_str() == Some("stream-experts"))
}

/// install-id prefix of a gufo lock weight entry (`"deepseek41 weights"` -> `"deepseek41"`).
pub fn gufo_install_id(w: &Value) -> Option<&str> {
    get(w, "label")
        .as_str()
        .and_then(|s| s.split_whitespace().next())
        .filter(|s| !s.is_empty())
}

/// the gufo lock weight entry matching a resolved rung, if any.
pub fn gufo_weight_for<'a>(model: &'a Value, q: Option<&Value>) -> Option<&'a Value> {
    let g = get(model, "gufo");
    let weights = list(get(g, "weights"));
    if let Some(q) = q
        && let Some(rung) = list(get(g, "rungs"))
            .iter()
            .find(|r| get(r, "repo") == get(q, "repo") && get(r, "quant") == get(q, "quant"))
        && let Some(hit) = weights
            .iter()
            .find(|w| get(w, "repo") == get(rung, "repo") && get(w, "file") == get(rung, "file"))
    {
        return Some(hit);
    }
    weights.first()
}

/// the gufo sidecar (`dspark`, `dflash`, `dflash2`, `mtp`, `mmproj`) matching a rung.
pub fn gufo_sidecar<'a>(model: &'a Value, q: Option<&Value>, parts: &[&str]) -> Option<&'a Value> {
    let weights = list(get(get(model, "gufo"), "weights"));
    let primary = gufo_weight_for(model, q);
    let want_id = primary.and_then(gufo_install_id);
    let matches_part = |w: &&Value| {
        get(w, "part")
            .as_str()
            .is_some_and(|p| parts.iter().any(|want| p.eq_ignore_ascii_case(want)))
    };
    if let Some(id) = want_id
        && let Some(hit) = weights
            .iter()
            .find(|w| matches_part(w) && gufo_install_id(w) == Some(id))
    {
        return Some(hit);
    }
    if let Some(repo) = q.and_then(|q| get(q, "repo").as_str())
        && let Some(hit) = weights
            .iter()
            .find(|w| matches_part(w) && get(w, "repo").as_str() == Some(repo))
    {
        return Some(hit);
    }
    weights.iter().find(|w| matches_part(w))
}

/// what a gufo speculative drafter costs beside the weights, from gufo's lock sizes.
pub fn gufo_drafter_gib(model: &Value, q: Option<&Value>, enabled: bool) -> f64 {
    if !enabled {
        return 0.0;
    }
    let Some(mode) = get(get(get(model, "gufo"), "serve"), "speculative")
        .as_str()
        .filter(|s| !s.is_empty())
    else {
        return 0.0;
    };
    let parts: &[&str] = match mode {
        "dflash2" | "dflash" => &["dflash2", "dflash"],
        "dspark" => &["dspark"],
        "mtp" => &["mtp"],
        other => &[other],
    };
    gufo_sidecar(model, q, parts)
        .and_then(|w| num(get(w, "bytes")))
        .map(|b| b / GIB)
        .unwrap_or(0.0)
}

/// what a lora over the weights costs, as the page sized it.
pub fn adapter_gib(model: &Value) -> f64 {
    num(get(get(model, "adapter"), "gib")).unwrap_or(0.0)
}

/// the lookup table an entry reads off disk by the row rather than holds.
pub fn lazy_gib(item: &Value, q: &Value, tensors: &Value) -> f64 {
    let key = format!(
        "{}:{}",
        get(q, "repo").as_str().unwrap_or(""),
        get(q, "quant").as_str().unwrap_or("")
    );
    let t = get(tensors, &key);
    let lazy = truthy(get(item, "lazy"))
        || get(item, "engine").as_str() == Some("gufo")
        || list(get(item, "args"))
            .iter()
            .any(|a| a.as_str() == Some(LAZY_ARG));
    if !lazy || !truthy(get(t, "lookup")) {
        return 0.0;
    }
    let n = |k: &str| num(get(t, k)).unwrap_or(0.0);
    n("elements") * (n("bpw") - n("core_bpw") * (1.0 - n("lookup"))) / 8.0 / GIB
}

/// active parameter count in billions from model facts, matching `roster.rs`.
pub fn active_b_from_facts(facts: &Value) -> Option<f64> {
    let total = num(get(facts, "params_total_b")).filter(|v| *v > 0.0);
    let experts = num(get(facts, "experts")).unwrap_or(0.0);
    let a = num(get(facts, "params_active_b"))
        .filter(|v| *v > 0.0)
        .or(if experts > 1.0 { None } else { total })?;
    Some(match total {
        Some(t) => a.min(t),
        None => a,
    })
}

/// effective bits-per-weight for a rung pick, preferring `real_bpw` when it disagrees
/// with nominal `bpw` and falling back to file size over total params.
pub fn pick_bpw(pick: &Value, facts: &Value) -> Option<f64> {
    let rb = num(get(pick, "real_bpw")).filter(|v| *v > 0.0);
    let b = num(get(pick, "bpw")).filter(|v| *v > 0.0);
    if let (Some(rb), Some(b)) = (rb, b) {
        return Some(if (rb - b).abs() / b > BPW_DISAGREE {
            rb
        } else {
            b
        });
    }
    if let Some(v) = b.or(rb) {
        return Some(v);
    }
    let gib = num(get(pick, "gib")).filter(|v| *v > 0.0)?;
    let total = num(get(facts, "params_total_b"))
        .filter(|v| *v > 0.0)
        .or_else(|| active_b_from_facts(facts))?;
    Some(gib * GIB * 8.0 / (total * 1e9))
}

/// roofline-optimal speculative draft length in `1..=n_cap` for the selected hardware.
/// returns `n_cap` unchanged when hardware bandwidth/flops or model geometry is absent.
#[allow(clippy::too_many_arguments)]
pub fn optimal_draft_n_max(
    spec_type: &str,
    n_cap: usize,
    active_b: f64,
    bpw: f64,
    draft_gib: f64,
    bandwidth_gbs: f64,
    flops_tflops: f64,
    bw_eff: f64,
    flops_eff: f64,
) -> usize {
    if n_cap <= 1
        || active_b <= 0.0
        || bpw <= 0.0
        || bandwidth_gbs <= 0.0
        || flops_tflops <= 0.0
        || bw_eff <= 0.0
        || flops_eff <= 0.0
    {
        return n_cap;
    }
    let p_acc = if matches!(spec_type, "draft-dflash" | "draft-dflash2" | "draft-dspark") {
        DFLASH_ACCEPT
    } else {
        MTP_ACCEPT
    };
    let active_gb = active_b * bpw / 8.0;
    let draft_gb = draft_gib.max(0.0) * (GIB / 1e9);
    let draft_b = if draft_gb > 0.0 {
        (draft_gb / DRAFT_BYTES_PER_PARAM).min(active_b * 0.5)
    } else {
        0.0
    };
    let t_bw = (active_gb + draft_gb) / (bandwidth_gbs * bw_eff);
    let flops_gbs = flops_tflops * 1e3 * flops_eff;
    let (mut best_n, mut best_tps) = (1usize, 0.0_f64);
    let (mut p_pow, mut e_tok) = (1.0, 1.0);
    for n in 1..=n_cap {
        p_pow *= p_acc;
        e_tok += p_pow;
        let t_comp = 2.0 * (active_b + draft_b) * (n + 1) as f64 / flops_gbs;
        let tps = e_tok / (t_bw + t_comp);
        if tps > best_tps {
            best_tps = tps;
            best_n = n;
        }
    }
    best_n
}

/// what one selection line occupies: its weights less any lazy table, plus
/// its drafter, lora and kv cache. None where the file has no size.
pub fn entry_gib(
    model: &Value,
    item: &Value,
    sizes: &Value,
    facts: &Value,
    tensors: &Value,
) -> Option<f64> {
    let q = ladder::resolve(item, model).into_iter().next()?;
    let n = ladder::size(&q, sizes)?;
    let enabled = get(item, "speculative") != &Value::Bool(false);
    let weights = n / GIB - lazy_gib(item, &q, tensors);
    let draft = if get(item, "engine").as_str() == Some("gufo") {
        gufo_drafter_gib(model, Some(&q), enabled)
    } else {
        drafter_gib_for(model, get(&q, "repo").as_str(), sizes, enabled)
    };
    let held = weights + draft + adapter_gib(model);
    let ctx = num(get(item, "context"));
    Some(held + kv_gib_slots(facts, ctx, item_slots(item)).unwrap_or(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_windowed_layer_holds_at_most_its_window() {
        let facts = json!({"attn": {"full_layers": 8, "other_layers": 40, "window": 1024,
                                    "kv_heads": 8, "head_dim": 128}});
        let got = kv_gib(&facts, Some(262144.0)).unwrap();
        let want = 4096.0 * (8.0 * 262144.0 + 40.0 * 1024.0) / GIB;
        assert_eq!(got, want);
    }

    #[test]
    fn a_resident_in_a_swap_group_is_replaced_not_added() {
        let homes: Homes = [
            ("a", vec!["default"]),
            ("b", vec!["default"]),
            ("c", vec!["tts"]),
        ]
        .into_iter()
        .map(|(k, g)| (k.into(), g.into_iter().map(String::from).collect()))
        .collect();
        let groups = json!({"default": {"swap": true}, "tts": {"swap": true}});
        let resident = [("b", Some(10.0)), ("c", Some(2.0))]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect();
        let together = vec!["b".to_string(), "c".to_string()];
        assert_eq!(
            companions_gib("a", &together, &homes, &groups, &resident),
            2.0
        );
    }
}
