//! roster fit, kv cache, retention curves, composite scoring, filtering,
//! sorting, and column formatting -- the pure arithmetic shared by the cli
//! and the wasm dashboard.

use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub const BPW_DISAGREE: f64 = 0.25;
pub const DRAFT_ACCEPT: f64 = 0.55;
pub const FALLBACK_ENGINE: &str = "audio.cpp";
pub const SHRINK_PRIOR: f64 = 50.0;
pub const SHRINK_LAMBDA: f64 = 0.5;
pub const COVER_FLOOR: f64 = 0.20;
pub const DERIVED_PERF_KEY: &str = "derived.perf";
pub const DERIVED_EVIDENCE_KEY: &str = "derived.evidence";
pub const MIN_BRIDGES: usize = 8;
pub const UNKNOWN_TIER: &str = "unknown";
pub const PERF_PROMPT: f64 = 4096.0;
pub const PERF_GEN: f64 = 512.0;
pub const PERF_WORK_CTX: f64 = 16384.0;
pub const NVME_LOOKUP_GB: f64 = 0.002;
pub const PREFILL_RAM_BATCH: f64 = 64.0;
pub const MOE_NVME_MIN_CACHE_GIB: f64 = 4.0;
pub const MOE_NVME_MIN_CACHE_FRAC: f64 = 0.15;
pub const MOE_LRU_ZIPF: f64 = 1.5;
pub const COMP_MIN_VRAM_GIB: f64 = 2.0;
pub const COMP_MIN_VRAM_FRAC: f64 = 0.40;
pub const KLD_RETENTION_C: f64 = 3.0;
pub const KLD_RETENTION_P: f64 = 1.15;
pub const KLD_SIZE_ALPHA: f64 = 0.25;
pub const KLD_C_PRIOR_MIN: f64 = 0.8;
pub const KLD_C_PRIOR_MAX: f64 = 3.5;
pub const KLD_C_EMP_MIN: f64 = 0.6;
pub const KLD_C_EMP_MAX: f64 = 4.0;
pub const KLD_EMP_SHRINK: f64 = 2.0;
pub const KLD_REF_BPW_FLOOR: f64 = 8.0;
pub const KLD_MAX_REF_FLOOR: f64 = 0.01;
// dynamic mixed-precision protection uplift on the fitted curve (<4 bpw)
// and low-bit agentic token-inflation tax in effective perf, calibrated from
// multi-trial terminal-bench-mini / hard-3 sweeps
pub const DYNAMIC_MIX_CEIL: f64 = 4.0;
pub const DYNAMIC_MIX_BPW_MAX: f64 = 0.35;
pub const TOKEN_TAX_CEIL: f64 = 4.0;
pub const TOKEN_TAX_K: f64 = 2.5;
pub const TOKEN_TAX_MAX: f64 = 2.0;
pub const ARCH_NEFF_RATIO: f64 = 2.0;

#[derive(Clone, Debug)]
pub struct ColumnDef {
    pub k: &'static str,
    pub t: &'static str,
    pub num: bool,
    pub help: &'static str,
}

#[derive(Clone, Debug)]
pub struct ModalityDef {
    pub k: &'static str,
    pub t: &'static str,
    pub help: &'static str,
    pub about: &'static [&'static str],
}

#[derive(Clone, Debug)]
pub struct FlagDef {
    pub k: &'static str,
    pub t: &'static str,
    pub help: &'static str,
}

pub const COLUMNS: &[ColumnDef] = &[
    ColumnDef {
        k: "rank",
        t: "#",
        num: true,
        help: "rank under the current weights. it renumbers when you change them",
    },
    ColumnDef {
        k: "short",
        t: "model",
        num: false,
        help: "the registry's name for it, and who publishes it",
    },
    ColumnDef {
        k: "score",
        t: "quality",
        num: true,
        help: "weighted mean of benchmark percentiles (requires at least 20% weight coverage)",
    },
    ColumnDef {
        k: "evidence",
        t: "evidence",
        num: true,
        help: "share of active benchmark weight measured for this model (under 20%, quality is hidden)",
    },
    ColumnDef {
        k: "kind",
        t: "kind",
        num: false,
        help: "what the registry classifies it as: text, speech, image, video, decision or a crispasr pipeline kind",
    },
    ColumnDef {
        k: "params",
        t: "params",
        num: true,
        help: "total parameters, counted from the weights that ship. a * means the vendor advertises a different number; hover for both",
    },
    ColumnDef {
        k: "active",
        t: "active",
        num: true,
        help: "parameters used per token. taken from the name a vendor encodes it in (-A3B), or artificial analysis where it has one. a dense model uses all of them, so it repeats the total",
    },
    ColumnDef {
        k: "experts",
        t: "experts",
        num: true,
        help: "active experts routed per token out of total experts",
    },
    ColumnDef {
        k: "ctx",
        t: "train ctx",
        num: true,
        help: "trained context length before RoPE or YaRN scaling",
    },
    ColumnDef {
        k: "extctx",
        t: "ext ctx",
        num: true,
        help: "maximum context length with RoPE or YaRN scaling (what llama.cpp reads from the GGUF)",
    },
    ColumnDef {
        k: "fitctx",
        t: "fits ctx",
        num: true,
        help: "longest f16 kv context that fits beside resident weights and reserve, capped at native context",
    },
    ColumnDef {
        k: "quant",
        t: "quant",
        num: false,
        help: "best fitting quant and publisher for the current hardware and runtime range",
    },
    ColumnDef {
        k: "size",
        t: "gib",
        num: true,
        help: "resident weight size in gib before kv cache (-l excludes lazy lookup table, -lru excludes nvme MoE experts, +d includes drafter, +ram shows system ram spill)",
    },
    ColumnDef {
        k: "kv",
        t: "kv gib",
        num: true,
        help: "f16 kv cache size in gib at the configured context length",
    },
    ColumnDef {
        k: "keeps",
        t: "keeps",
        num: true,
        help: "estimated fraction of full-precision quality retained at the selected quant",
    },
    ColumnDef {
        k: "bpw",
        t: "bpw",
        num: true,
        help: "average bits per weight of the selected quant file",
    },
    ColumnDef {
        k: "perf",
        t: "perf",
        num: true,
        help: "effective turn throughput (~t/s for a 4k prompt + 512 reply at working context) combining prefill, kv-aware decode, drafting, and vram/ram/nvme offloading",
    },
    ColumnDef {
        k: "tg",
        t: "tg t/s",
        num: true,
        help: "estimated decode speed in tokens/sec from bandwidth, active weights, and speculative yield (second figure at full context)",
    },
    ColumnDef {
        k: "pp",
        t: "pp t/s",
        num: true,
        help: "estimated prefill speed in tokens/sec from compute and active parameters",
    },
    ColumnDef {
        k: "scicode",
        t: "aa4 scicode",
        num: true,
        help: "scicode pass rate on artificial analysis' harness, from the v4 board. intelligence index v5 dropped it, so it carries less weight than frontiercode",
    },
    ColumnDef {
        k: "tbench",
        t: "aa4 tbench",
        num: true,
        help: "terminal-bench 2.1 pass rate: tool use and multi-step terminal work, from the v4 board. it carries less weight than terminal-bench 4.0 on v5",
    },
    ColumnDef {
        k: "gbench",
        t: "gbench",
        num: true,
        help: "gbench agentic coding score. models play generated games, so there is no problem set to train against",
    },
    ColumnDef {
        k: "swe",
        t: "swe-reb",
        num: true,
        help: "swe-rebench resolved rate, on pull requests merged after the model shipped",
    },
    ColumnDef {
        k: "arena",
        t: "arena",
        num: true,
        help: "style-controlled LMArena human-preference Elo",
    },
    ColumnDef {
        k: "community",
        t: "community",
        num: true,
        help: "mentions on r/LocalLLaMA, and how many of the opinionated ones were positive",
    },
    ColumnDef {
        k: "langs",
        t: "best langs",
        num: false,
        help: "the languages gbench scored it highest on",
    },
    ColumnDef {
        k: "bestfor",
        t: "best for",
        num: false,
        help: "the uses where it lands in the top third of the models measured on them",
    },
    ColumnDef {
        k: "think",
        t: "thinking",
        num: false,
        help: "the thinking levels its chat template takes, with the default in bold",
    },
    ColumnDef {
        k: "infill",
        t: "infill",
        num: false,
        help: "fill-in-the-middle code completion support: native (fim-trained) or tokens (tokenizer tokens only)",
    },
    ColumnDef {
        k: "profiles",
        t: "profiles",
        num: false,
        help: "the sampling profiles the registry defines for it",
    },
    ColumnDef {
        k: "spec",
        t: "draft",
        num: false,
        help: "the speculative decoding method it supports, if any",
    },
    ColumnDef {
        k: "license",
        t: "license",
        num: false,
        help: "declared licence and classification tier (permissive, restricted, or unknown)",
    },
    ColumnDef {
        k: "downloads",
        t: "downloads",
        num: true,
        help: "huggingface downloads last month. adoption, not quality",
    },
    ColumnDef {
        k: "repo",
        t: "repo",
        num: false,
        help: "the huggingface repo. every join in this registry is keyed on it",
    },
    ColumnDef {
        k: "updated",
        t: "updated",
        num: false,
        help: "most recent update across model weights, GGUF repos, and written assessment",
    },
];

pub const MODALITIES: &[ModalityDef] = &[
    ModalityDef {
        k: "text",
        t: "language models",
        help: "chat and completion language models",
        about: &["text"],
    },
    ModalityDef {
        k: "any2t",
        t: "any to text",
        help: "all models that emit text (language models plus transcribers)",
        about: &["text", "transcribes"],
    },
    ModalityDef {
        k: "t2t",
        t: "text to text",
        help: "text in, text out, and nothing else in",
        about: &["text"],
    },
    ModalityDef {
        k: "v2t",
        t: "vision to text",
        help: "takes images in, according to its own config",
        about: &["text"],
    },
    ModalityDef {
        k: "a2t",
        t: "audio to text",
        help: "transcription: audio in, text out, whether that is all it does or one of several things",
        about: &["transcribes"],
    },
    ModalityDef {
        k: "t2a",
        t: "text to audio",
        help: "speech synthesis",
        about: &["synthesizes"],
    },
    ModalityDef {
        k: "t2i",
        t: "text to image",
        help: "image generation",
        about: &["draws"],
    },
    ModalityDef {
        k: "t2v",
        t: "text to video",
        help: "video generation models run on stable-diffusion.cpp",
        about: &["animates"],
    },
    ModalityDef {
        k: "t2e",
        t: "text to embeddings",
        help: "embedding models",
        about: &[],
    },
    ModalityDef {
        k: "decision",
        t: "decisions",
        help: "typed decision models emitting option probabilities in one pass (scored on JevBench and AA Decision)",
        about: &["decides"],
    },
    ModalityDef {
        k: "diar",
        t: "diarization",
        help: "diarization weights loaded via --diarize alongside or instead of an ASR pipeline",
        about: &["diarizes"],
    },
    ModalityDef {
        k: "post",
        t: "transcript post",
        help: "punctuation and language ID applied after transcription (loaded via crispasr flags)",
        about: &[],
    },
    ModalityDef {
        k: "mt",
        t: "translation",
        help: "transcript translation models loaded by crispasr",
        about: &[],
    },
    ModalityDef {
        k: "sound",
        t: "music & effects",
        help: "music and sound-effect generation models (audio.cpp --family)",
        about: &[],
    },
    ModalityDef {
        k: "audio",
        t: "audio to audio",
        help: "audio-to-audio models: separation, enhancement, voice conversion, codecs (audio.cpp)",
        about: &[],
    },
    ModalityDef {
        k: "detect",
        t: "audio analysis",
        help: "audio analysis models: VAD, wake words, end-of-turn, tagging, alignment (audio.cpp)",
        about: &[],
    },
];

pub const FLAGS: &[FlagDef] = &[
    FlagDef {
        k: "draft",
        t: "speculative",
        help: "the registry records a speculative decoding method for it",
    },
    FlagDef {
        k: "think",
        t: "thinking knob",
        help: "its chat template reads a thinking control",
    },
    FlagDef {
        k: "fim",
        t: "infill (fim)",
        help: "trained for fill-in-the-middle code completion (/infill)",
    },
    FlagDef {
        k: "clone",
        t: "voice cloning",
        help: "supports zero-shot or reference-clip voice cloning",
    },
    FlagDef {
        k: "design",
        t: "voice design",
        help: "supports generating a voice from a text description",
    },
    FlagDef {
        k: "stream",
        t: "streaming",
        help: "supports real-time streaming audio input or output",
    },
    FlagDef {
        k: "fits",
        t: "fits vram",
        help: "hide models with no quant that fits available memory",
    },
];

pub const MOD_RENAMED: &[(&str, &str)] = &[("decide", "decision")];

#[derive(Clone, Debug)]
pub struct Rung {
    pub repo: String,
    pub quant: String,
    pub file: String,
    pub gib: Option<f64>,
    pub lookup_gib: Option<f64>,
    pub bpw: Option<f64>,
    pub real_bpw: Option<f64>,
    pub core_bpw: Option<f64>,
    pub lookup: Option<f64>,
    pub dynamic_mix: bool,
    pub native_lossless: bool,
    pub has_mmproj: bool,
    pub native_readout: bool,
    pub rt_tier: u8,
    pub rt_tag: Option<String>,
    pub speculative: Option<bool>,
    pub draft_gib: f64,
    pub crispasr_backend: Option<String>,
    pub engines_only: Option<Vec<String>>,
    pub engines_not: Vec<String>,
    pub measured_facets: BTreeMap<String, f64>,
}

#[derive(Clone, Debug)]
pub struct AttnGeom {
    pub full_layers: f64,
    pub other_layers: f64,
    pub kv_heads: f64,
    pub head_dim: f64,
    pub latent: f64,
    pub window: f64,
}

#[derive(Clone, Debug)]
pub struct FacetEntry {
    pub value: f64,
    pub pct: Option<f64>,
    pub cohort_from: Option<String>,
    pub mentions: Option<i64>,
    pub approval: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct Model {
    pub idx: usize,
    pub repo: String,
    pub short: String,
    pub publisher: String,
    pub kind: String,
    pub native_low_bpw: bool,
    pub has_decides: bool,
    pub has_components: bool,
    pub arch: Option<String>,
    pub updated: Option<String>,
    pub params_total_b: Option<f64>,
    pub params_active_b: Option<f64>,
    pub advertised_total_b: Option<f64>,
    pub advertised_active_b: Option<f64>,
    pub experts: Option<i64>,
    pub experts_active: Option<i64>,
    pub layers: Option<i64>,
    pub moe_layers: Option<i64>,
    pub hidden: Option<f64>,
    pub routed_frac: Option<f64>,
    pub context_native: Option<f64>,
    pub context_trained: Option<f64>,
    pub attn: Option<AttnGeom>,
    pub mod_in: Vec<String>,
    pub mod_out: Vec<String>,
    pub engines: Vec<String>,
    pub model_crispasr_backend: bool,
    pub gufo_rungs: Vec<(String, String)>,
    pub repo_order: Vec<String>,
    pub choices: Vec<Rung>,
    pub spec_type: String,
    pub spec_n_max: Option<usize>,
    pub draft_gib: f64,
    pub fit_curve: Option<Vec<(f64, f64)>>,
    pub n_eff: Option<f64>,
    pub facets: BTreeMap<String, FacetEntry>,
    pub languages: Vec<String>,
    pub best_for: Vec<String>,
    pub think_knob: bool,
    pub think_kind: String,
    pub think_accepts: Vec<String>,
    pub think_has_default: bool,
    pub infill_trained: bool,
    pub infill_status: String,
    pub speech_features: Vec<String>,
    pub profiles: Vec<String>,
    pub license_id: Option<String>,
    pub license_tier: String,
    pub downloads: Option<i64>,
    pub haystack: String,
}

#[derive(Clone, Debug)]
struct RawKldEntry {
    src_idx: usize,
    quant_repo: String,
    superseded: HashSet<String>,
    points: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
struct MeasuredCurve {
    src_idx: usize,
    quant_repo: String,
    discounts: bool,
    is_openevals_score: bool,
    superseded: HashSet<String>,
    points: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
struct ArchDonor {
    priority: u8,
    donor_kind: &'static str,
    donor_repo: String,
    src_idx: usize,
    n_eff: f64,
    points: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
struct RetParams {
    b0: f64,
    c: f64,
    alpha: f64,
    p: f64,
}

#[derive(Clone, Debug)]
struct PresetDef {
    k: String,
    t: String,
    base: bool,
    drop_prefixes: Vec<String>,
    weights: BTreeMap<String, f64>,
}

#[derive(Clone, Debug)]
struct LicenseTier {
    k: String,
    t: String,
    help: String,
}

#[derive(Clone, Debug)]
struct RuntimeDef {
    k: String,
    gguf: bool,
    offload: Vec<String>,
}

#[derive(Clone, Debug)]
struct Bridge {
    old: Vec<f64>,
    now: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct ScoreResult {
    pub value: Option<f64>,
    pub have: usize,
    pub want: usize,
    pub cover: f64,
    pub provisional: bool,
    pub board: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Placement {
    pub fits: bool,
    pub tier: &'static str,
    pub vram_gib: f64,
    pub ram_gib: f64,
    pub nvme_gib: f64,
    pub exps_ram_frac: f64,
    pub exps_nvme_gib: f64,
    pub exps_nvme_frac: f64,
    pub layers_ram_frac: f64,
    pub n_cpu_moe: i64,
    pub cpu_moe: bool,
    pub ngl: Option<i64>,
    pub cpu_offload_gb: i64,
    pub offload_to_cpu: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PlacementOpts {
    pub engine: Option<String>,
    pub offload: Option<Vec<String>>,
    pub lazy: Option<bool>,
    pub fit_mode: Option<String>,
    pub sram: Option<f64>,
    pub ctx: Option<f64>,
}

impl PlacementOpts {
    pub fn from_value(v: &Value) -> Option<Self> {
        let obj = v.as_object()?;
        Some(Self {
            engine: obj
                .get("engine")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(String::from),
            offload: obj
                .get("offload")
                .filter(|x| !x.is_null())
                .map(|x| str_list(Some(x))),
            lazy: obj.get("lazy").and_then(Value::as_bool),
            fit_mode: obj.get("fitMode").and_then(Value::as_str).map(String::from),
            sram: obj.get("sram").and_then(Value::as_f64),
            ctx: obj.get("ctx").and_then(Value::as_f64),
        })
    }
}

#[derive(Clone, Debug)]
pub struct PerfEstimate {
    pub tps: f64,
    pub ttft: f64,
    pub gen_sec: f64,
    pub tg_work: Option<f64>,
    pub pp_prompt: Option<f64>,
    pub prompt_tok: f64,
    pub work_ctx: f64,
    pub token_tax: f64,
    pub tier: &'static str,
}

#[derive(Clone, Debug)]
pub struct TgEstimate {
    pub empty: f64,
    pub full: f64,
    pub draft: f64,
    pub tier: &'static str,
}

#[derive(Clone, Debug)]
pub struct RankedRow {
    pub model_idx: usize,
    pub expanded_quant: Option<Rung>,
    pub rank: usize,
    pub score: ScoreResult,
}

#[derive(Clone, Debug)]
pub struct FilterCount {
    pub k: String,
    pub t: String,
    pub dropped: usize,
}

#[derive(Clone, Debug)]
struct HwPresetDef {
    k: String,
    label: String,
    budget: Option<f64>,
    reserve: Option<f64>,
    sram: Option<f64>,
    bandwidth: Option<f64>,
    sram_bw: Option<f64>,
    nvme_bw: Option<f64>,
    flops: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct QuerySettings {
    pub hardware: Option<String>,
    pub ram: Option<f64>,
    pub reserve: Option<f64>,
    pub sram: Option<f64>,
    pub fit_mode: Option<String>,
    pub offload: Option<Vec<String>>,
    pub ctx: Option<f64>,
    pub slots: Option<f64>,
    pub cap: Option<String>,
    pub floor: Option<String>,
    pub bandwidth: Option<f64>,
    pub sram_bw: Option<f64>,
    pub nvme_bw: Option<f64>,
    pub flops: Option<f64>,
    pub raw: Option<bool>,
    pub lazy: Option<bool>,
    pub ladder: Option<bool>,
    pub best_perf: Option<bool>,
    pub all: bool,
    pub modalities: Vec<String>,
    pub flags: Vec<String>,
    pub engines: Vec<String>,
    pub licenses: Vec<String>,
    pub publishers: Vec<String>,
    pub min_params: Option<f64>,
    pub max_params: Option<f64>,
    pub grep: Option<String>,
    pub weights: Option<String>,
    pub weight_overrides: Vec<(String, f64)>,
    pub sort: Option<String>,
    pub asc: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct Roster {
    pub models: Vec<Model>,
    repo_idx: HashMap<String, usize>,
    base_weights: BTreeMap<String, f64>,
    pub weights: BTreeMap<String, f64>,
    caps: Vec<(String, f64)>,
    floors: Vec<(String, f64)>,
    presets: Vec<PresetDef>,
    hw_presets: Vec<HwPresetDef>,
    trusted_publishers: HashSet<String>,
    runtimes: Vec<RuntimeDef>,
    licenses: Vec<LicenseTier>,
    successors: Vec<(String, String)>,
    board_needs: HashMap<String, String>,
    scaled_set: HashSet<String>,
    code_set: HashSet<String>,
    sensitivity: HashMap<String, f64>,
    scale_map: HashMap<String, String>,
    ret_params: Option<RetParams>,
    fitted_points: Vec<(f64, f64)>,
    measured: HashMap<String, Vec<MeasuredCurve>>,
    kld_curves: HashMap<String, Vec<MeasuredCurve>>,
    arch_donors: HashMap<(String, String), Vec<ArchDonor>>,
    kind_facets: HashMap<String, HashSet<String>>,

    // hardware + speed config
    pub budget: Option<f64>,
    pub reserve: f64,
    pub sram: f64,
    pub fit_mode: String,
    pub offload: Vec<String>,
    pub min_ctx: f64,
    pub slots: f64,
    pub cap: String,
    pub floor: String,
    pub bandwidth: f64,
    pub sram_bw: f64,
    pub nvme_bw: f64,
    pub flops: f64,
    bw_efficiency: f64,
    sram_efficiency: f64,
    nvme_efficiency: f64,
    flops_efficiency: f64,
    kv_bytes: f64,
    pub effective: bool,
    pub lazy: bool,
    pub all_quants: bool,
    pub best_perf: bool,

    // filters + view state (insertion-ordered vecs match js Set order)
    pub q: String,
    pub pubs: Vec<String>,
    pub mods: Vec<String>,
    pub flags: Vec<String>,
    pub engines: Vec<String>,
    pub filter_licenses: Vec<String>,
    pub min_params: Option<f64>,
    pub max_params: Option<f64>,
    pub sort_k: String,
    pub sort_dir: i32,
    pub order: Vec<String>,
    pub hidden: HashSet<String>,

    // caches invalidated on state mutation
    ret_cache: Vec<Option<f64>>,
    pct_cache: HashMap<String, Vec<f64>>,
    pct_cache_ready: bool,
    perf_pct_cache: HashMap<String, Vec<f64>>,
    perf_pct_ready: bool,
    bridge_cache: HashMap<String, Option<Bridge>>,
    score_cache: Vec<Option<ScoreResult>>,
}

/// js-compatible `Math.round`: half toward +infinity.
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// js-compatible `toFixed(d)` formatting (exact binary float, half away from zero).
pub fn fmt_num(v: f64, d: usize) -> String {
    if !v.is_finite() {
        return format!("{}", v);
    }
    let neg = v < 0.0;
    let expanded = format!("{:.*}", d + 20, v.abs());
    let dot = expanded.find('.').unwrap_or(expanded.len());
    let mut digits: Vec<u8> = expanded[..dot]
        .bytes()
        .chain(expanded[dot + 1..dot + 1 + d].bytes())
        .collect();
    let round_up = expanded.as_bytes()[dot + 1 + d] >= b'5';
    if round_up {
        let mut carry = true;
        for b in digits.iter_mut().rev() {
            if carry {
                if *b == b'9' {
                    *b = b'0';
                } else {
                    *b += 1;
                    carry = false;
                }
            }
        }
        if carry {
            digits.insert(0, b'1');
        }
    }
    let all_zero = digits.iter().all(|&b| b == b'0');
    let int_len = digits.len() - d;
    let mut out = String::with_capacity(digits.len() + 2);
    if neg && !all_zero {
        out.push('-');
    }
    for &b in &digits[..int_len] {
        out.push(b as char);
    }
    if d > 0 {
        out.push('.');
        for &b in &digits[int_len..] {
            out.push(b as char);
        }
    }
    out
}

fn fmt_round1(v: f64) -> String {
    let r = js_round(v * 10.0) / 10.0;
    if (r - r.trunc()).abs() < 1e-9 {
        format!("{}", r as i64)
    } else {
        format!("{:.1}", r)
    }
}

fn fmt_ctx(v: Option<f64>) -> String {
    match v {
        None | Some(0.0) => String::new(),
        Some(n) if n >= 1000.0 => format!("{}k", js_round(n / 1024.0) as i64),
        Some(n) => format!("{}", n as i64),
    }
}

fn fmt_pct(v: f64) -> String {
    format!("{}%", js_round(v * 100.0) as i64)
}

fn fmt_tps(v: f64) -> String {
    if v >= 100.0 {
        format!("{}", js_round(v) as i64)
    } else {
        fmt_num(v, 1)
    }
}

fn fmt_comma(n: i64) -> String {
    let neg = n < 0;
    let s = n.unsigned_abs().to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if neg { format!("-{}", out) } else { out }
}

fn prose_text(v: Option<&Value>) -> String {
    let Some(v) = v else {
        return String::new();
    };
    if v.is_null() {
        return String::new();
    }
    let items: Vec<&Value> = match v {
        Value::Array(a) => a.iter().collect(),
        other => vec![other],
    };
    let mut out = String::new();
    for p in items {
        if let Some(s) = p.as_str() {
            out.push_str(s);
        } else if let Some(s) = p.get("shown").and_then(Value::as_str) {
            out.push_str(s);
        }
    }
    out
}

fn str_list(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(String::from)
        .collect()
}

fn dedup_vec(items: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out = Vec::new();
    for s in items {
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

fn points_list(v: Option<&Value>) -> Vec<(f64, f64)> {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let a = p.as_array()?;
            Some((a.first()?.as_f64()?, a.get(1)?.as_f64()?))
        })
        .collect()
}

fn monotone(pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    struct Block {
        xs: Vec<f64>,
        sum: f64,
        n: usize,
    }
    let mut blocks: Vec<Block> = Vec::new();
    for &(x, y) in pts {
        blocks.push(Block {
            xs: vec![x],
            sum: y,
            n: 1,
        });
        while blocks.len() > 1 {
            let len = blocks.len();
            let prev_avg = blocks[len - 2].sum / blocks[len - 2].n as f64;
            let last_avg = blocks[len - 1].sum / blocks[len - 1].n as f64;
            if prev_avg > last_avg {
                let b = blocks.pop().unwrap();
                let a = blocks.last_mut().unwrap();
                a.xs.extend(b.xs);
                a.sum += b.sum;
                a.n += b.n;
            } else {
                break;
            }
        }
    }
    blocks
        .into_iter()
        .flat_map(|b| {
            let avg = b.sum / b.n as f64;
            b.xs.into_iter().map(move |x| (x, avg))
        })
        .collect()
}

fn interpolate(c: &[(f64, f64)], bpw: f64) -> f64 {
    if c.is_empty() {
        return 1.0;
    }
    if bpw <= c[0].0 {
        return c[0].1;
    }
    for w in c.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        if bpw >= x0 && bpw <= x1 {
            return y0 + (y1 - y0) * (bpw - x0) / (x1 - x0);
        }
    }
    1.0
}

fn spread_ties(xs: &[f64]) -> Vec<f64> {
    let mut out = xs.to_vec();
    let mut i = 0;
    while i < xs.len() {
        let mut j = i;
        while j + 1 < xs.len() && xs[j + 1] == xs[i] {
            j += 1;
        }
        if j > i {
            let v = xs[i];
            let prev = if i > 0 { xs[i - 1] } else { 0.0 };
            let next_up = if j + 1 < xs.len() { xs[j + 1] } else { 100.0 };
            let half = (v - prev).min(next_up - v);
            for (k, slot) in out.iter_mut().enumerate().take(j + 1).skip(i) {
                *slot = (v - half) + 2.0 * half * (k - i) as f64 / (j - i) as f64;
            }
        }
        i = j + 1;
    }
    out
}

/// case-insensitive collation approximating js `en-US` `localeCompare`.
fn locale_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let mut ai = a.chars();
    let mut bi = b.chars();
    let mut tie = std::cmp::Ordering::Equal;
    loop {
        match (ai.next(), bi.next()) {
            (None, None) => return tie,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(ac), Some(bc)) => {
                let al = ac.to_ascii_lowercase();
                let bl = bc.to_ascii_lowercase();
                if al != bl {
                    return al.cmp(&bl);
                }
                if tie == std::cmp::Ordering::Equal && ac != bc {
                    // in en-US locale, lowercase sorts before uppercase
                    tie = if ac.is_ascii_lowercase() && bc.is_ascii_uppercase() {
                        std::cmp::Ordering::Less
                    } else if ac.is_ascii_uppercase() && bc.is_ascii_lowercase() {
                        std::cmp::Ordering::Greater
                    } else {
                        ac.cmp(&bc)
                    };
                }
            }
        }
    }
}

fn tag_bits(tag: &str) -> Option<f64> {
    let up = tag.to_ascii_uppercase();
    let s = up
        .strip_prefix("UD-")
        .or_else(|| up.strip_prefix("AD-"))
        .unwrap_or(&up);
    let rest = if let Some(r) = s.strip_prefix("BF").or_else(|| s.strip_prefix('F')) {
        r
    } else {
        s.strip_prefix("IQ").or_else(|| s.strip_prefix('Q'))?
    };
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<f64>().ok()
    }
}

pub fn rung_bpw(c: &Rung) -> Option<f64> {
    match (c.real_bpw, c.bpw) {
        (Some(rb), Some(b)) if rb != 0.0 && b != 0.0 && (rb - b).abs() / b > BPW_DISAGREE => {
            Some(rb)
        }
        (_, b) => b,
    }
}

fn runtime_tier(rung_rt: Option<&Value>, model_rt: Option<&Value>, has_fork_type: bool) -> u8 {
    if has_fork_type {
        return 0;
    }
    let rt = rung_rt
        .filter(|v| v.is_object())
        .or_else(|| model_rt.filter(|v| v.is_object()));
    let Some(rt) = rt else {
        return 4;
    };
    if rt.get("mainline").and_then(Value::as_bool) != Some(false) {
        return 4;
    }
    let fork = rt.get("fork").and_then(Value::as_str).unwrap_or("");
    let patch = rt.get("patch").and_then(Value::as_str).unwrap_or("");
    let tracking = rt.get("tracking").and_then(Value::as_str).unwrap_or("");
    if fork.is_empty()
        && patch.is_empty()
        && tracking.contains("github.com/ggml-org/llama.cpp/pull/")
    {
        let st = rt.get("pr_state").and_then(Value::as_str).unwrap_or("");
        if st == "closed" {
            return 0;
        }
        let maint = rt
            .get("pr_maintainer")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let draft = rt.get("pr_draft").and_then(Value::as_bool).unwrap_or(false);
        if st == "merged" || (maint && !draft) {
            return 3;
        }
        return 2;
    }
    if fork == "https://github.com/unslothai/llama.cpp" {
        return 1;
    }
    0
}

fn runtime_tag(
    rung_rt: Option<&Value>,
    model_rt: Option<&Value>,
    has_fork_type: bool,
) -> Option<String> {
    if has_fork_type {
        return Some("fork".into());
    }
    let rt = rung_rt
        .filter(|v| v.is_object())
        .or_else(|| model_rt.filter(|v| v.is_object()))?;
    if rt.get("mainline").and_then(Value::as_bool) != Some(false) {
        return None;
    }
    let fork = rt.get("fork").and_then(Value::as_str).unwrap_or("");
    if fork == "https://github.com/unslothai/llama.cpp" {
        return Some("unsloth".into());
    }
    if !fork.is_empty() {
        return Some("fork".into());
    }
    if !rt
        .get("patch")
        .and_then(Value::as_str)
        .unwrap_or("")
        .is_empty()
    {
        return Some("patch".into());
    }
    if let Some(pr) = rt
        .get("tracking")
        .and_then(Value::as_str)
        .and_then(crate::engine::parse_upstream_pr)
    {
        if rt.get("pr_state").and_then(Value::as_str) == Some("merged") {
            return Some("master".into());
        }
        return Some(format!("pr#{}", pr));
    }
    Some("non-mainline".into())
}

fn parse_model(idx: usize, v: &Value) -> Model {
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let facts = v.get("facts").unwrap_or(&Value::Null);
    let params = v.get("params").unwrap_or(&Value::Null);
    let card = v.get("card").unwrap_or(&Value::Null);
    let hub = card.get("hub").unwrap_or(&Value::Null);
    let derived = v.get("derived").unwrap_or(&Value::Null);
    let spec = v.get("speculative").unwrap_or(&Value::Null);
    let think = v.get("thinking").unwrap_or(&Value::Null);
    let lic = v.get("license").unwrap_or(&Value::Null);
    let mods = v.get("modalities").unwrap_or(&Value::Null);

    let attn = facts
        .get("attn")
        .and_then(Value::as_object)
        .map(|a| AttnGeom {
            full_layers: a.get("full_layers").and_then(Value::as_f64).unwrap_or(0.0),
            other_layers: a.get("other_layers").and_then(Value::as_f64).unwrap_or(0.0),
            kv_heads: a.get("kv_heads").and_then(Value::as_f64).unwrap_or(0.0),
            head_dim: a.get("head_dim").and_then(Value::as_f64).unwrap_or(0.0),
            latent: a.get("latent").and_then(Value::as_f64).unwrap_or(0.0),
            window: a.get("window").and_then(Value::as_f64).unwrap_or(0.0),
        });

    let mut repo_order = Vec::new();
    let mut choices = Vec::new();
    let mut seen_keys = HashSet::new();
    for r in v
        .get("repos")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let rrepo = r
            .get("repo")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        repo_order.push(rrepo.clone());
        let r_spec = r.get("speculative").and_then(Value::as_bool);
        let model_draft_gib = spec
            .get("draft")
            .and_then(|d| d.get("gib"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let r_draft_gib = if r_spec == Some(false) {
            0.0
        } else if let Some(rd) = r.get("draft") {
            rd.get("gib").and_then(Value::as_f64).unwrap_or(0.0)
        } else {
            model_draft_gib
        };
        let r_mmproj = r.get("mmproj").and_then(Value::as_bool).unwrap_or(false);
        let r_native_readout = r
            .get("readout")
            .and_then(|ro| ro.get("kind"))
            .and_then(Value::as_str)
            == Some("native");
        let r_crisp = r
            .get("crispasr")
            .and_then(|c| c.get("backend"))
            .and_then(Value::as_str)
            .map(String::from);
        let r_only = r.get("engines_only").and_then(Value::as_array).map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect::<Vec<_>>()
        });
        let r_not = str_list(r.get("engines_not"));
        for a in r
            .get("available")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let quant = a
                .get("quant")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let key = format!("{}:{}", rrepo, quant);
            if !seen_keys.insert(key) {
                continue;
            }
            let file = a
                .get("file")
                .and_then(Value::as_str)
                .filter(|x| !x.is_empty())
                .map(String::from)
                .unwrap_or_else(|| quant.clone());
            let a_only = a.get("engines_only").and_then(Value::as_array).map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect::<Vec<_>>()
            });
            let mut engines_not = r_not.clone();
            engines_not.extend(str_list(a.get("engines_not")));
            choices.push(Rung {
                repo: rrepo.clone(),
                quant,
                file,
                gib: a.get("gib").and_then(Value::as_f64),
                lookup_gib: a.get("lookup_gib").and_then(Value::as_f64),
                bpw: a.get("bpw").and_then(Value::as_f64),
                real_bpw: a.get("real_bpw").and_then(Value::as_f64),
                core_bpw: a.get("core_bpw").and_then(Value::as_f64),
                lookup: a.get("lookup").and_then(Value::as_f64),
                dynamic_mix: is_dynamic_protected(
                    a.get("types"),
                    a.get("lookup").and_then(Value::as_f64),
                ),
                native_lossless: a
                    .get("native_lossless")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                has_mmproj: r_mmproj,
                native_readout: r_native_readout,
                rt_tier: runtime_tier(
                    a.get("runtime"),
                    v.get("runtime"),
                    a.get("fork_type")
                        .and_then(Value::as_str)
                        .is_some_and(|s| !s.is_empty()),
                ),
                rt_tag: runtime_tag(
                    a.get("runtime"),
                    v.get("runtime"),
                    a.get("fork_type")
                        .and_then(Value::as_str)
                        .is_some_and(|s| !s.is_empty()),
                ),
                speculative: r_spec,
                draft_gib: if let Some(ad) = a.get("draft") {
                    ad.get("gib").and_then(Value::as_f64).unwrap_or(0.0)
                } else {
                    r_draft_gib
                },
                crispasr_backend: r_crisp.clone(),
                engines_only: a_only.or_else(|| r_only.clone()),
                engines_not,
                measured_facets: a
                    .get("measured_facets")
                    .and_then(Value::as_object)
                    .into_iter()
                    .flatten()
                    .filter_map(|(k, v)| Some((k.clone(), v.as_f64()?)))
                    .collect(),
            });
        }
    }

    let gufo_rungs = v
        .get("gufo")
        .and_then(|g| g.get("rungs"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|r| {
            Some((
                r.get("repo")?.as_str()?.to_string(),
                r.get("quant")?.as_str()?.to_string(),
            ))
        })
        .collect();

    let mut facets = BTreeMap::new();
    for (k, fv) in v
        .get("facets")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        let Some(val) = fv.get("value").and_then(Value::as_f64) else {
            continue;
        };
        facets.insert(
            k.clone(),
            FacetEntry {
                value: val,
                pct: fv.get("pct").and_then(Value::as_f64),
                cohort_from: fv
                    .get("cohort_from")
                    .and_then(Value::as_str)
                    .map(String::from),
                mentions: fv.get("mentions").and_then(Value::as_i64),
                approval: fv.get("approval").and_then(Value::as_i64),
            },
        );
    }

    let languages = v
        .get("languages")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|l| l.get("lang").and_then(Value::as_str).map(String::from))
        .collect();
    let best_for = str_list(derived.get("best_for"));
    let profiles: Vec<String> = v
        .get("sampling")
        .and_then(Value::as_object)
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    let infill = v.get("infill").unwrap_or(&Value::Null);
    let tuned_fim = v
        .get("sampling")
        .and_then(Value::as_object)
        .is_some_and(|o| {
            o.values().any(|p| {
                p.get("tuned")
                    .and_then(Value::as_array)
                    .is_some_and(|a| a.iter().any(|x| x.as_str() == Some("fim")))
            })
        });
    let infill_trained = infill
        .get("trained")
        .and_then(Value::as_bool)
        .unwrap_or(tuned_fim);
    let infill_status = infill
        .get("status")
        .and_then(Value::as_str)
        .map(String::from)
        .unwrap_or_else(|| {
            if infill_trained {
                "native".to_string()
            } else {
                String::new()
            }
        });
    let tasks_str = v
        .get("tasks")
        .and_then(Value::as_object)
        .map(|o| o.keys().cloned().collect::<Vec<_>>().join(" "))
        .unwrap_or_default();
    let speech_features = str_list(v.get("speech_features"));
    let has_sf = |k: &str| speech_features.iter().any(|x| x == k);
    let hay_parts = [
        s("repo"),
        s("short"),
        s("match"),
        facts
            .get("arch")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        facts
            .get("model_type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        prose_text(v.get("notes")),
        card.get("summary")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        best_for.join(" "),
        str_list(hub.get("tags")).join(" "),
        tasks_str,
        repo_order.join(" "),
        if infill_trained {
            "fim infill".to_string()
        } else {
            String::new()
        },
        if has_sf("clone") {
            "voice cloning clone".to_string()
        } else {
            String::new()
        },
        if has_sf("design") {
            "voice design".to_string()
        } else {
            String::new()
        },
        if has_sf("stream") {
            "streaming".to_string()
        } else {
            String::new()
        },
    ];
    let haystack = hay_parts.join(" ").to_lowercase();

    let think_has_default = think.get("default").is_some_and(|x| !x.is_null())
        || think.get("gate_default").is_some_and(|x| !x.is_null());

    Model {
        idx,
        repo: s("repo"),
        short: s("short"),
        publisher: s("publisher"),
        kind: s("kind"),
        native_low_bpw: v
            .get("native_low_bpw")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        has_decides: v
            .get("decides")
            .is_some_and(|x| !x.is_null() && x != &json!(false)),
        has_components: v
            .get("components")
            .and_then(Value::as_array)
            .is_some_and(|c| !c.is_empty()),
        arch: facts
            .get("arch")
            .and_then(Value::as_str)
            .filter(|a| !a.is_empty())
            .map(String::from),
        updated: v.get("updated").and_then(Value::as_str).map(String::from),
        params_total_b: facts.get("params_total_b").and_then(Value::as_f64),
        params_active_b: facts.get("params_active_b").and_then(Value::as_f64),
        advertised_total_b: params.get("advertised_total_b").and_then(Value::as_f64),
        advertised_active_b: params.get("advertised_active_b").and_then(Value::as_f64),
        experts: facts.get("experts").and_then(Value::as_i64),
        experts_active: facts.get("experts_active").and_then(Value::as_i64),
        layers: facts.get("layers").and_then(Value::as_i64),
        moe_layers: facts.get("moe_layers").and_then(Value::as_i64),
        hidden: facts.get("hidden").and_then(Value::as_f64),
        routed_frac: facts.get("routed_frac").and_then(Value::as_f64),
        context_native: facts.get("context_native").and_then(Value::as_f64),
        context_trained: facts.get("context_trained").and_then(Value::as_f64),
        attn,
        mod_in: str_list(mods.get("input")),
        mod_out: str_list(mods.get("output")),
        engines: str_list(v.get("engines")),
        model_crispasr_backend: v
            .get("crispasr")
            .and_then(|c| c.get("backend"))
            .and_then(Value::as_str)
            .is_some_and(|b| !b.is_empty()),
        gufo_rungs,
        repo_order,
        choices,
        spec_type: spec
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        spec_n_max: spec
            .get("n_max")
            .and_then(Value::as_u64)
            .map(|n| n as usize),
        draft_gib: spec
            .get("draft")
            .and_then(|d| d.get("gib"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
        fit_curve: v.get("fit_curve").map(|x| points_list(Some(x))),
        n_eff: v.get("n_eff").and_then(Value::as_f64),
        facets,
        languages,
        best_for,
        think_knob: think.get("knob").is_some_and(|x| match x {
            Value::Bool(b) => *b,
            Value::String(s) => !s.is_empty(),
            Value::Null => false,
            _ => true,
        }),
        think_kind: think
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        think_accepts: str_list(think.get("accepts")),
        think_has_default,
        infill_trained,
        infill_status,
        speech_features,
        profiles,
        license_id: lic.get("id").and_then(Value::as_str).map(String::from),
        license_tier: lic
            .get("tier")
            .and_then(Value::as_str)
            .unwrap_or(UNKNOWN_TIER)
            .to_string(),
        downloads: hub.get("downloads").and_then(Value::as_i64),
        haystack,
    }
}

impl Roster {
    pub fn from_value(payload: &Value) -> Result<Self, String> {
        let cfg = payload.get("config").ok_or("payload missing config")?;
        let ret = payload
            .get("retention")
            .ok_or("payload missing retention")?;
        let models: Vec<Model> = payload
            .get("models")
            .and_then(Value::as_array)
            .ok_or("payload missing models")?
            .iter()
            .enumerate()
            .map(|(i, m)| parse_model(i, m))
            .collect();

        let base_weights: BTreeMap<String, f64> = payload
            .get("weights")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((k.clone(), v.as_f64()?)))
            .collect();

        let caps = cfg
            .get("caps")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|c| {
                let k = c.get("k")?.as_str()?.to_string();
                let bpw = c
                    .get("bpw")
                    .and_then(Value::as_f64)
                    .unwrap_or(f64::INFINITY);
                Some((k, bpw))
            })
            .collect();
        let floors = cfg
            .get("floors")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|c| {
                Some((
                    c.get("k")?.as_str()?.to_string(),
                    c.get("bpw").and_then(Value::as_f64).unwrap_or(0.0),
                ))
            })
            .collect();
        let presets = cfg
            .get("presets")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|p| {
                let k = p.get("k")?.as_str()?.to_string();
                let t = p
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let base = p.get("base").and_then(Value::as_bool).unwrap_or(false)
                    || p.get("base").is_some_and(|v| v.is_string());
                let drop_prefixes = str_list(p.get("drop_prefixes"));
                let weights = p
                    .get("weights")
                    .and_then(Value::as_object)
                    .into_iter()
                    .flatten()
                    .filter_map(|(wk, wv)| Some((wk.clone(), wv.as_f64()?)))
                    .collect();
                Some(PresetDef {
                    k,
                    t,
                    base,
                    drop_prefixes,
                    weights,
                })
            })
            .collect();
        let runtimes = cfg
            .get("runtimes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|r| {
                Some(RuntimeDef {
                    k: r.get("k")?.as_str()?.to_string(),
                    gguf: r.get("gguf").and_then(Value::as_bool).unwrap_or(true),
                    offload: str_list(r.get("offload")),
                })
            })
            .collect();
        let licenses = payload
            .get("licenses")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|l| {
                let k = l.get("k")?.as_str()?.to_string();
                let t = l
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or(&k)
                    .to_string();
                let help = l
                    .get("help")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                Some(LicenseTier { k, t, help })
            })
            .collect();
        let successors = cfg
            .get("successors")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|p| {
                let a = p.as_array()?;
                Some((
                    a.first()?.as_str()?.to_string(),
                    a.get(1)?.as_str()?.to_string(),
                ))
            })
            .collect();
        let board_needs = payload
            .get("board_needs")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
            .collect();

        let scaled_set: HashSet<String> = str_list(ret.get("scaled")).into_iter().collect();
        let code_set: HashSet<String> = if ret.get("code").is_some_and(|v| !v.is_null()) {
            str_list(ret.get("code")).into_iter().collect()
        } else {
            scaled_set.clone()
        };
        let sensitivity = ret
            .get("sensitivity")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((k.clone(), v.as_f64()?)))
            .collect();
        let scale_map = ret
            .get("scale")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
            .collect();
        let ret_params = ret.get("params").and_then(Value::as_object).and_then(|p| {
            Some(RetParams {
                b0: p.get("b0")?.as_f64()?,
                c: p.get("c")?.as_f64()?,
                alpha: p.get("alpha")?.as_f64()?,
                p: p.get("p")?.as_f64()?,
            })
        });
        let fitted_points = points_list(ret.get("fitted").and_then(|f| f.get("points")));

        let mut measured: HashMap<String, Vec<MeasuredCurve>> = HashMap::new();
        for (repo, list) in ret
            .get("measured")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let curves = list
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
                .map(|(src_idx, c)| MeasuredCurve {
                    src_idx,
                    quant_repo: c
                        .get("quant_repo")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    discounts: c.get("discounts").and_then(Value::as_bool).unwrap_or(false),
                    is_openevals_score: c
                        .get("metric")
                        .and_then(Value::as_str)
                        .is_some_and(|s| s.to_ascii_lowercase().contains("openevals")),
                    superseded: str_list(c.get("ref").and_then(|r| r.get("superseded")))
                        .into_iter()
                        .collect(),
                    points: monotone(&points_list(c.get("points"))),
                })
                .collect();
            measured.insert(repo.clone(), curves);
        }

        let neff_by_repo: HashMap<&str, f64> = models
            .iter()
            .map(|m| {
                (
                    m.repo.as_str(),
                    m.n_eff.filter(|&n| n > 0.0).unwrap_or(32.0),
                )
            })
            .collect();
        let mut kld_curves: HashMap<String, Vec<MeasuredCurve>> = HashMap::new();
        for (repo, list) in ret
            .get("proxies")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let raw_entries: Vec<RawKldEntry> = list
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
                .filter_map(|(src_idx, c)| {
                    let metric = c.get("metric").and_then(Value::as_str).unwrap_or("");
                    if !metric.eq_ignore_ascii_case("kl divergence") {
                        return None;
                    }
                    let raw = points_list(c.get("points"));
                    if raw.len() < 2 {
                        return None;
                    }
                    let last = raw[raw.len() - 1];
                    if last.0 >= KLD_REF_BPW_FLOOR && last.1 > KLD_MAX_REF_FLOOR {
                        return None;
                    }
                    let quant_repo = c
                        .get("quant_repo")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let superseded = str_list(c.get("ref").and_then(|r| r.get("superseded")))
                        .into_iter()
                        .collect();
                    Some(RawKldEntry {
                        src_idx,
                        quant_repo,
                        superseded,
                        points: raw,
                    })
                })
                .collect();
            if raw_entries.is_empty() {
                continue;
            }
            let n_eff = neff_by_repo.get(repo.as_str()).copied().unwrap_or(32.0);
            let kld_c = kld_c_for_model(n_eff, measured.get(repo), &raw_entries);
            let curves: Vec<MeasuredCurve> = raw_entries
                .into_iter()
                .map(|entry| {
                    let ret_pts: Vec<(f64, f64)> = entry
                        .points
                        .iter()
                        .map(|&(x, kl)| (x, (-kld_c * kl.max(0.0).powf(KLD_RETENTION_P)).exp()))
                        .collect();
                    MeasuredCurve {
                        src_idx: entry.src_idx,
                        quant_repo: entry.quant_repo,
                        discounts: true,
                        is_openevals_score: false,
                        superseded: entry.superseded,
                        points: monotone(&ret_pts),
                    }
                })
                .collect();
            kld_curves.insert(repo.clone(), curves);
        }

        let arch_donors = Self::build_arch_donors(&models, &measured, &kld_curves);

        let mut kind_facets: HashMap<String, HashSet<String>> = HashMap::new();
        for m in &models {
            let entry = kind_facets.entry(m.kind.clone()).or_default();
            for k in m.facets.keys() {
                entry.insert(k.clone());
            }
        }

        let trusted_publishers: HashSet<String> = str_list(cfg.get("trusted_publishers"))
            .into_iter()
            .map(|p| p.to_ascii_lowercase())
            .collect();
        let hw = cfg.get("hardware").unwrap_or(&Value::Null);
        let hw_presets: Vec<HwPresetDef> = cfg
            .get("hardware_presets")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|p| {
                Some(HwPresetDef {
                    k: p.get("k")?.as_str()?.to_string(),
                    label: p
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    budget: p.get("budget").and_then(Value::as_f64),
                    reserve: p.get("reserve").and_then(Value::as_f64),
                    sram: p.get("sram").and_then(Value::as_f64),
                    bandwidth: p.get("bandwidth").and_then(Value::as_f64),
                    sram_bw: p.get("sramBw").and_then(Value::as_f64),
                    nvme_bw: p.get("nvmeBw").and_then(Value::as_f64),
                    flops: p.get("flops").and_then(Value::as_f64),
                })
            })
            .collect();
        let speed = cfg.get("speed").unwrap_or(&Value::Null);
        let cols_cfg = cfg.get("columns").unwrap_or(&Value::Null);
        let filt_cfg = cfg.get("filters").unwrap_or(&Value::Null);

        let mut order = str_list(cols_cfg.get("order"));
        for c in COLUMNS {
            if !order.iter().any(|k| k == c.k) {
                order.push(c.k.to_string());
            }
        }
        let hidden: HashSet<String> = str_list(cols_cfg.get("hidden")).into_iter().collect();
        let n_models = models.len();
        let repo_idx: HashMap<String, usize> = models
            .iter()
            .enumerate()
            .map(|(i, m)| (m.repo.clone(), i))
            .collect();

        Ok(Self {
            models,
            repo_idx,
            weights: base_weights.clone(),
            base_weights,
            caps,
            floors,
            presets,
            hw_presets,
            trusted_publishers,
            runtimes,
            licenses,
            successors,
            board_needs,
            scaled_set,
            code_set,
            sensitivity,
            scale_map,
            ret_params,
            fitted_points,
            measured,
            kld_curves,
            arch_donors,
            kind_facets,
            budget: hw.get("budget").and_then(Value::as_f64),
            reserve: hw.get("reserve").and_then(Value::as_f64).unwrap_or(0.0),
            sram: hw.get("sram").and_then(Value::as_f64).unwrap_or(0.0),
            fit_mode: hw
                .get("fitMode")
                .and_then(Value::as_str)
                .unwrap_or("vram")
                .to_string(),
            offload: {
                let v = str_list(hw.get("offload"));
                if v.is_empty() {
                    vec!["lookup".into(), "experts".into(), "components".into()]
                } else {
                    dedup_vec(v)
                }
            },
            min_ctx: hw.get("minCtx").and_then(Value::as_f64).unwrap_or(0.0),
            slots: hw
                .get("slots")
                .and_then(Value::as_f64)
                .map(|s| s.floor().max(1.0))
                .unwrap_or(1.0),
            cap: hw
                .get("cap")
                .and_then(Value::as_str)
                .unwrap_or("q8")
                .to_string(),
            floor: hw
                .get("floor")
                .and_then(Value::as_str)
                .unwrap_or("none")
                .to_string(),
            bandwidth: hw.get("bandwidth").and_then(Value::as_f64).unwrap_or(0.0),
            sram_bw: hw.get("sramBw").and_then(Value::as_f64).unwrap_or(90.0),
            nvme_bw: hw.get("nvmeBw").and_then(Value::as_f64).unwrap_or(7.0),
            flops: hw.get("flops").and_then(Value::as_f64).unwrap_or(0.0),
            bw_efficiency: speed
                .get("bandwidth_efficiency")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
            sram_efficiency: speed
                .get("sram_efficiency")
                .and_then(Value::as_f64)
                .unwrap_or(0.55),
            nvme_efficiency: speed
                .get("nvme_efficiency")
                .and_then(Value::as_f64)
                .unwrap_or(0.50),
            flops_efficiency: speed
                .get("flops_efficiency")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
            kv_bytes: speed.get("kv_bytes").and_then(Value::as_f64).unwrap_or(2.0),
            effective: true,
            lazy: true,
            all_quants: false,
            best_perf: false,
            q: String::new(),
            pubs: Vec::new(),
            mods: dedup_vec(str_list(filt_cfg.get("modalities"))),
            flags: dedup_vec(str_list(filt_cfg.get("flags"))),
            engines: dedup_vec(str_list(filt_cfg.get("engines"))),
            filter_licenses: dedup_vec(str_list(filt_cfg.get("licenses"))),
            min_params: None,
            max_params: None,
            sort_k: "score".to_string(),
            sort_dir: -1,
            order,
            hidden,
            ret_cache: vec![None; n_models],
            pct_cache: HashMap::new(),
            pct_cache_ready: false,
            perf_pct_cache: HashMap::new(),
            perf_pct_ready: false,
            bridge_cache: HashMap::new(),
            score_cache: vec![None; n_models],
        })
    }

    fn build_arch_donors(
        models: &[Model],
        measured: &HashMap<String, Vec<MeasuredCurve>>,
        kld_curves: &HashMap<String, Vec<MeasuredCurve>>,
    ) -> HashMap<(String, String), Vec<ArchDonor>> {
        let mut arch_donors: HashMap<(String, String), Vec<ArchDonor>> = HashMap::new();
        for other in models {
            let Some(arch) = other.arch.as_ref() else {
                continue;
            };
            let ne = if other.fit_curve.is_some()
                && let Some(n) = other.n_eff
                && n != 0.0
            {
                n
            } else {
                32.0
            };
            if let Some(cs) = measured.get(&other.repo) {
                for c in cs {
                    if !c.discounts || c.quant_repo.is_empty() {
                        continue;
                    }
                    let author = c.quant_repo.split('/').next().unwrap_or("").to_string();
                    arch_donors
                        .entry((arch.clone(), author))
                        .or_default()
                        .push(ArchDonor {
                            priority: 0,
                            donor_kind: "measured",
                            donor_repo: other.repo.clone(),
                            src_idx: c.src_idx,
                            n_eff: ne,
                            points: c.points.clone(),
                        });
                }
            }
            if let Some(cs) = kld_curves.get(&other.repo) {
                for c in cs {
                    if c.quant_repo.is_empty() {
                        continue;
                    }
                    let author = c.quant_repo.split('/').next().unwrap_or("").to_string();
                    arch_donors
                        .entry((arch.clone(), author))
                        .or_default()
                        .push(ArchDonor {
                            priority: 1,
                            donor_kind: "kld",
                            donor_repo: other.repo.clone(),
                            src_idx: c.src_idx,
                            n_eff: ne,
                            points: c.points.clone(),
                        });
                }
            }
        }
        arch_donors
    }

    pub fn clear_caches(&mut self) {
        self.ret_cache.fill(None);
        self.pct_cache.clear();
        self.pct_cache_ready = false;
        self.perf_pct_cache.clear();
        self.perf_pct_ready = false;
        self.bridge_cache.clear();
        self.score_cache.fill(None);
    }

    pub fn apply_settings(&mut self, o: &QuerySettings) {
        if let Some(hk) = &o.hardware
            && let Some(hp) = self.hw_presets.iter().find(|p| p.k == *hk).cloned()
        {
            if let Some(b) = hp.budget {
                self.budget = if b > 0.0 { Some(b) } else { None };
            }
            if let Some(r) = hp.reserve {
                self.reserve = r;
            }
            if let Some(s) = hp.sram {
                self.sram = s.max(0.0);
            }
            if let Some(bw) = hp.bandwidth {
                self.bandwidth = bw;
            }
            if let Some(sbw) = hp.sram_bw {
                self.sram_bw = sbw;
            }
            if let Some(nbw) = hp.nvme_bw {
                self.nvme_bw = nbw;
            }
            if let Some(fl) = hp.flops {
                self.flops = fl;
            }
        }
        if let Some(ram) = o.ram {
            self.budget = if ram > 0.0 { Some(ram) } else { None };
        }
        if let Some(r) = o.reserve {
            self.reserve = r;
        }
        if let Some(s) = o.sram {
            self.sram = s.max(0.0);
        }
        if let Some(fm) = &o.fit_mode
            && !fm.is_empty()
        {
            self.fit_mode = fm.clone();
            if fm == "all" {
                self.flags.retain(|f| f != "fits");
            } else if !self.flags.iter().any(|f| f == "fits") {
                self.flags.push("fits".to_string());
            }
        }
        if let Some(off) = &o.offload {
            self.offload = dedup_vec(off.iter().cloned());
            self.lazy = self.offload.iter().any(|k| k == "lookup");
        }
        if let Some(c) = o.ctx {
            self.min_ctx = c;
        }
        if let Some(s) = o.slots {
            self.slots = s.floor().max(1.0);
        }
        if let Some(cap) = &o.cap
            && !cap.is_empty()
        {
            self.cap = cap.clone();
        }
        if let Some(floor) = &o.floor
            && !floor.is_empty()
        {
            self.floor = floor.clone();
        }
        if let Some(bw) = o.bandwidth {
            self.bandwidth = bw;
        }
        if let Some(sbw) = o.sram_bw {
            self.sram_bw = sbw;
        }
        if let Some(nbw) = o.nvme_bw {
            self.nvme_bw = nbw;
        }
        if let Some(fl) = o.flops {
            self.flops = fl;
        }
        if let Some(raw) = o.raw {
            self.effective = !raw;
        }
        if let Some(lazy) = o.lazy {
            self.lazy = lazy;
            if lazy {
                if !self.offload.iter().any(|k| k == "lookup") {
                    self.offload.push("lookup".to_string());
                }
            } else {
                self.offload.retain(|k| k != "lookup");
            }
        }
        if let Some(ladder) = o.ladder {
            self.all_quants = ladder;
            if ladder {
                self.best_perf = false;
            }
        }
        if let Some(bp) = o.best_perf {
            self.best_perf = bp;
            if bp {
                self.all_quants = false;
            }
        }
        if o.all {
            self.mods.clear();
            self.flags.clear();
            self.engines.clear();
            self.filter_licenses.clear();
        }
        if !o.modalities.is_empty() {
            self.mods = dedup_vec(o.modalities.iter().map(|m| {
                MOD_RENAMED
                    .iter()
                    .find(|(old, _)| *old == m.as_str())
                    .map(|(_, new)| (*new).to_string())
                    .unwrap_or_else(|| m.clone())
            }));
        }
        if !o.flags.is_empty() {
            self.flags = dedup_vec(o.flags.iter().cloned());
        }
        if !o.engines.is_empty() {
            self.engines = dedup_vec(o.engines.iter().cloned());
        }
        if !o.licenses.is_empty() {
            self.filter_licenses = dedup_vec(o.licenses.iter().cloned());
        }
        if !o.publishers.is_empty() {
            self.pubs = dedup_vec(o.publishers.iter().cloned());
        }
        if let Some(minp) = o.min_params {
            self.min_params = Some(minp);
        }
        if let Some(maxp) = o.max_params {
            self.max_params = Some(maxp);
        }
        if let Some(g) = &o.grep
            && !g.is_empty()
        {
            self.q = g.clone();
        }
        if let Some(w_name) = &o.weights
            && let Some(p) = self.presets.iter().find(|p| p.k == *w_name).cloned()
        {
            self.weights = if !p.base {
                p.weights
            } else {
                let mut w = self.base_weights.clone();
                for pre in &p.drop_prefixes {
                    w.retain(|k, _| !k.starts_with(pre));
                }
                w
            };
        }
        for (k, v) in &o.weight_overrides {
            self.weights.insert(k.clone(), *v);
        }
        if let Some(sk) = &o.sort {
            let num = col_def(sk).is_some_and(|c| c.num);
            self.sort_k = sk.clone();
            self.sort_dir = match o.asc {
                None => {
                    if num {
                        -1
                    } else {
                        1
                    }
                }
                Some(true) => 1,
                Some(false) => -1,
            };
        } else if let Some(asc) = o.asc {
            self.sort_dir = if asc { 1 } else { -1 };
        }
        self.clear_caches();
    }

    /// sync full ui state from js (used by wasm dashboard), invalidating only
    /// the caches affected by fields that actually moved.
    pub fn sync_state(&mut self, s: &Value) {
        let mut cohort_dirty = false;
        let mut score_dirty = false;
        if let Some(w) = s.get("weights").and_then(Value::as_object) {
            let next: BTreeMap<String, f64> = w
                .iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_f64()?)))
                .collect();
            if next != self.weights {
                self.weights = next;
                score_dirty = true;
            }
        }
        if let Some(v) = s.get("budget") {
            let next = v.as_f64().filter(|x| *x > 0.0);
            if next != self.budget {
                self.budget = next;
                cohort_dirty = true;
            }
        }
        if let Some(v) = s.get("reserve").and_then(Value::as_f64)
            && v != self.reserve
        {
            self.reserve = v;
            cohort_dirty = true;
        }
        if let Some(v) = s.get("sram").and_then(Value::as_f64)
            && v != self.sram
        {
            self.sram = v.max(0.0);
            cohort_dirty = true;
        }
        if let Some(v) = s.get("fitMode").and_then(Value::as_str)
            && v != self.fit_mode
        {
            self.fit_mode = v.to_string();
            cohort_dirty = true;
        }
        if let Some(v) = s.get("offload") {
            let next = dedup_vec(str_list(Some(v)));
            if next != self.offload {
                self.offload = next;
                cohort_dirty = true;
            }
        }
        if let Some(v) = s.get("minCtx").and_then(Value::as_f64)
            && v != self.min_ctx
        {
            self.min_ctx = v;
            cohort_dirty = true;
        }
        if let Some(v) = s.get("slots").and_then(Value::as_f64) {
            let next = v.floor().max(1.0);
            if next != self.slots {
                self.slots = next;
                cohort_dirty = true;
            }
        }
        if let Some(v) = s.get("cap").and_then(Value::as_str)
            && v != self.cap
        {
            self.cap = v.to_string();
            cohort_dirty = true;
        }
        if let Some(v) = s.get("floor").and_then(Value::as_str)
            && v != self.floor
        {
            self.floor = v.to_string();
            cohort_dirty = true;
        }
        if let Some(v) = s.get("bandwidth").and_then(Value::as_f64)
            && v != self.bandwidth
        {
            self.bandwidth = v;
            cohort_dirty = true;
        }
        if let Some(v) = s.get("sramBw").and_then(Value::as_f64)
            && v != self.sram_bw
        {
            self.sram_bw = v;
            cohort_dirty = true;
        }
        if let Some(v) = s.get("nvmeBw").and_then(Value::as_f64)
            && v != self.nvme_bw
        {
            self.nvme_bw = v;
            cohort_dirty = true;
        }
        if let Some(v) = s.get("flops").and_then(Value::as_f64)
            && v != self.flops
        {
            self.flops = v;
            cohort_dirty = true;
        }
        if let Some(v) = s.get("effective").and_then(Value::as_bool)
            && v != self.effective
        {
            self.effective = v;
            cohort_dirty = true;
        }
        if let Some(v) = s.get("lazy").and_then(Value::as_bool)
            && v != self.lazy
        {
            self.lazy = v;
            cohort_dirty = true;
        }
        if let Some(v) = s.get("allQuants").and_then(Value::as_bool) {
            self.all_quants = v;
        }
        if let Some(v) = s.get("bestPerf").and_then(Value::as_bool)
            && v != self.best_perf
        {
            self.best_perf = v;
            cohort_dirty = true;
        }
        if let Some(f) = s.get("filters") {
            self.q = f.get("q").and_then(Value::as_str).unwrap_or("").to_string();
            self.pubs = dedup_vec(str_list(f.get("pubs")));
            let next_mods = dedup_vec(str_list(f.get("mods")));
            if next_mods != self.mods {
                self.mods = next_mods;
                score_dirty = true;
            }
            self.flags = dedup_vec(str_list(f.get("flags")));
            let next_engines = dedup_vec(str_list(f.get("engines")));
            if next_engines != self.engines {
                self.engines = next_engines;
                cohort_dirty = true;
            }
            self.filter_licenses = dedup_vec(str_list(f.get("licenses")));
            self.min_params = f.get("minParams").and_then(Value::as_f64);
            self.max_params = f.get("maxParams").and_then(Value::as_f64);
        }
        if let Some(so) = s.get("sort") {
            if let Some(k) = so.get("k").and_then(Value::as_str) {
                self.sort_k = k.to_string();
            }
            if let Some(d) = so.get("dir").and_then(Value::as_i64) {
                self.sort_dir = d as i32;
            }
        }
        if let Some(ord) = s.get("order") {
            let v = str_list(Some(ord));
            if !v.is_empty() {
                self.order = v;
            }
        }
        if let Some(hid) = s.get("hidden") {
            self.hidden = str_list(Some(hid)).into_iter().collect();
        }
        if cohort_dirty {
            self.clear_caches();
        } else if score_dirty {
            self.score_cache.fill(None);
        }
    }

    fn usable(&self) -> Option<f64> {
        self.budget.map(|b| (b - self.reserve).max(0.0))
    }

    fn cap_bpw(&self) -> f64 {
        if self.cap.is_empty() || self.cap == "none" {
            return f64::INFINITY;
        }
        if let Some((_, b)) = self.caps.iter().find(|(k, _)| k == &self.cap) {
            return *b;
        }
        self.cap
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v >= 0.0)
            .unwrap_or(f64::INFINITY)
    }

    fn floor_bpw(&self) -> f64 {
        if self.floor.is_empty() || self.floor == "none" {
            return 0.0;
        }
        if let Some((_, b)) = self.floors.iter().find(|(k, _)| k == &self.floor) {
            return *b;
        }
        self.floor
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v >= 0.0)
            .unwrap_or(0.0)
    }

    fn cap_bits(&self) -> f64 {
        if self.cap.is_empty() || self.cap == "none" {
            return f64::INFINITY;
        }
        if self.cap.starts_with(['q', 'Q', 'f', 'F'])
            && let Some(n) = self.cap.get(1..).and_then(|s| s.parse::<f64>().ok())
            && n.is_finite()
            && n > 0.0
        {
            return n;
        }
        self.cap_bpw()
    }

    pub fn active_b(&self, m: &Model) -> Option<f64> {
        let total = m.params_total_b.or(m.advertised_total_b);
        let a = m.params_active_b.or(m.advertised_active_b).or_else(|| {
            if m.experts.is_some_and(|e| e > 1) {
                None
            } else {
                total
            }
        })?;
        match total {
            Some(t) if t != 0.0 => Some(a.min(t)),
            _ => Some(a),
        }
    }

    fn kv_per_token(&self, a: &AttnGeom) -> f64 {
        if a.latent != 0.0 {
            a.latent * self.kv_bytes
        } else {
            2.0 * a.kv_heads * a.head_dim * self.kv_bytes
        }
    }

    fn kv_gib_one(&self, m: &Model, ctx: f64) -> f64 {
        let Some(a) = &m.attn else {
            return 0.0;
        };
        if ctx == 0.0 {
            return 0.0;
        }
        let per_tok = self.kv_per_token(a);
        let windowed = if a.window != 0.0 {
            a.other_layers * ctx.min(a.window)
        } else {
            0.0
        };
        per_tok * (a.full_layers * ctx + windowed) / 1024_f64.powi(3)
    }

    pub fn kv_gib(&self, m: &Model, ctx: f64) -> f64 {
        self.kv_gib_one(m, ctx) * self.slots.max(1.0)
    }

    pub fn want_ctx(&self, m: &Model) -> f64 {
        match m.context_native {
            Some(n) if n != 0.0 => self.min_ctx.min(n),
            _ => self.min_ctx,
        }
    }

    pub fn train_ctx(&self, m: &Model) -> Option<f64> {
        m.context_trained
            .filter(|v| *v != 0.0)
            .or(m.context_native.filter(|v| *v != 0.0))
    }

    pub fn draft_gib(&self, m: &Model, q: Option<&Rung>) -> f64 {
        if let Some(c) = q {
            if c.speculative == Some(false) {
                0.0
            } else {
                c.draft_gib
            }
        } else {
            self.active_quant(m, None)
                .map(|c| self.draft_gib(m, Some(c)))
                .unwrap_or(m.draft_gib)
        }
    }

    pub fn draft_yield(&self, m: &Model, q: Option<&Rung>) -> f64 {
        if m.spec_type.is_empty() || q.is_some_and(|c| c.speculative == Some(false)) {
            return 1.0;
        }
        let n = m.spec_n_max.filter(|x| *x > 0).unwrap_or(3);
        let mut out = 1.0;
        let mut p = 1.0;
        for _ in 0..n {
            p *= DRAFT_ACCEPT;
            out += p;
        }
        out
    }

    fn gufo_loads(&self, m: &Model, c: &Rung) -> bool {
        m.gufo_rungs
            .iter()
            .any(|(r, q)| r == &c.repo && q == &c.quant)
    }

    fn rung_engines(&self, m: &Model, c: &Rung, named: bool) -> HashSet<String> {
        if let Some(only) = &c.engines_only {
            return only.iter().cloned().collect();
        }
        let mut out = HashSet::new();
        if c.crispasr_backend.as_deref().is_some_and(|b| !b.is_empty()) {
            out.insert("crispasr".to_string());
        } else if named {
            for e in &m.engines {
                if e != "crispasr" {
                    out.insert(e.clone());
                }
            }
        } else {
            if m.model_crispasr_backend {
                out.insert("crispasr".to_string());
            }
            for e in &m.engines {
                out.insert(e.clone());
            }
        }
        if !self.gufo_loads(m, c) {
            out.remove("gufo");
        }
        for e in &c.engines_not {
            out.remove(e);
        }
        out
    }

    pub fn rung_pool<'a>(&self, m: &'a Model) -> Vec<&'a Rung> {
        if self.engines.is_empty() {
            return m.choices.iter().collect();
        }
        let named = m
            .choices
            .iter()
            .any(|c| c.crispasr_backend.as_deref().is_some_and(|b| !b.is_empty()));
        let mut pool = Vec::new();
        let mut others = Vec::new();
        for c in &m.choices {
            let engs = self.rung_engines(m, c, named);
            let matched: Vec<&String> = engs.iter().filter(|e| self.engines.contains(*e)).collect();
            if !matched.is_empty() {
                pool.push(c);
                if matched.iter().any(|e| e.as_str() != FALLBACK_ENGINE) {
                    others.push(c);
                }
            }
        }
        if others.is_empty() { pool } else { others }
    }

    fn runtime_offloads(&self, eng: &str) -> &[String] {
        self.runtimes
            .iter()
            .find(|r| r.k == eng)
            .map(|r| r.offload.as_slice())
            .unwrap_or(&[])
    }

    fn rung_selected_engines(&self, m: &Model, q: &Rung) -> Vec<String> {
        let named = m.choices.iter().any(|c| c.crispasr_backend.is_some());
        let all: Vec<String> = self.rung_engines(m, q, named).into_iter().collect();
        if !self.engines.is_empty() {
            let picked: Vec<String> = all
                .iter()
                .filter(|e| self.engines.contains(e))
                .cloned()
                .collect();
            if !picked.is_empty() {
                return picked;
            }
        }
        if !all.is_empty() {
            all
        } else {
            m.engines.clone()
        }
    }

    pub fn runtime_supports_offload(&self, m: &Model, q: &Rung, kind: &str) -> bool {
        self.rung_selected_engines(m, q)
            .iter()
            .any(|e| self.runtime_offloads(e).iter().any(|o| o == kind))
    }

    pub fn can_offload(&self, m: &Model, q: &Rung, kind: &str) -> bool {
        if !self.offload.iter().any(|k| k == kind) {
            return false;
        }
        if kind == "lookup" && (!self.lazy || !q.lookup_gib.is_some_and(|g| g > 0.0)) {
            return false;
        }
        if !self.runtime_supports_offload(m, q, kind) {
            return false;
        }
        match kind {
            "experts" | "experts-nvme" => {
                m.experts.is_some_and(|e| e > 1) && self.routed_frac(m) > 0.0
            }
            "layers" => m.kind == "text" || m.kind == "decision" || m.layers.is_some_and(|l| l > 0),
            "components" => (m.kind == "image" || m.kind == "video") && m.has_components,
            _ => true,
        }
    }

    pub fn routed_frac(&self, m: &Model) -> f64 {
        if !m.experts.is_some_and(|e| e > 1) {
            return 0.0;
        }
        if let Some(rf) = m.routed_frac.filter(|v| *v > 0.0) {
            return rf.min(0.98);
        }
        let tot = m.params_total_b.or(m.advertised_total_b);
        let act = self.active_b(m);
        if let (Some(t), Some(a)) = (tot, act)
            && a < t
            && t > 0.0
        {
            return ((t - a) / t).clamp(0.0, 0.98);
        }
        0.0
    }

    pub fn lazy_gib_for(&self, m: &Model, c: &Rung) -> f64 {
        if self.can_offload(m, c, "lookup") {
            c.lookup_gib.unwrap_or(0.0)
        } else {
            0.0
        }
    }

    pub fn lazy_gib(&self, c: &Rung) -> f64 {
        if self.lazy && self.offload.iter().any(|k| k == "lookup") {
            c.lookup_gib.unwrap_or(0.0)
        } else {
            0.0
        }
    }

    pub fn resident_gib_for(&self, m: &Model, c: &Rung) -> Option<f64> {
        c.gib.map(|g| (g - self.lazy_gib_for(m, c)).max(0.0))
    }

    pub fn resident_gib(&self, c: &Rung) -> Option<f64> {
        c.gib.map(|g| (g - self.lazy_gib(c)).max(0.0))
    }

    pub fn placement(&self, m: &Model, q: &Rung, vram_room_override: Option<f64>) -> Placement {
        self.placement_with(m, q, vram_room_override, None)
    }

    fn allow_offload_with(
        &self,
        m: &Model,
        q: &Rung,
        kind: &str,
        opts: Option<&PlacementOpts>,
    ) -> bool {
        let off = opts
            .and_then(|o| o.offload.as_deref())
            .unwrap_or(&self.offload);
        if !off.iter().any(|k| k == kind) {
            return false;
        }
        let lazy_on = opts.and_then(|o| o.lazy).unwrap_or(self.lazy);
        if kind == "lookup" && (!lazy_on || !q.lookup_gib.is_some_and(|g| g > 0.0)) {
            return false;
        }
        let supported = match opts.and_then(|o| o.engine.as_deref()) {
            Some(eng) => self.runtime_offloads(eng).iter().any(|o| o == kind),
            None => self.runtime_supports_offload(m, q, kind),
        };
        if !supported {
            return false;
        }
        match kind {
            "experts" | "experts-nvme" => {
                m.experts.is_some_and(|e| e > 1) && self.routed_frac(m) > 0.0
            }
            "layers" => m.kind == "text" || m.kind == "decision" || m.layers.is_some_and(|l| l > 0),
            "components" => (m.kind == "image" || m.kind == "video") && m.has_components,
            _ => true,
        }
    }

    pub fn placement_with(
        &self,
        m: &Model,
        q: &Rung,
        vram_room_override: Option<f64>,
        opts: Option<&PlacementOpts>,
    ) -> Placement {
        let mut out = Placement {
            fits: false,
            tier: "none",
            vram_gib: 0.0,
            ram_gib: 0.0,
            nvme_gib: 0.0,
            exps_ram_frac: 0.0,
            exps_nvme_gib: 0.0,
            exps_nvme_frac: 0.0,
            layers_ram_frac: 0.0,
            n_cpu_moe: 0,
            cpu_moe: false,
            ngl: None,
            cpu_offload_gb: 0,
            offload_to_cpu: false,
        };
        let Some(qgib) = q.gib.filter(|g| *g != 0.0) else {
            return out;
        };
        let nvme_gib = if self.allow_offload_with(m, q, "lookup", opts) {
            q.lookup_gib.unwrap_or(0.0)
        } else {
            0.0
        };
        let w_gib = (qgib - nvme_gib).max(0.0);
        out.nvme_gib = nvme_gib;
        if self.budget.is_none_or(|b| b == 0.0) {
            out.fits = true;
            out.vram_gib = w_gib;
            out.tier = if nvme_gib > 0.0 { "vram+nvme" } else { "vram" };
            return out;
        }
        let use_ctx = opts.and_then(|o| o.ctx).unwrap_or_else(|| self.want_ctx(m));
        let vram_room = vram_room_override.unwrap_or_else(|| {
            self.usable().unwrap_or(0.0) - self.kv_gib(m, use_ctx) - self.draft_gib(m, Some(q))
        });
        if w_gib <= vram_room {
            out.fits = true;
            out.vram_gib = w_gib;
            out.tier = if nvme_gib > 0.0 { "vram+nvme" } else { "vram" };
            return out;
        }
        let sram_room = opts.and_then(|o| o.sram).unwrap_or(self.sram).max(0.0);
        let fm = opts
            .and_then(|o| o.fit_mode.as_deref())
            .unwrap_or(&self.fit_mode);
        let allow_hybrid = fm != "vram";
        if sram_room > 0.0 && allow_hybrid && vram_room > 0.0 {
            let spill = w_gib - vram_room;
            if self.allow_offload_with(m, q, "experts", opts) {
                let rf = self.routed_frac(m);
                let exps_gib = w_gib * rf;
                let core_gib = w_gib - exps_gib;
                if rf > 0.0 && core_gib <= vram_room && spill <= exps_gib && spill <= sram_room {
                    let frac = spill / exps_gib;
                    let n_moe = m.moe_layers.or(m.layers).unwrap_or(0);
                    out.fits = true;
                    out.tier = "hybrid";
                    out.vram_gib = vram_room;
                    out.ram_gib = spill;
                    out.exps_ram_frac = frac;
                    out.cpu_moe = frac >= 0.98 || n_moe == 0;
                    out.n_cpu_moe = if n_moe > 0 {
                        ((frac * n_moe as f64).ceil() as i64).clamp(1, n_moe)
                    } else {
                        0
                    };
                    return out;
                }
            }
            let comp_min_vram = w_gib.min((w_gib * COMP_MIN_VRAM_FRAC).max(COMP_MIN_VRAM_GIB));
            if self.allow_offload_with(m, q, "components", opts)
                && spill <= sram_room
                && vram_room >= comp_min_vram
            {
                out.fits = true;
                out.tier = "hybrid";
                out.vram_gib = vram_room;
                out.ram_gib = spill;
                out.offload_to_cpu = true;
                return out;
            }
            if (fm == "any-ram" || fm == "all")
                && self.allow_offload_with(m, q, "layers", opts)
                && spill <= sram_room
                && vram_room >= 1.0
            {
                let frac = spill / w_gib;
                let layers = m.layers.unwrap_or(0);
                out.fits = true;
                out.tier = "split";
                out.vram_gib = vram_room;
                out.ram_gib = spill;
                out.layers_ram_frac = frac;
                out.ngl = Some(if layers > 0 {
                    (((1.0 - frac) * layers as f64).floor() as i64).max(0)
                } else {
                    0
                });
                out.cpu_offload_gb = spill.ceil() as i64;
                return out;
            }
        }
        if self.allow_offload_with(m, q, "experts-nvme", opts) && vram_room > 0.0 {
            let rf = self.routed_frac(m);
            let exps_gib = w_gib * rf;
            let core_gib = w_gib - exps_gib;
            let sram_cache = if allow_hybrid
                && sram_room > 0.0
                && self.allow_offload_with(m, q, "experts", opts)
            {
                sram_room
            } else {
                0.0
            };
            let mem_room = vram_room + sram_cache;
            let min_cache_gib =
                exps_gib.min((exps_gib * MOE_NVME_MIN_CACHE_FRAC).max(MOE_NVME_MIN_CACHE_GIB));
            if rf > 0.0 && core_gib <= vram_room && (mem_room - core_gib) >= min_cache_gib {
                let cache_gib = exps_gib.min(mem_room - core_gib);
                let exps_nvme_gib = (exps_gib - cache_gib).max(0.0);
                let res_gib = core_gib + cache_gib;
                let vram_used = vram_room.min(res_gib);
                let ram_used = (res_gib - vram_used).max(0.0);
                out.fits = true;
                out.tier = "nvme-lru";
                out.vram_gib = vram_used;
                out.ram_gib = ram_used;
                out.exps_nvme_gib = exps_nvme_gib;
                out.exps_nvme_frac = if exps_gib > 0.0 {
                    exps_nvme_gib / exps_gib
                } else {
                    0.0
                };
                out.exps_ram_frac = if exps_gib > 0.0 {
                    ram_used / exps_gib
                } else {
                    0.0
                };
                if ram_used > 0.0 {
                    let non_vram_frac = ((ram_used + exps_nvme_gib) / exps_gib).min(1.0);
                    let n_moe = m.moe_layers.or(m.layers).unwrap_or(0);
                    out.cpu_moe = non_vram_frac >= 0.98 || n_moe == 0;
                    out.n_cpu_moe = if n_moe > 0 {
                        ((non_vram_frac * n_moe as f64).ceil() as i64).clamp(1, n_moe)
                    } else {
                        0
                    };
                }
                return out;
            }
        }
        out.vram_gib = w_gib;
        out
    }

    fn affordable<'a>(&self, m: &Model, all: &[&'a Rung], room: Option<f64>) -> Vec<&'a Rung> {
        let fits: Vec<&'a Rung> = all
            .iter()
            .copied()
            .filter(|c| {
                c.gib.is_some_and(|g| g != 0.0)
                    && (room.is_some_and(f64::is_infinite) || self.placement(m, c, room).fits)
            })
            .collect();
        if m.kind != "text" {
            let bits = self.cap_bits();
            let under: Vec<&'a Rung> = fits
                .iter()
                .copied()
                .filter(|c| tag_bits(&c.quant).unwrap_or(0.0) <= bits)
                .collect();
            return if under.is_empty() { fits } else { under };
        }
        let ceiling = self.cap_bpw();
        let bottom = if m.native_low_bpw {
            0.0
        } else {
            self.floor_bpw()
        };
        fits.into_iter()
            .filter(|c| {
                let Some(b) = c.bpw.filter(|x| *x != 0.0) else {
                    return true;
                };
                let rb = rung_bpw(c).unwrap_or(b);
                rb <= ceiling && rb >= bottom
            })
            .collect()
    }

    pub fn retention_param(&self, bpw: f64, n_eff: f64) -> f64 {
        let Some(pr) = &self.ret_params else {
            return 0.0;
        };
        if bpw >= 16.0 {
            return 1.0;
        }
        if bpw <= pr.b0 {
            return 0.0;
        }
        let n = if n_eff == 0.0 { 32.0 } else { n_eff.max(1.0) };
        1.0 / (1.0 + pr.c * n.powf(-pr.alpha) * (bpw - pr.b0).powf(-pr.p))
    }

    fn fit_of<'a>(&'a self, m: &'a Model) -> &'a [(f64, f64)] {
        m.fit_curve
            .as_deref()
            .filter(|p| !p.is_empty())
            .unwrap_or(&self.fitted_points)
    }

    fn n_eff_of(&self, m: &Model) -> f64 {
        if m.fit_curve.is_some()
            && let Some(n) = m.n_eff
            && n != 0.0
        {
            return n;
        }
        32.0
    }

    fn measured_for<'a>(&'a self, m: &Model, q: Option<&Rung>) -> Option<&'a MeasuredCurve> {
        let q = q?;
        self.measured
            .get(&m.repo)?
            .iter()
            .find(|c| c.discounts && c.quant_repo == q.repo && !c.superseded.contains(&q.quant))
    }

    fn kld_for<'a>(&'a self, m: &Model, q: Option<&Rung>) -> Option<&'a MeasuredCurve> {
        let q = q?;
        let rb = rung_bpw(q).unwrap_or(0.0);
        self.kld_curves.get(&m.repo)?.iter().find(|c| {
            c.quant_repo == q.repo
                && !c.superseded.contains(&q.quant)
                && !(q.native_lossless && c.points.last().is_some_and(|&(x_last, _)| rb > x_last))
        })
    }

    fn arch_donor_for<'a>(&'a self, m: &Model, q: Option<&Rung>) -> Option<&'a ArchDonor> {
        let arch = m.arch.as_ref()?;
        let q = q?;
        let author = q.repo.split('/').next().unwrap_or("");
        if author.is_empty() {
            return None;
        }
        let list = self.arch_donors.get(&(arch.clone(), author.to_string()))?;
        let ne = self.n_eff_of(m);
        let mut best: Option<&ArchDonor> = None;
        let mut best_dist = f64::INFINITY;
        for d in list {
            if d.donor_repo == m.repo {
                continue;
            }
            let ratio = ne / d.n_eff;
            if !(1.0 / ARCH_NEFF_RATIO..=ARCH_NEFF_RATIO).contains(&ratio) {
                continue;
            }
            let dist = ratio.ln().abs();
            let better = match best {
                None => true,
                Some(b) => {
                    d.priority < b.priority
                        || (d.priority == b.priority && dist < best_dist - 1e-12)
                        || (d.priority == b.priority
                            && (dist - best_dist).abs() <= 1e-12
                            && d.donor_repo > b.donor_repo)
                }
            };
            if better {
                best = Some(d);
                best_dist = dist;
            }
        }
        best
    }

    fn curve_kind(&self, m: &Model, q: Option<&Rung>) -> &'static str {
        if self.measured_for(m, q).is_some() {
            "measured"
        } else if self.kld_for(m, q).is_some() {
            "kld"
        } else if q.is_some_and(|r| r.native_lossless) {
            "native"
        } else if self.arch_donor_for(m, q).is_some() {
            "arch"
        } else if q.is_some_and(|r| r.dynamic_mix) {
            "fitted-dynamic"
        } else {
            "fitted"
        }
    }

    fn read_kld(&self, pts: &[(f64, f64)], n_eff: f64, bpw: f64) -> f64 {
        let Some(&(x_last, y_last)) = pts.last() else {
            return 1.0;
        };
        if bpw > x_last {
            if bpw >= 16.0 || y_last >= 0.9999 {
                return 1.0;
            }
            if x_last < 15.0 {
                let f0 = self.retention_param(x_last, n_eff);
                let f = self.retention_param(bpw, n_eff);
                if f0 < 1.0 && f >= f0 {
                    let y = 1.0 - (1.0 - y_last) * (1.0 - f) / (1.0 - f0);
                    return y.clamp(y_last, 1.0);
                }
            }
            return 1.0;
        }
        interpolate(pts, bpw)
    }

    fn read_fit(&self, pts: &[(f64, f64)], n_eff: f64, bpw: f64) -> f64 {
        if !pts.is_empty() && bpw < pts[0].0 {
            self.retention_param(bpw, n_eff).min(pts[0].1)
        } else {
            interpolate(pts, bpw)
        }
    }

    fn read_measured(&self, pts: &[(f64, f64)], n_eff: f64, bpw: f64) -> f64 {
        if pts.len() >= 2 {
            let (x0, y0) = pts[pts.len() - 2];
            let (x1, y1) = pts[pts.len() - 1];
            if bpw > x0 && bpw < x1 && x1 >= 15.0 && y1 >= 0.9999 && x0 < 12.0 {
                let f0 = self.retention_param(x0, n_eff);
                let f = self.retention_param(bpw, n_eff);
                if f0 < 1.0 && f >= f0 {
                    let y = 1.0 - (1.0 - y0) * (1.0 - f) / (1.0 - f0);
                    return y.clamp(y0, 1.0);
                }
            }
        }
        interpolate(pts, bpw)
    }

    pub fn retention(&self, bpw: f64, m: &Model, q: Option<&Rung>) -> f64 {
        let n_eff = self.n_eff_of(m);
        if let Some(mine) = self.measured_for(m, q) {
            if !mine.points.is_empty() && bpw < mine.points[0].0 {
                return self
                    .read_fit(self.fit_of(m), n_eff, bpw)
                    .min(mine.points[0].1);
            }
            return self.read_measured(&mine.points, n_eff, bpw);
        }
        if let Some(kld) = self.kld_for(m, q) {
            if !kld.points.is_empty() && bpw < kld.points[0].0 {
                return self
                    .read_fit(self.fit_of(m), n_eff, bpw)
                    .min(kld.points[0].1);
            }
            return self.read_kld(&kld.points, n_eff, bpw);
        }
        if q.is_some_and(|r| r.native_lossless) {
            return 1.0;
        }
        if let Some(sib) = self.arch_donor_for(m, q) {
            if !sib.points.is_empty() && bpw < sib.points[0].0 {
                return self
                    .read_fit(self.fit_of(m), n_eff, bpw)
                    .min(sib.points[0].1);
            }
            return if sib.donor_kind == "measured" {
                self.read_measured(&sib.points, n_eff, bpw)
            } else {
                self.read_kld(&sib.points, n_eff, bpw)
            };
        }
        let eff_bpw = if q.is_some_and(|r| r.dynamic_mix) {
            dynamic_eff_bpw(bpw)
        } else {
            bpw
        };
        self.read_fit(self.fit_of(m), n_eff, eff_bpw)
    }

    pub fn retention_bpw(&self, m: &Model, q: &Rung) -> Option<f64> {
        if let Some(cb) = q.core_bpw
            && cb != 0.0
            && matches!(self.curve_kind(m, Some(q)), "fitted" | "fitted-dynamic")
        {
            return Some(cb);
        }
        rung_bpw(q)
    }

    fn by_quality<'a>(&self, list: &[&'a Rung], m: &Model) -> Vec<&'a Rung> {
        let bits = |c: &Rung| -> f64 {
            if rung_bpw(c).is_some_and(|b| b != 0.0) {
                self.retention_bpw(m, c).unwrap_or(-1.0)
            } else {
                -1.0
            }
        };
        let kept = |c: &Rung| -> f64 {
            if m.native_low_bpw || !rung_bpw(c).is_some_and(|b| b != 0.0) {
                0.0
            } else {
                self.retention(self.retention_bpw(m, c).unwrap_or(0.0), m, Some(c))
            }
        };
        let rank = |c: &Rung| -> usize {
            m.repo_order
                .iter()
                .position(|r| r == &c.repo)
                .unwrap_or(m.repo_order.len())
        };
        let base_org = m.repo.split('/').next().unwrap_or("").to_ascii_lowercase();
        let pub_tier = |c: &Rung| -> u8 {
            let org = c.repo.split('/').next().unwrap_or("").to_ascii_lowercase();
            if org == base_org || self.trusted_publishers.contains(&org) {
                2
            } else {
                1
            }
        };
        let multimodal = m
            .mod_in
            .iter()
            .any(|x| x == "image" || x == "video" || x == "audio");
        let need_mmproj = multimodal && list.iter().any(|c| c.has_mmproj);
        let mm = |c: &Rung| -> u8 { u8::from(need_mmproj && c.has_mmproj) };
        let nr = |c: &Rung| -> u8 { u8::from(m.kind == "decision" && c.native_readout) };
        let bkey = |c: &'a Rung| -> (u8, bool, &'a str) {
            if c.native_lossless {
                (c.rt_tier, true, "")
            } else {
                (c.rt_tier, false, c.quant.as_str())
            }
        };
        let mut best: HashMap<(u8, bool, &'a str), (f64, u8, f64)> = HashMap::new();
        for &c in list {
            let e = best
                .entry(bkey(c))
                .or_insert((f64::NEG_INFINITY, 0, f64::NEG_INFINITY));
            e.0 = e.0.max(kept(c));
            if c.native_lossless {
                e.1 = 1;
            }
            e.2 = e.2.max(bits(c));
        }
        let mut out = list.to_vec();
        out.sort_by(|a, b| {
            let ba = best[&bkey(a)];
            let bb = best[&bkey(b)];
            b.rt_tier
                .cmp(&a.rt_tier)
                .then_with(|| bb.0.total_cmp(&ba.0))
                .then_with(|| bb.1.cmp(&ba.1))
                .then_with(|| {
                    if a.native_lossless {
                        std::cmp::Ordering::Equal
                    } else {
                        bb.2.total_cmp(&ba.2)
                    }
                })
                .then_with(|| nr(b).cmp(&nr(a)))
                .then_with(|| mm(b).cmp(&mm(a)))
                .then_with(|| {
                    let sa = if a.speculative == Some(false) { 1 } else { 0 };
                    let sb = if b.speculative == Some(false) { 1 } else { 0 };
                    sa.cmp(&sb)
                })
                .then_with(|| pub_tier(b).cmp(&pub_tier(a)))
                .then_with(|| {
                    if a.native_lossless {
                        kept(b).total_cmp(&kept(a))
                    } else {
                        std::cmp::Ordering::Equal
                    }
                })
                .then_with(|| rank(a).cmp(&rank(b)))
                .then_with(|| {
                    if a.native_lossless {
                        a.gib
                            .unwrap_or(f64::INFINITY)
                            .total_cmp(&b.gib.unwrap_or(f64::INFINITY))
                    } else {
                        std::cmp::Ordering::Equal
                    }
                })
                .then_with(|| kept(b).total_cmp(&kept(a)))
                .then_with(|| (b.native_lossless as u8).cmp(&(a.native_lossless as u8)))
                .then_with(|| {
                    if a.native_lossless {
                        std::cmp::Ordering::Equal
                    } else {
                        bits(b).total_cmp(&bits(a))
                    }
                })
                .then_with(|| {
                    a.gib
                        .unwrap_or(f64::INFINITY)
                        .total_cmp(&b.gib.unwrap_or(f64::INFINITY))
                })
                .then_with(|| locale_cmp(&a.repo, &b.repo))
                .then_with(|| locale_cmp(&a.quant, &b.quant))
        });
        out
    }

    fn by_perf<'a>(&self, list: &[&'a Rung], m: &Model) -> Vec<&'a Rung> {
        const TIE_EPS: f64 = 1e-9;
        let qual = self.by_quality(list, m);
        let q_idx: HashMap<(*const Rung,), usize> = qual
            .iter()
            .enumerate()
            .map(|(i, &c)| ((c as *const Rung,), i))
            .collect();
        let sc: HashMap<(*const Rung,), (f64, f64, u8, f64, usize)> = list
            .iter()
            .map(|&c| {
                let bpw_rank = c.real_bpw.filter(|b| *b > 0.0);
                let perf = self
                    .perf_estimate_for_bpw(m, Some(c), None, bpw_rank)
                    .map(|p| p.tps)
                    .unwrap_or(-1.0);
                let tg = self
                    .tg_at_with_bpw(m, c, 0.0, None, bpw_rank)
                    .unwrap_or(-1.0);
                let p = self.placement(m, c, None);
                let ram = if p.ram_gib > 0.0 { 1 } else { 0 };
                let res = self.resident_gib_for(m, c).unwrap_or(f64::INFINITY)
                    + self.draft_gib(m, Some(c));
                let qi = *q_idx.get(&(c as *const Rung,)).unwrap_or(&0);
                ((c as *const Rung,), (perf, tg, ram, res, qi))
            })
            .collect();
        let cmp_desc = |a: f64, b: f64| {
            if (b - a).abs() > TIE_EPS {
                b.total_cmp(&a)
            } else {
                std::cmp::Ordering::Equal
            }
        };
        let cmp_asc = |a: f64, b: f64| {
            if (a - b).abs() > TIE_EPS {
                a.total_cmp(&b)
            } else {
                std::cmp::Ordering::Equal
            }
        };
        let mut out = list.to_vec();
        out.sort_by(|&a, &b| {
            let sa = sc[&(a as *const Rung,)];
            let sb = sc[&(b as *const Rung,)];
            cmp_desc(sa.0, sb.0)
                .then_with(|| cmp_desc(sa.1, sb.1))
                .then_with(|| sa.2.cmp(&sb.2))
                .then_with(|| cmp_asc(sa.3, sb.3))
                .then_with(|| sa.4.cmp(&sb.4))
        });
        out
    }

    fn pick_best<'a>(&self, list: &[&'a Rung], m: &Model) -> Option<&'a Rung> {
        if self.best_perf {
            self.by_perf(list, m).into_iter().next()
        } else {
            self.by_quality(list, m).into_iter().next()
        }
    }

    fn best_of<'a>(&self, m: &Model, all: &[&'a Rung]) -> Option<&'a Rung> {
        if all.is_empty() {
            return None;
        }
        if !all.iter().any(|c| c.gib.is_some_and(|g| g != 0.0)) {
            return self.by_quality(all, m).into_iter().next();
        }
        if self.budget.is_none_or(|b| b == 0.0) {
            let aff = self.affordable(m, all, Some(f64::INFINITY));
            return self
                .pick_best(&aff, m)
                .or_else(|| self.by_quality(all, m).into_iter().next());
        }
        let fits = self.affordable(m, all, None);
        self.pick_best(&fits, m)
    }

    pub fn best_rung<'a>(&self, m: &'a Model) -> Option<&'a Rung> {
        let pool = self.rung_pool(m);
        self.best_of(m, &pool)
    }

    pub fn smallest_rung<'a>(&self, m: &'a Model) -> Option<&'a Rung> {
        let all = self.rung_pool(m);
        let sized: Vec<&'a Rung> = all
            .iter()
            .copied()
            .filter(|c| c.gib.is_some_and(|g| g != 0.0))
            .collect();
        if sized.is_empty() {
            return self.by_quality(&all, m).into_iter().last();
        }
        sized.into_iter().reduce(|a, b| {
            if self.resident_gib_for(m, b).unwrap_or(f64::INFINITY)
                < self.resident_gib_for(m, a).unwrap_or(f64::INFINITY)
            {
                b
            } else {
                a
            }
        })
    }

    pub fn active_quant<'a>(&self, m: &'a Model, exp: Option<&'a Rung>) -> Option<&'a Rung> {
        match exp {
            Some(q) => Some(q),
            None => self.best_rung(m),
        }
    }

    pub fn read_quant<'a>(&self, m: &'a Model, exp: Option<&'a Rung>) -> Option<&'a Rung> {
        self.active_quant(m, exp).or_else(|| self.smallest_rung(m))
    }

    pub fn fits_budget(&self, m: &Model) -> bool {
        self.budget.is_none_or(|b| b == 0.0)
            || m.choices.is_empty()
            || self.rung_pool(m).is_empty()
            || self.best_rung(m).is_some()
    }

    pub fn fitting_quants<'a>(&self, m: &'a Model) -> Vec<&'a Rung> {
        let all = self.rung_pool(m);
        if all.is_empty() {
            return Vec::new();
        }
        if self.budget.is_none_or(|b| b == 0.0)
            || !all.iter().any(|c| c.gib.is_some_and(|g| g != 0.0))
        {
            return self.read_quant(m, None).into_iter().collect();
        }
        if !self.flags.iter().any(|f| f == "fits") {
            return self.by_quality(&all, m);
        }
        let aff = self.affordable(m, &all, None);
        self.by_quality(&aff, m)
    }

    pub fn fit_context(&self, m: &Model, exp: Option<&Rung>) -> Option<f64> {
        let budget = self.budget.filter(|b| *b != 0.0)?;
        let _ = budget;
        let q = self.active_quant(m, exp)?;
        let _qgib = q.gib.filter(|g| *g != 0.0)?;
        let p = self.placement(m, q, None);
        let res = if p.exps_nvme_gib > 0.0 {
            let w_gib = self.resident_gib_for(m, q).unwrap_or(0.0);
            let exps_gib = w_gib * self.routed_frac(m);
            let core_gib = w_gib - exps_gib;
            let min_cache_gib =
                exps_gib.min((exps_gib * MOE_NVME_MIN_CACHE_FRAC).max(MOE_NVME_MIN_CACHE_GIB));
            p.vram_gib
                .min(core_gib + (min_cache_gib - p.ram_gib).max(0.0))
        } else if p.ram_gib > 0.0 {
            p.vram_gib
        } else {
            self.resident_gib_for(m, q).unwrap_or(0.0)
        };
        let a = m.attn.as_ref()?;
        let native = m.context_native.filter(|n| *n != 0.0)?;
        let room =
            (self.usable().unwrap_or(0.0) - res - self.draft_gib(m, Some(q))) * 1024_f64.powi(3);
        if room <= 0.0 {
            return Some(0.0);
        }
        let room_per_slot = room / self.slots.max(1.0);
        let per_tok = self.kv_per_token(a);
        let ctx = if a.window != 0.0 {
            let full_win = per_tok * (a.full_layers + a.other_layers) * a.window;
            if room_per_slot < full_win {
                room_per_slot / (per_tok * (a.full_layers + a.other_layers))
            } else {
                let windowed = a.other_layers * a.window * per_tok;
                (room_per_slot - windowed) / (per_tok * a.full_layers)
            }
        } else {
            room_per_slot / (per_tok * a.full_layers)
        };
        if ctx.is_nan() {
            return Some(0.0);
        }
        Some(ctx.floor().min(native).max(0.0))
    }

    fn active_routed_share(&self, m: &Model, q: &Rung) -> f64 {
        let Some(a) = self.active_b(m).filter(|v| *v > 0.0) else {
            return 1.0;
        };
        let rf = self.routed_frac(m);
        if rf <= 0.0 {
            return 1.0;
        }
        let raw_tot = m.params_total_b.or(m.advertised_total_b).unwrap_or(a);
        let core_tot = raw_tot * (1.0 - q.lookup.unwrap_or(0.0));
        let active_exps = if core_tot > a
            && let (Some(ne), Some(ka)) = (m.experts, m.experts_active)
            && ne > 1
            && ka > 0
        {
            (core_tot * rf * (ka as f64 / ne as f64)).min(a)
        } else {
            a * rf
        };
        (active_exps / a).clamp(0.0, 1.0)
    }

    fn active_ram_share(&self, m: &Model, q: &Rung, p: &Placement) -> f64 {
        if p.ram_gib <= 0.0 {
            return 0.0;
        }
        if p.exps_ram_frac > 0.0 {
            return (self.active_routed_share(m, q) * p.exps_ram_frac).clamp(0.0, 1.0);
        }
        if p.layers_ram_frac > 0.0 {
            return p.layers_ram_frac.clamp(0.0, 1.0);
        }
        0.0
    }

    fn active_nvme_exp_share(&self, m: &Model, q: &Rung, p: &Placement) -> f64 {
        if p.exps_nvme_frac <= 0.0 {
            return 0.0;
        }
        let miss_frac = p.exps_nvme_frac.powf(MOE_LRU_ZIPF);
        (self.active_routed_share(m, q) * miss_frac).clamp(0.0, 1.0)
    }

    fn tg_at(&self, m: &Model, q: &Rung, ctx: f64) -> Option<f64> {
        self.tg_at_with(m, q, ctx, None)
    }

    fn tg_at_with(
        &self,
        m: &Model,
        q: &Rung,
        ctx: f64,
        opts: Option<&PlacementOpts>,
    ) -> Option<f64> {
        self.tg_at_with_bpw(m, q, ctx, opts, None)
    }

    fn tg_at_with_bpw(
        &self,
        m: &Model,
        q: &Rung,
        ctx: f64,
        opts: Option<&PlacementOpts>,
        bpw_override: Option<f64>,
    ) -> Option<f64> {
        if self.bandwidth == 0.0 {
            return None;
        }
        let bpw = bpw_override
            .or_else(|| rung_bpw(q))
            .or(q.real_bpw)
            .filter(|b| *b != 0.0)?;
        let a = self.active_b(m)?;
        let p = self.placement_with(m, q, None, opts);
        let vram_eff = self.bandwidth * 1e9 * self.bw_efficiency;
        let total_bytes = a * 1e9 * bpw / 8.0;
        let ram_share = self.active_ram_share(m, q, &p);
        let nvme_exp_share = self.active_nvme_exp_share(m, q, &p);
        let vram_share = (1.0 - ram_share - nvme_exp_share).max(0.0);
        let vram_bytes = total_bytes * vram_share;
        let ram_bytes = total_bytes * ram_share;
        let nvme_exp_bytes = total_bytes * nvme_exp_share;
        let kv_bytes = if ctx > 0.0 {
            self.kv_gib_one(m, ctx) * 1024_f64.powi(3)
        } else {
            0.0
        };
        let mut t = (vram_bytes + kv_bytes) / vram_eff;
        if ram_bytes > 0.0 {
            let sram_eff = (if self.sram_bw > 0.0 {
                self.sram_bw
            } else {
                90.0
            }) * 1e9
                * self.sram_efficiency;
            t += ram_bytes / sram_eff;
        }
        if nvme_exp_bytes > 0.0 {
            let nvme_eff = (if self.nvme_bw > 0.0 {
                self.nvme_bw
            } else {
                7.0
            }) * 1e9
                * self.nvme_efficiency;
            if nvme_eff > 0.0 {
                t += nvme_exp_bytes / nvme_eff;
            }
        }
        if p.nvme_gib > 0.0 {
            let nvme_eff = (if self.nvme_bw > 0.0 {
                self.nvme_bw
            } else {
                7.0
            }) * 1e9
                * self.nvme_efficiency;
            if nvme_eff > 0.0 {
                t += (NVME_LOOKUP_GB * 1e9) / nvme_eff;
            }
        }
        let y = self.draft_yield(m, Some(q));
        if t > 0.0 { Some(y / t) } else { None }
    }

    pub fn tg_tps(&self, m: &Model, exp: Option<&Rung>) -> Option<TgEstimate> {
        let q = self.active_quant(m, exp)?;
        let empty = self.tg_at(m, q, 0.0)?;
        let full = self.tg_at(m, q, self.want_ctx(m)).unwrap_or(empty);
        Some(TgEstimate {
            empty,
            full,
            draft: self.draft_yield(m, Some(q)),
            tier: self.placement(m, q, None).tier,
        })
    }

    fn pp_at(&self, m: &Model, q: Option<&Rung>, prompt_ctx: f64) -> Option<f64> {
        self.pp_at_with(m, q, prompt_ctx, None)
    }

    fn pp_at_with(
        &self,
        m: &Model,
        q: Option<&Rung>,
        prompt_ctx: f64,
        opts: Option<&PlacementOpts>,
    ) -> Option<f64> {
        if self.flops == 0.0 {
            return None;
        }
        let a = self.active_b(m)?;
        let compute_eff = self.flops * 1e12 * self.flops_efficiency;
        let mut attn_flops = 0.0;
        if prompt_ctx > 0.0
            && let (Some(g), Some(h)) = (&m.attn, m.hidden)
            && h > 0.0
        {
            let full_attn = g.full_layers * prompt_ctx;
            let win_attn = if g.window != 0.0 {
                g.other_layers * prompt_ctx.min(g.window)
            } else {
                0.0
            };
            attn_flops = 2.0 * h * (full_attn + win_attn);
        }
        let mut t = (2.0 * a * 1e9 + attn_flops) / compute_eff;
        if let Some(q) = q {
            let p = self.placement_with(m, q, None, opts);
            let ram_share = self.active_ram_share(m, q, &p);
            let nvme_exp_share = self.active_nvme_exp_share(m, q, &p);
            if ram_share > 0.0 || nvme_exp_share > 0.0 {
                let bpw = rung_bpw(q).or(q.real_bpw).unwrap_or(4.0);
                let active_bytes = a * 1e9 * bpw / 8.0;
                if ram_share > 0.0 {
                    let sram_eff = (if self.sram_bw > 0.0 {
                        self.sram_bw
                    } else {
                        90.0
                    }) * 1e9
                        * self.sram_efficiency;
                    t += ((active_bytes * ram_share) / sram_eff) / PREFILL_RAM_BATCH;
                }
                if nvme_exp_share > 0.0 {
                    let nvme_eff = (if self.nvme_bw > 0.0 {
                        self.nvme_bw
                    } else {
                        7.0
                    }) * 1e9
                        * self.nvme_efficiency;
                    if nvme_eff > 0.0 {
                        t += ((active_bytes * nvme_exp_share) / nvme_eff) / PREFILL_RAM_BATCH;
                    }
                }
            }
        }
        if t > 0.0 { Some(1.0 / t) } else { None }
    }

    pub fn pp_tps(&self, m: &Model, exp: Option<&Rung>) -> Option<f64> {
        self.pp_at(m, self.active_quant(m, exp), 0.0)
    }

    pub fn perf_estimate(&self, m: &Model, exp: Option<&Rung>) -> Option<PerfEstimate> {
        let q = self.active_quant(m, exp);
        self.perf_estimate_for(m, q, None)
    }

    pub fn perf_estimate_for(
        &self,
        m: &Model,
        q: Option<&Rung>,
        opts: Option<&PlacementOpts>,
    ) -> Option<PerfEstimate> {
        self.perf_estimate_for_bpw(m, q, opts, None)
    }

    fn perf_estimate_for_bpw(
        &self,
        m: &Model,
        q: Option<&Rung>,
        opts: Option<&PlacementOpts>,
        bpw_override: Option<f64>,
    ) -> Option<PerfEstimate> {
        if self.bandwidth == 0.0 && self.flops == 0.0 {
            return None;
        }
        let _a = self.active_b(m)?;
        let cap_ctx = m
            .context_native
            .filter(|c| *c > 0.0)
            .or_else(|| (self.min_ctx > 0.0).then_some(self.min_ctx))
            .unwrap_or(PERF_WORK_CTX);
        let prompt_tok = PERF_PROMPT.min(cap_ctx);
        let want = opts.and_then(|o| o.ctx).unwrap_or_else(|| self.want_ctx(m));
        let work_ctx = PERF_WORK_CTX.min(if want > 0.0 { want } else { cap_ctx });
        let tg_work = q.and_then(|rq| self.tg_at_with_bpw(m, rq, work_ctx, opts, bpw_override));
        let pp_prompt = self.pp_at_with(m, q, prompt_tok, opts);
        let tax = self.token_tax(m, q, bpw_override);
        let (tps, ttft, gen_sec) = match (tg_work, pp_prompt) {
            (Some(tg), Some(pp)) => {
                let tt = prompt_tok / pp;
                let gn = (PERF_GEN * tax) / tg;
                (PERF_GEN / (tt + gn), tt, gn)
            }
            (Some(tg), None) => (tg / tax, 0.0, (PERF_GEN * tax) / tg),
            (None, Some(pp)) => (pp / 16.0, prompt_tok / pp, 0.0),
            (None, None) => return None,
        };
        let tier = q
            .map(|rq| self.placement_with(m, rq, None, opts).tier)
            .unwrap_or("vram");
        Some(PerfEstimate {
            tps,
            ttft,
            gen_sec,
            tg_work,
            pp_prompt,
            prompt_tok,
            work_ctx,
            token_tax: tax,
            tier,
        })
    }

    fn token_tax(&self, m: &Model, q: Option<&Rung>, bpw_override: Option<f64>) -> f64 {
        if m.native_low_bpw {
            return 1.0;
        }
        let Some(rq) = q else {
            return 1.0;
        };
        let bpw = bpw_override
            .or_else(|| self.retention_bpw(m, rq))
            .unwrap_or(16.0);
        if bpw >= TOKEN_TAX_CEIL {
            return 1.0;
        }
        let r = self.retention(bpw, m, Some(rq));
        (1.0 + TOKEN_TAX_K * (1.0 - r).max(0.0)).min(TOKEN_TAX_MAX)
    }

    pub fn rung_keeps(&self, m: &Model, exp: Option<&Rung>) -> Option<f64> {
        if m.native_low_bpw {
            return None;
        }
        let q = self.active_quant(m, exp)?;
        let rb = rung_bpw(q).filter(|b| *b != 0.0)?;
        let _ = rb;
        let bpw = self.retention_bpw(m, q)?;
        Some(self.retention(bpw, m, Some(q)))
    }

    pub fn model_retention(&self, m: &Model, exp: Option<&Rung>) -> f64 {
        if self.effective {
            self.rung_keeps(m, exp).unwrap_or(1.0)
        } else {
            1.0
        }
    }

    fn discounted(&self, m: &Model) -> bool {
        m.facets.keys().any(|k| self.scaled_set.contains(k))
    }

    fn facet_value_with_ret(&self, m: &Model, r: f64, key: &str) -> f64 {
        let v = m.facets[key].value;
        if !self.effective || !self.scaled_set.contains(key) || r >= 1.0 {
            return v;
        }
        let sens = self.sensitivity.get(key).copied().unwrap_or(1.0);
        let fr = r.max(0.0).powf(sens);
        if fr >= 1.0 {
            return v;
        }
        match self
            .scale_map
            .get(key)
            .map(String::as_str)
            .unwrap_or("ratio")
        {
            "signed_100" => (v + 100.0) * fr - 100.0,
            "mcq4" => {
                if v > 0.25 {
                    0.25 + (v - 0.25) * fr
                } else {
                    v
                }
            }
            _ => {
                if v > 0.0 {
                    v * fr
                } else {
                    v
                }
            }
        }
    }

    fn measured_facet_value(&self, m: &Model, exp: Option<&Rung>, key: &str) -> Option<f64> {
        if !self.effective {
            return None;
        }
        let q = self.active_quant(m, exp)?;
        q.measured_facets.get(key).copied()
    }

    pub fn facet_value(&self, m: &Model, exp: Option<&Rung>, key: &str) -> f64 {
        if let Some(mv) = self.measured_facet_value(m, exp, key) {
            return mv;
        }
        let r = match exp {
            None => self
                .ret_cache
                .get(m.idx)
                .and_then(|x| *x)
                .unwrap_or_else(|| self.model_retention(m, None)),
            Some(_) => self.model_retention(m, exp),
        };
        self.facet_value_with_ret(m, r, key)
    }

    fn ensure_ret_cache(&mut self) {
        for i in 0..self.models.len() {
            if self.ret_cache[i].is_none() {
                self.ret_cache[i] = Some(self.model_retention(&self.models[i], None));
            }
        }
    }

    fn ensure_pct_cache(&mut self) {
        if self.pct_cache_ready {
            return;
        }
        self.ensure_ret_cache();
        self.pct_cache.clear();
        let mut all_keys: HashSet<String> = HashSet::new();
        for m in &self.models {
            for k in m.facets.keys() {
                if self.scaled_set.contains(k) {
                    all_keys.insert(k.clone());
                }
            }
        }
        for k in all_keys {
            let vals: Vec<f64> = self
                .models
                .iter()
                .filter(|m| m.facets.contains_key(&k))
                .map(|m| {
                    self.measured_facet_value(m, None, &k).unwrap_or_else(|| {
                        self.facet_value_with_ret(m, self.ret_cache[m.idx].unwrap_or(1.0), &k)
                    })
                })
                .collect();
            self.pct_cache.insert(k, vals);
        }
        self.pct_cache_ready = true;
    }

    fn ensure_perf_pct_cache(&mut self) {
        if self.perf_pct_ready {
            return;
        }
        self.perf_pct_cache.clear();
        for m in &self.models {
            if m.kind != "text" {
                continue;
            }
            if let Some(pe) = self.perf_estimate(m, None)
                && pe.tps.is_finite()
                && pe.tps > 0.0
            {
                self.perf_pct_cache
                    .entry(m.kind.clone())
                    .or_default()
                    .push(pe.tps);
            }
        }
        self.perf_pct_ready = true;
    }

    // decode tok/s ranks text models against each other at their active fitted
    // rung. holding exp fixed at None keeps a single model's expanded quant
    // ladder monotone in bpw and raw-mode rungs identical, while still letting
    // faster models beat slower ones on the selected hardware.
    fn derived_perf_pct(&mut self, m_idx: usize, _exp: Option<&Rung>) -> Option<f64> {
        if self.models[m_idx].kind != "text" {
            return None;
        }
        let pe = self.perf_estimate(&self.models[m_idx], None)?;
        if !pe.tps.is_finite() || pe.tps <= 0.0 {
            return None;
        }
        self.ensure_perf_pct_cache();
        let pop = self.perf_pct_cache.get(&self.models[m_idx].kind)?;
        if pop.len() < 2 {
            return None;
        }
        let below = pop.iter().filter(|&&x| x < pe.tps).count() as f64;
        let eq_n = pop.iter().filter(|&&x| x == pe.tps).count() as f64;
        Some(js_round(100.0 * (below + 0.5 * eq_n) / pop.len() as f64))
    }

    fn benchmark_cover(&mut self, m_idx: usize, exp: Option<&Rung>) -> f64 {
        let factors: Vec<(String, f64)> = self
            .weights
            .iter()
            .filter(|(k, w)| {
                **w != 0.0
                    && k.as_str() != DERIVED_PERF_KEY
                    && k.as_str() != DERIVED_EVIDENCE_KEY
                    && self.relevant(k)
                    && self.asked(&self.models[m_idx], k)
            })
            .map(|(k, w)| (k.clone(), *w))
            .collect();
        let (mut den, mut den_max) = (0.0, 0.0);
        for (key, w) in factors {
            den_max += w;
            if self.chain_pct(m_idx, exp, &key).is_some() {
                den += w;
            }
        }
        if den_max != 0.0 { den / den_max } else { 0.0 }
    }

    fn facet_pct_raw(&mut self, m_idx: usize, exp: Option<&Rung>, key: &str) -> Option<f64> {
        if key == DERIVED_PERF_KEY {
            return self.derived_perf_pct(m_idx, exp);
        }
        if key == DERIVED_EVIDENCE_KEY {
            return Some(js_round(self.benchmark_cover(m_idx, exp) * 100.0));
        }
        let f_pct = self.models[m_idx].facets.get(key)?.pct;
        if !self.effective || !self.scaled_set.contains(key) {
            return f_pct;
        }
        self.ensure_pct_cache();
        let pop = self.pct_cache.get(key)?;
        if pop.len() < 2 {
            return None;
        }
        let v = self.facet_value(&self.models[m_idx], exp, key);
        let below = pop.iter().filter(|&&x| x < v).count() as f64;
        let eq_n = pop.iter().filter(|&&x| x == v).count() as f64;
        Some(js_round(100.0 * (below + 0.5 * eq_n) / pop.len() as f64))
    }

    fn facet_pct(&mut self, m_idx: usize, exp: Option<&Rung>, key: &str) -> Option<f64> {
        if key == DERIVED_PERF_KEY || key == DERIVED_EVIDENCE_KEY {
            return self.facet_pct_raw(m_idx, exp, key);
        }
        let keys: Vec<String> = if let Some(prefix) = key.strip_suffix(".*") {
            let dot = format!("{}.", prefix);
            self.models[m_idx]
                .facets
                .keys()
                .filter(|k| k.starts_with(&dot))
                .cloned()
                .collect()
        } else if self.models[m_idx].facets.contains_key(key) {
            vec![key.to_string()]
        } else {
            Vec::new()
        };
        let mut sum = 0.0;
        let mut count = 0usize;
        for k in keys {
            if let Some(p) = self.facet_pct_raw(m_idx, exp, &k) {
                sum += p;
                count += 1;
            }
        }
        if count == 0 {
            None
        } else {
            Some(sum / count as f64)
        }
    }

    fn can(&self, m: &Model) -> HashSet<&'static str> {
        let mut out = HashSet::new();
        if m.kind == "text" {
            out.insert("text");
        }
        if m.mod_in.iter().any(|x| x == "audio") && m.mod_out.iter().any(|x| x == "text") {
            out.insert("transcribes");
        }
        if m.mod_out.iter().any(|x| x == "audio") {
            out.insert("synthesizes");
        }
        if m.mod_out.iter().any(|x| x == "image") {
            out.insert("draws");
        }
        if m.mod_out.iter().any(|x| x == "video") {
            out.insert("animates");
        }
        if m.kind == "decision" {
            out.insert("decides");
        }
        if m.kind == "diarize" {
            out.insert("diarizes");
        }
        out
    }

    fn asked(&self, m: &Model, key: &str) -> bool {
        if key == DERIVED_PERF_KEY {
            return m.kind == "text" && self.perf_estimate(m, None).is_some();
        }
        if key == DERIVED_EVIDENCE_KEY {
            return true;
        }
        let prefix = key.split('.').next().unwrap_or("");
        if let Some(need) = self.board_needs.get(prefix) {
            return self.can(m).contains(need.as_str());
        }
        let Some(have) = self.kind_facets.get(&m.kind) else {
            return false;
        };
        if let Some(pre) = key.strip_suffix(".*") {
            let dot = format!("{}.", pre);
            have.iter().any(|k| k.starts_with(&dot))
        } else {
            have.contains(key)
        }
    }

    fn asking_about(&self) -> Option<HashSet<&'static str>> {
        if self.mods.is_empty() {
            return None;
        }
        let mut out = HashSet::new();
        for k in &self.mods {
            if let Some(md) = MODALITIES.iter().find(|x| x.k == k) {
                for &c in md.about {
                    out.insert(c);
                }
            }
        }
        Some(out)
    }

    fn relevant(&self, key: &str) -> bool {
        if key == DERIVED_PERF_KEY {
            return match self.asking_about() {
                None => true,
                Some(about) => about.contains("text"),
            };
        }
        let prefix = key.split('.').next().unwrap_or("");
        let Some(need) = self.board_needs.get(prefix) else {
            return true;
        };
        match self.asking_about() {
            None => true,
            Some(about) => about.contains(need.as_str()),
        }
    }

    fn next_version(&self, key: &str) -> Option<String> {
        self.successors
            .iter()
            .find(|(a, _)| a == key)
            .map(|(_, b)| b.clone())
    }

    fn chain_of(&self, key: &str) -> Vec<String> {
        let mut head = key.to_string();
        while let Some((prev, _)) = self.successors.iter().find(|(_, b)| b == &head) {
            head = prev.clone();
        }
        let mut out = vec![head];
        while let Some(next) = self.next_version(out.last().unwrap()) {
            out.push(next);
        }
        out
    }

    fn bridges(&mut self, old: &str, now: &str) -> Option<Bridge> {
        let cache_key = format!("{}>{}", old, now);
        if let Some(cached) = self.bridge_cache.get(&cache_key) {
            return cached.clone();
        }
        let n = self.models.len();
        let mut both = Vec::new();
        for i in 0..n {
            let a = self.facet_pct(i, None, old);
            let b = self.facet_pct(i, None, now);
            if let (Some(av), Some(bv)) = (a, b) {
                both.push((av, bv));
            }
        }
        let res = if both.len() < MIN_BRIDGES {
            None
        } else {
            let mut old_s: Vec<f64> = both.iter().map(|p| p.0).collect();
            let mut now_s: Vec<f64> = both.iter().map(|p| p.1).collect();
            old_s.sort_by(|a, b| a.total_cmp(b));
            now_s.sort_by(|a, b| a.total_cmp(b));
            Some(Bridge {
                old: old_s,
                now: spread_ties(&now_s),
            })
        };
        self.bridge_cache.insert(cache_key, res.clone());
        res
    }

    fn apply_bridge(p: f64, b: &Bridge) -> f64 {
        let below = b.old.iter().filter(|&&x| x < p).count() as f64;
        let eq_n = b.old.iter().filter(|&&x| x == p).count() as f64;
        let q = (below + 0.5 * eq_n) / b.old.len() as f64;
        let at = q * (b.now.len() - 1) as f64;
        let lo = at.floor() as usize;
        let hi = (lo + 1).min(b.now.len() - 1);
        b.now[lo] + (at - lo as f64) * (b.now[hi] - b.now[lo])
    }

    fn chain_pct(&mut self, m_idx: usize, exp: Option<&Rung>, key: &str) -> Option<f64> {
        let mut p = self.facet_pct(m_idx, exp, key)?;
        let chain = self.chain_of(key);
        if let Some(tail) = chain.last()
            && tail != key
            && let Some(direct) = self.bridges(key, tail)
        {
            return Some(Self::apply_bridge(p, &direct));
        }
        let mut k = key.to_string();
        while let Some(next) = self.next_version(&k) {
            if let Some(b) = self.bridges(&k, &next) {
                p = Self::apply_bridge(p, &b);
            }
            k = next;
        }
        Some(p)
    }

    fn chain_fill(&mut self, m_idx: usize, exp: Option<&Rung>, key: &str) -> Option<f64> {
        if self.facet_pct(m_idx, exp, key).is_some() {
            return None;
        }
        let chain = self.chain_of(key);
        let mut sum = 0.0;
        let mut count = 0usize;
        for k in chain {
            if k == key {
                continue;
            }
            if let Some(p) = self.chain_pct(m_idx, exp, &k) {
                sum += p;
                count += 1;
            }
        }
        if count == 0 {
            None
        } else {
            Some(sum / count as f64)
        }
    }

    fn coding_fill(&mut self, m_idx: usize, exp: Option<&Rung>) -> Option<f64> {
        let candidate_keys: Vec<String> = self.models[m_idx]
            .facets
            .keys()
            .filter(|k| {
                self.code_set.contains(*k) && !k.starts_with("openevals.") && self.relevant(k)
            })
            .cloned()
            .collect();
        let mut boards: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for key in candidate_keys {
            if self.facet_pct(m_idx, exp, &key).is_none() {
                continue;
            }
            if let Some(cp) = self.chain_pct(m_idx, exp, &key) {
                let b = key.split('.').next().unwrap_or("").to_string();
                boards.entry(b).or_default().push(cp);
            }
        }
        if boards.is_empty() {
            return None;
        }
        let sum_means: f64 = boards
            .values()
            .map(|ps| ps.iter().sum::<f64>() / ps.len() as f64)
            .sum();
        let own = sum_means / boards.len() as f64;
        Some((own + SHRINK_PRIOR) / 2.0)
    }

    pub fn score(&mut self, m_idx: usize, exp: Option<&Rung>) -> ScoreResult {
        if exp.is_none()
            && let Some(cached) = &self.score_cache[m_idx]
        {
            return cached.clone();
        }
        let w_perf = self
            .weights
            .get(DERIVED_PERF_KEY)
            .copied()
            .filter(|&w| {
                w > 0.0
                    && self.relevant(DERIVED_PERF_KEY)
                    && self.asked(&self.models[m_idx], DERIVED_PERF_KEY)
            })
            .unwrap_or(0.0);
        let w_ev = self
            .weights
            .get(DERIVED_EVIDENCE_KEY)
            .copied()
            .filter(|&w| w > 0.0)
            .unwrap_or(0.0);
        let factors: Vec<(String, f64)> = self
            .weights
            .iter()
            .filter(|(k, w)| {
                **w != 0.0
                    && k.as_str() != DERIVED_PERF_KEY
                    && k.as_str() != DERIVED_EVIDENCE_KEY
                    && self.relevant(k)
                    && self.asked(&self.models[m_idx], k)
            })
            .map(|(k, w)| (k.clone(), *w))
            .collect();
        let fill_val = self.coding_fill(m_idx, exp);
        let (mut num, mut den, mut den_max, mut filled) = (0.0, 0.0, 0.0, 0.0);
        let (mut have, mut want) = (0usize, 0usize);
        let mut board = Vec::new();
        for (key, w) in factors {
            want += 1;
            den_max += w;
            let p = self.chain_pct(m_idx, exp, &key);
            let version = self.chain_fill(m_idx, exp, &key);
            if let Some(pv) = p {
                have += 1;
                num += w * pv;
                den += w;
                if self.models[m_idx]
                    .facets
                    .get(&key)
                    .and_then(|f| f.cohort_from.as_deref())
                    == Some("board")
                {
                    board.push(key);
                }
            } else if let Some(vv) = version {
                num += w * vv;
                filled += w;
            } else if let Some(fv) = fill_val
                && self.code_set.contains(&key)
            {
                num += w * fv;
                filled += w;
            }
        }
        let cover = if den_max != 0.0 { den / den_max } else { 0.0 };
        let res = if den_max == 0.0 && w_perf > 0.0 {
            if let Some(pp) = self.facet_pct(m_idx, exp, DERIVED_PERF_KEY) {
                ScoreResult {
                    value: Some(pp),
                    have: 1,
                    want: 1,
                    cover: 1.0,
                    provisional: false,
                    board: Vec::new(),
                }
            } else {
                ScoreResult {
                    value: None,
                    have: 0,
                    want: 1,
                    cover: 0.0,
                    provisional: false,
                    board: Vec::new(),
                }
            }
        } else if den == 0.0 || cover < COVER_FLOOR {
            ScoreResult {
                value: None,
                have,
                want,
                cover,
                provisional: false,
                board: Vec::new(),
            }
        } else {
            let k = SHRINK_LAMBDA * (den_max - den - filled);
            let mut total_num = num + k * SHRINK_PRIOR;
            let mut total_den = den + filled + k;
            if w_perf > 0.0
                && let Some(pp) = self.facet_pct(m_idx, exp, DERIVED_PERF_KEY)
            {
                total_num += w_perf * pp;
                total_den += w_perf;
            }
            if w_ev > 0.0 {
                total_num += w_ev * (cover * 100.0);
                total_den += w_ev;
            }
            ScoreResult {
                value: Some(total_num / total_den),
                have,
                want,
                cover,
                provisional: !board.is_empty(),
                board,
            }
        };
        if exp.is_none() {
            self.score_cache[m_idx] = Some(res.clone());
        }
        res
    }

    fn mod_matches(&self, m: &Model, k: &str) -> bool {
        let has_in = |x: &str| m.mod_in.iter().any(|v| v == x);
        let has_out = |x: &str| m.mod_out.iter().any(|v| v == x);
        match k {
            "text" => m.kind == "text",
            "any2t" => has_out("text"),
            "t2t" => m.kind == "text" && !has_in("image") && !has_in("audio"),
            "v2t" => m.kind == "text" && has_in("image"),
            "a2t" => has_in("audio") && has_out("text"),
            "t2a" => has_out("audio"),
            "t2i" => has_out("image"),
            "t2v" => has_out("video"),
            "t2e" => has_out("embeddings"),
            "decision" => m.kind == "decision" || m.has_decides,
            "diar" => m.kind == "diarize",
            "post" => m.kind == "post",
            "mt" => m.kind == "translate",
            "sound" => m.kind == "sound",
            "audio" => m.kind == "audio",
            "detect" => m.kind == "detect",
            _ => false,
        }
    }

    fn in_modality(&self, m: &Model) -> bool {
        self.mods.is_empty() || self.mods.iter().any(|k| self.mod_matches(m, k))
    }

    fn fits_params(&self, m: &Model) -> bool {
        if self.min_params.is_none() && self.max_params.is_none() {
            return true;
        }
        let Some(tp) = m.params_total_b else {
            return false;
        };
        self.min_params.is_none_or(|lo| tp >= lo) && self.max_params.is_none_or(|hi| tp <= hi)
    }

    fn params_band(&self) -> String {
        let fmt_b = |v: f64| {
            if (v - v.trunc()).abs() < 1e-9 {
                format!("{}", v as i64)
            } else {
                format!("{}", v)
            }
        };
        match (self.min_params, self.max_params) {
            (Some(lo), Some(hi)) => format!("{}-{}b", fmt_b(lo), fmt_b(hi)),
            (Some(lo), None) => format!("at least {}b", fmt_b(lo)),
            (None, Some(hi)) => format!("at most {}b", fmt_b(hi)),
            (None, None) => String::new(),
        }
    }

    fn runs_under_filter(&self, m: &Model) -> bool {
        let picked: Vec<&String> = m
            .engines
            .iter()
            .filter(|e| self.engines.contains(*e))
            .collect();
        if picked.is_empty() {
            return false;
        }
        if m.choices.is_empty() {
            return true;
        }
        let is_checkpoint = |e: &str| {
            if e == "gufo" {
                m.gufo_rungs.is_empty()
            } else {
                !self
                    .runtimes
                    .iter()
                    .find(|r| r.k == e)
                    .map(|r| r.gguf)
                    .unwrap_or(true)
            }
        };
        picked.iter().any(|e| is_checkpoint(e)) || !self.rung_pool(m).is_empty()
    }

    fn flag_matches(&self, m: &Model, k: &str) -> bool {
        match k {
            "draft" => !m.spec_type.is_empty(),
            "think" => m.think_knob,
            "fim" => m.infill_trained,
            "clone" | "design" | "stream" => m.speech_features.iter().any(|s| s == k),
            "fits" => self.fits_budget(m),
            _ => true,
        }
    }

    pub fn visible_indices(&self) -> Vec<usize> {
        let q = self.q.trim().to_lowercase();
        self.models
            .iter()
            .filter(|m| {
                if !q.is_empty() && !m.haystack.contains(&q) {
                    return false;
                }
                if !self.pubs.is_empty() && !self.pubs.contains(&m.publisher) {
                    return false;
                }
                if !self.in_modality(m) {
                    return false;
                }
                if !self.fits_params(m) {
                    return false;
                }
                if !self.engines.is_empty() && !self.runs_under_filter(m) {
                    return false;
                }
                if !self.filter_licenses.is_empty()
                    && !self.filter_licenses.contains(&m.license_tier)
                {
                    return false;
                }
                for f in &self.flags {
                    if !self.flag_matches(m, f) {
                        return false;
                    }
                }
                true
            })
            .map(|m| m.idx)
            .collect()
    }

    pub fn shown_columns(&self) -> Vec<String> {
        self.order
            .iter()
            .filter(|k| {
                if self.hidden.contains(k.as_str()) {
                    return false;
                }
                match k.as_str() {
                    "tg" => self.bandwidth != 0.0,
                    "pp" => self.flops != 0.0,
                    "perf" => self.bandwidth != 0.0 || self.flops != 0.0,
                    _ => true,
                }
            })
            .cloned()
            .collect()
    }

    pub fn ranked_rows(&mut self) -> Vec<RankedRow> {
        let vis = self.visible_indices();
        let mut rows: Vec<RankedRow> = Vec::new();
        for idx in vis {
            if self.all_quants {
                let qs: Vec<Rung> = self
                    .fitting_quants(&self.models[idx])
                    .into_iter()
                    .cloned()
                    .collect();
                if qs.len() >= 2 {
                    for q in qs {
                        let s = self.score(idx, Some(&q));
                        rows.push(RankedRow {
                            model_idx: idx,
                            expanded_quant: Some(q),
                            rank: 0,
                            score: s,
                        });
                    }
                    continue;
                }
            }
            let s = self.score(idx, None);
            rows.push(RankedRow {
                model_idx: idx,
                expanded_quant: None,
                rank: 0,
                score: s,
            });
        }
        let sort_k = col_def(&self.sort_k).map(|c| c.k).unwrap_or("score");
        let is_num = col_def(sort_k).is_some_and(|c| c.num);
        let dir = self.sort_dir;
        let sort_keys: Vec<(usize, Value)> = rows
            .iter()
            .enumerate()
            .map(|(i, r)| (i, self.col_value(r, sort_k)))
            .collect();
        let mut perm: Vec<usize> = (0..rows.len()).collect();
        perm.sort_by(|&ai, &bi| {
            let va = &sort_keys[ai].1;
            let vb = &sort_keys[bi].1;
            let primary = if is_num {
                let x = va.as_f64().unwrap_or(0.0);
                let y = vb.as_f64().unwrap_or(0.0);
                x.total_cmp(&y)
            } else {
                let x = va.as_str().unwrap_or("");
                let y = vb.as_str().unwrap_or("");
                locale_cmp(x, y)
            };
            let directed = if dir < 0 { primary.reverse() } else { primary };
            directed
                .then_with(|| {
                    locale_cmp(
                        &self.models[rows[ai].model_idx].short,
                        &self.models[rows[bi].model_idx].short,
                    )
                })
                .then_with(|| {
                    let gb = rows[bi]
                        .expanded_quant
                        .as_ref()
                        .and_then(|q| q.gib)
                        .unwrap_or(0.0);
                    let ga = rows[ai]
                        .expanded_quant
                        .as_ref()
                        .and_then(|q| q.gib)
                        .unwrap_or(0.0);
                    gb.total_cmp(&ga)
                })
        });
        let mut out: Vec<RankedRow> = perm
            .into_iter()
            .enumerate()
            .map(|(pos, i)| {
                let mut r = rows[i].clone();
                r.rank = pos + 1;
                r
            })
            .collect();
        // rank column reads r.rank which was set above
        if sort_k == "rank" {
            for (pos, r) in out.iter_mut().enumerate() {
                r.rank = pos + 1;
            }
        }
        out
    }

    pub fn col_value(&self, row: &RankedRow, k: &str) -> Value {
        let m = &self.models[row.model_idx];
        let exp = row.expanded_quant.as_ref();
        let fval = |key: &str| -> Value {
            if m.facets.contains_key(key) {
                json!(self.facet_value(m, exp, key))
            } else {
                json!(-1)
            }
        };
        match k {
            "rank" => json!(row.rank),
            "short" => json!(m.short),
            "score" => row
                .score
                .value
                .map(|v| json!(v))
                .unwrap_or_else(|| json!(-1)),
            "evidence" => json!(row.score.cover),
            "kind" => json!(m.kind),
            "params" => m
                .params_total_b
                .map(|v| json!(v))
                .unwrap_or_else(|| json!(-1)),
            "active" => self
                .active_b(m)
                .map(|v| json!(v))
                .unwrap_or_else(|| json!(-1)),
            "experts" => m.experts.map(|v| json!(v)).unwrap_or_else(|| json!(-1)),
            "ctx" => self
                .train_ctx(m)
                .map(|v| json!(v))
                .unwrap_or_else(|| json!(-1)),
            "extctx" => m
                .context_native
                .map(|v| json!(v))
                .unwrap_or_else(|| json!(-1)),
            "fitctx" => self
                .fit_context(m, exp)
                .map(|v| json!(v))
                .unwrap_or_else(|| json!(-1)),
            "quant" => json!(
                self.read_quant(m, exp)
                    .map(|q| q.quant.as_str())
                    .unwrap_or("")
            ),
            "size" => match self.read_quant(m, exp) {
                Some(q) => {
                    let p = self.placement(m, q, None);
                    let res = if p.exps_nvme_gib > 0.0 {
                        Some(p.vram_gib + p.ram_gib)
                    } else {
                        self.resident_gib_for(m, q)
                    };
                    match res {
                        Some(g) => json!(g + self.draft_gib(m, Some(q))),
                        None => Value::Null,
                    }
                }
                None => json!(-1),
            },
            "kv" => json!(self.kv_gib(m, self.want_ctx(m))),
            "keeps" => {
                if self.discounted(m) {
                    self.rung_keeps(m, exp)
                        .map(|v| json!(v))
                        .unwrap_or_else(|| json!(-1))
                } else {
                    json!(-1)
                }
            }
            "bpw" => self
                .read_quant(m, exp)
                .and_then(|q| q.bpw)
                .map(|v| json!(v))
                .unwrap_or_else(|| json!(-1)),
            "perf" => self
                .perf_estimate(m, exp)
                .map(|p| json!(p.tps))
                .unwrap_or_else(|| json!(-1)),
            "tg" => self
                .tg_tps(m, exp)
                .map(|t| json!(t.empty))
                .unwrap_or_else(|| json!(-1)),
            "pp" => self
                .pp_tps(m, exp)
                .map(|v| json!(v))
                .unwrap_or_else(|| json!(-1)),
            "scicode" => fval("aa4.scicode"),
            "tbench" => fval("aa4.terminalbench"),
            "gbench" => fval("gbench.agentic"),
            "swe" => fval("swerebench.resolved"),
            "arena" => fval("lmarena.rating"),
            "community" => fval("community.reddit-localllama"),
            "langs" => json!(m.languages.first().map(String::as_str).unwrap_or("")),
            "bestfor" => json!(m.best_for.first().map(String::as_str).unwrap_or("")),
            "think" => {
                if !m.think_accepts.is_empty() {
                    json!(m.think_accepts.join(" / "))
                } else if m.think_knob {
                    json!("off / on")
                } else {
                    json!("")
                }
            }
            "infill" => json!(m.infill_status),
            "profiles" => json!(m.profiles.join(",")),
            "spec" => json!(m.spec_type),
            "license" => json!(m.license_id.as_deref().unwrap_or("")),
            "downloads" => m.downloads.map(|v| json!(v)).unwrap_or_else(|| json!(-1)),
            "repo" => json!(m.repo),
            "updated" => json!(m.updated.as_deref().unwrap_or("")),
            _ => Value::Null,
        }
    }

    pub fn col_text(&self, row: &RankedRow, k: &str) -> String {
        let m = &self.models[row.model_idx];
        let exp = row.expanded_quant.as_ref();
        let ftext = |key: &str, digits: usize| -> String {
            if !m.facets.contains_key(key) {
                "-".to_string()
            } else {
                fmt_num(self.facet_value(m, exp, key), digits)
            }
        };
        let s = match k {
            "rank" => format!("{}", row.rank),
            "short" => {
                let sub = exp
                    .map(|q| q.quant.as_str())
                    .unwrap_or(m.publisher.as_str());
                format!("{} {}", m.short, sub).trim().to_string()
            }
            "score" => match row.score.value {
                Some(v) => fmt_num(v, 0),
                None => "-".to_string(),
            },
            "evidence" => fmt_pct(row.score.cover),
            "kind" => m.kind.clone(),
            "params" => {
                let p = m.params_total_b.filter(|v| *v != 0.0);
                let adv = m.advertised_total_b.filter(|v| *v != 0.0);
                match (p, adv) {
                    (None, None) => "-".to_string(),
                    _ => {
                        let shown = p.or(adv).unwrap_or(0.0);
                        let off = match (p, adv) {
                            (Some(pv), Some(av)) => (pv - av).abs() / av > 0.03,
                            _ => false,
                        };
                        if off {
                            format!("{}b *", fmt_round1(shown))
                        } else {
                            format!("{}b", fmt_round1(shown))
                        }
                    }
                }
            }
            "active" => match self.active_b(m) {
                Some(a) => format!("{}b", fmt_round1(a)),
                None => "-".to_string(),
            },
            "experts" => {
                if let Some(e) = m.experts.filter(|v| *v != 0) {
                    match m.experts_active.filter(|v| *v != 0) {
                        Some(a) => format!("{} / {}", a, e),
                        None => format!("{}", e),
                    }
                } else {
                    let act = self.active_b(m).filter(|v| *v != 0.0);
                    let total = m.params_total_b.filter(|v| *v != 0.0);
                    if let (Some(a), Some(t)) = (act, total)
                        && a < t * 0.9
                    {
                        "?".to_string()
                    } else {
                        "dense".to_string()
                    }
                }
            }
            "ctx" => {
                let lbl = fmt_ctx(self.train_ctx(m));
                if lbl.is_empty() { "-".to_string() } else { lbl }
            }
            "extctx" => {
                let lbl = fmt_ctx(m.context_native);
                if lbl.is_empty() { "-".to_string() } else { lbl }
            }
            "fitctx" => {
                if self.budget.is_none_or(|b| b == 0.0) {
                    "-".to_string()
                } else {
                    match self.fit_context(m, exp) {
                        Some(c) => fmt_ctx(Some(c)),
                        None => "-".to_string(),
                    }
                }
            }
            "quant" => match self.read_quant(m, exp) {
                None => {
                    if !m.choices.is_empty() && self.rung_pool(m).is_empty() {
                        "no runtime".to_string()
                    } else {
                        "-".to_string()
                    }
                }
                Some(q) => {
                    let author = q.repo.split('/').next().unwrap_or("");
                    let tag = q
                        .rt_tag
                        .as_deref()
                        .map(|t| format!(" [{}]", t))
                        .unwrap_or_default();
                    format!("{} {}{}", q.quant, author, tag).trim().to_string()
                }
            },
            "size" => match self.read_quant(m, exp) {
                Some(q) if q.gib.is_some() => {
                    let d = self.draft_gib(m, Some(q));
                    let p = self.placement(m, q, None);
                    let res = if p.exps_nvme_gib > 0.0 {
                        p.vram_gib + p.ram_gib
                    } else {
                        self.resident_gib_for(m, q).unwrap_or(0.0)
                    };
                    let l = p.nvme_gib;
                    let mut s = fmt_num(res + d, 1);
                    if d != 0.0 {
                        s.push_str(" +d");
                    }
                    if l != 0.0 {
                        s.push_str(" -l");
                    }
                    if p.exps_nvme_gib > 0.0 {
                        s.push_str(" -lru");
                    }
                    if p.ram_gib > 0.0 {
                        s.push_str(" +ram");
                    }
                    s
                }
                _ => "-".to_string(),
            },
            "kv" => {
                if self.min_ctx == 0.0 {
                    "-".to_string()
                } else if m.attn.is_none() {
                    "?".to_string()
                } else {
                    fmt_num(self.kv_gib(m, self.want_ctx(m)), 1)
                }
            }
            "keeps" => {
                if !self.discounted(m) {
                    "-".to_string()
                } else if m.native_low_bpw {
                    "exempt".to_string()
                } else {
                    match self.rung_keeps(m, exp) {
                        Some(k) => format!("{}%", fmt_num(k * 100.0, 1)),
                        None => "-".to_string(),
                    }
                }
            }
            "bpw" => match self.read_quant(m, exp).and_then(|q| q.bpw) {
                Some(b) => fmt_num(b, 2),
                None => "-".to_string(),
            },
            "perf" => match self.perf_estimate(m, exp) {
                None => {
                    if self.bandwidth != 0.0 || self.flops != 0.0 {
                        "?".to_string()
                    } else {
                        "-".to_string()
                    }
                }
                Some(p) => {
                    let badge = if p.tier == "nvme-lru" {
                        " lru"
                    } else if p.tier == "hybrid" || p.tier == "split" {
                        " ram"
                    } else if p.tier == "vram+nvme" {
                        " nvme"
                    } else {
                        ""
                    };
                    format!("~{}{}", fmt_tps(p.tps), badge)
                }
            },
            "tg" => match self.tg_tps(m, exp) {
                None => {
                    if self.bandwidth != 0.0 {
                        "?".to_string()
                    } else {
                        "-".to_string()
                    }
                }
                Some(t) => {
                    if t.full < t.empty * 0.85 {
                        format!("~{} {}", fmt_tps(t.empty), fmt_tps(t.full))
                    } else {
                        format!("~{}", fmt_tps(t.empty))
                    }
                }
            },
            "pp" => match self.pp_tps(m, exp) {
                None => {
                    if self.flops != 0.0 {
                        "?".to_string()
                    } else {
                        "-".to_string()
                    }
                }
                Some(v) => format!("~{}", fmt_tps(v)),
            },
            "scicode" => ftext("aa4.scicode", 1),
            "tbench" => ftext("aa4.terminalbench", 1),
            "gbench" => ftext("gbench.agentic", 3),
            "swe" => ftext("swerebench.resolved", 1),
            "arena" => ftext("lmarena.rating", 0),
            "community" => match m.facets.get("community.reddit-localllama") {
                None => "-".to_string(),
                Some(f) => {
                    let ment = f.mentions.map(|v| v.to_string()).unwrap_or_default();
                    match f.approval {
                        Some(a) => format!("{} {}%", ment, a),
                        None => ment,
                    }
                }
            },
            "langs" => {
                let s = m
                    .languages
                    .iter()
                    .take(3)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" ");
                if s.is_empty() { "-".to_string() } else { s }
            }
            "bestfor" => {
                let s = m
                    .best_for
                    .iter()
                    .take(2)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ");
                if s.is_empty() { "-".to_string() } else { s }
            }
            "think" => {
                if !m.think_knob {
                    "none".to_string()
                } else {
                    let lv = if m.think_kind == "boolean" {
                        "off / on".to_string()
                    } else {
                        m.think_accepts.join(" / ")
                    };
                    if !m.think_has_default {
                        format!("{} ?", lv).trim().to_string()
                    } else {
                        lv
                    }
                }
            }
            "infill" => {
                if m.infill_status.is_empty() {
                    "-".to_string()
                } else {
                    m.infill_status.clone()
                }
            }
            "profiles" => {
                if m.profiles.is_empty() {
                    "-".to_string()
                } else {
                    m.profiles.join(" ")
                }
            }
            "spec" => {
                let mut out = m.spec_type.clone();
                if let Some(n) = m.spec_n_max.filter(|v| *v > 0) {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(&format!("n{}", n));
                }
                out
            }
            "license" => format!(
                "{} {}",
                m.license_id.as_deref().unwrap_or("-"),
                m.license_tier
            ),
            "downloads" => match m.downloads.filter(|d| *d != 0) {
                Some(d) => fmt_comma(d),
                None => "-".to_string(),
            },
            "repo" => m.repo.clone(),
            "updated" => m.updated.clone().unwrap_or_else(|| "-".to_string()),
            _ => String::new(),
        };
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn filter_counts(&self) -> Vec<FilterCount> {
        let total = self.models.len();
        let mut out = Vec::new();
        let q_trim = self.q.trim();
        if !q_trim.is_empty() {
            let ql = q_trim.to_lowercase();
            let kept = self
                .models
                .iter()
                .filter(|m| m.haystack.contains(&ql))
                .count();
            out.push(FilterCount {
                k: "search".to_string(),
                t: q_trim.to_string(),
                dropped: total - kept,
            });
        }
        if !self.mods.is_empty() {
            let kept = self.models.iter().filter(|m| self.in_modality(m)).count();
            out.push(FilterCount {
                k: "modality".to_string(),
                t: self.mods.join(","),
                dropped: total - kept,
            });
        }
        if !self.engines.is_empty() {
            let kept = self
                .models
                .iter()
                .filter(|m| m.engines.iter().any(|e| self.engines.contains(e)))
                .count();
            out.push(FilterCount {
                k: "engine".to_string(),
                t: self.engines.join(","),
                dropped: total - kept,
            });
        }
        if self.min_params.is_some() || self.max_params.is_some() {
            let kept = self.models.iter().filter(|m| self.fits_params(m)).count();
            out.push(FilterCount {
                k: "params".to_string(),
                t: self.params_band(),
                dropped: total - kept,
            });
        }
        if !self.pubs.is_empty() {
            let kept = self
                .models
                .iter()
                .filter(|m| self.pubs.contains(&m.publisher))
                .count();
            out.push(FilterCount {
                k: "publisher".to_string(),
                t: self.pubs.join(","),
                dropped: total - kept,
            });
        }
        if !self.filter_licenses.is_empty() {
            let kept = self
                .models
                .iter()
                .filter(|m| self.filter_licenses.contains(&m.license_tier))
                .count();
            out.push(FilterCount {
                k: "license".to_string(),
                t: self.filter_licenses.join(","),
                dropped: total - kept,
            });
        }
        for fk in &self.flags {
            if let Some(flag) = FLAGS.iter().find(|f| f.k == fk) {
                let kept = self
                    .models
                    .iter()
                    .filter(|m| self.flag_matches(m, fk))
                    .count();
                out.push(FilterCount {
                    k: fk.clone(),
                    t: flag.t.to_string(),
                    dropped: total - kept,
                });
            }
        }
        out.sort_by_key(|a| std::cmp::Reverse(a.dropped));
        out
    }

    pub fn hardware_json(&self) -> Value {
        let mut off = self.offload.clone();
        off.sort();
        json!({
            "budget": self.budget,
            "reserve": self.reserve,
            "sram": self.sram,
            "fitMode": self.fit_mode,
            "offload": off,
            "minCtx": self.min_ctx,
            "slots": self.slots as i64,
            "cap": self.cap,
            "floor": self.floor,
            "effective": self.effective,
            "lazy": self.lazy,
            "bandwidth": self.bandwidth,
            "sramBw": self.sram_bw,
            "nvmeBw": self.nvme_bw,
            "flops": self.flops,
        })
    }

    pub fn vocabulary_json(&self) -> Value {
        let mut engines: Vec<String> = self
            .models
            .iter()
            .flat_map(|m| m.engines.iter().cloned())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        engines.sort();
        let mut publishers: Vec<String> = self
            .models
            .iter()
            .map(|m| m.publisher.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        publishers.sort();
        let renamed_mods: Map<String, Value> = MOD_RENAMED
            .iter()
            .map(|(k, v)| ((*k).to_string(), json!(v)))
            .collect();
        json!({
            "columns": COLUMNS.iter().map(|c| json!({
                "k": c.k, "t": c.t, "num": c.num, "help": c.help
            })).collect::<Vec<_>>(),
            "modalities": MODALITIES.iter().map(|m| json!({
                "k": m.k, "t": m.t, "help": m.help
            })).collect::<Vec<_>>(),
            "renamed": {"modalities": renamed_mods},
            "flags": FLAGS.iter().map(|f| json!({
                "k": f.k, "t": f.t, "help": f.help
            })).collect::<Vec<_>>(),
            "presets": self.presets.iter().map(|p| json!({
                "k": p.k, "t": p.t
            })).collect::<Vec<_>>(),
            "hardware_presets": self.hw_presets.iter().map(|p| json!({
                "k": p.k, "t": p.label
            })).collect::<Vec<_>>(),
            "engines": engines,
            "publishers": publishers,
            "caps": self.caps.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(),
            "floors": self.floors.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(),
            "fit_modes": ["vram", "hybrid", "any-ram", "all"],
            "offloads": ["lookup", "experts", "experts-nvme", "layers", "components"],
            "licenses": self.licenses.iter().map(|l| json!({
                "k": l.k, "t": l.t, "help": l.help
            })).collect::<Vec<_>>(),
        })
    }

    /// full query response matching `scripts/aimbot --json`.
    pub fn query_json(&mut self, columns: &[String]) -> Value {
        let keys: Vec<String> = if columns.is_empty() {
            self.shown_columns()
        } else {
            columns.to_vec()
        };
        let ranked = self.ranked_rows();
        let matched = self.visible_indices().len();
        let rows: Vec<Value> = ranked
            .iter()
            .map(|row| {
                let m = &self.models[row.model_idx];
                let exp = row.expanded_quant.as_ref();
                let rq = self.read_quant(m, exp);
                let fits = self.active_quant(m, exp).is_some();
                let mut obj = Map::new();
                obj.insert("repo".into(), json!(m.repo));
                obj.insert(
                    "rung".into(),
                    match rq {
                        Some(q) => json!({
                            "repo": q.repo,
                            "quant": q.quant,
                            "file": q.file,
                            "gib": q.gib,
                            "bpw": q.bpw,
                            "fits": fits,
                        }),
                        None => Value::Null,
                    },
                );
                for k in &keys {
                    if col_def(k).is_none() {
                        continue;
                    }
                    obj.insert(
                        k.clone(),
                        json!({
                            "value": self.col_value(row, k),
                            "text": self.col_text(row, k),
                        }),
                    );
                }
                Value::Object(obj)
            })
            .collect();
        let filters: Vec<Value> = self
            .filter_counts()
            .into_iter()
            .map(|f| json!({"k": f.k, "t": f.t, "dropped": f.dropped}))
            .collect();
        json!({
            "vocab": self.vocabulary_json(),
            "keys": keys,
            "rows": rows,
            "hardware": self.hardware_json(),
            "filters": filters,
            "total": self.models.len(),
            "matched": matched,
        })
    }

    fn model_by_repo(&self, repo: &str) -> Option<&Model> {
        self.repo_idx.get(repo).map(|&i| &self.models[i])
    }

    fn resolve_rung<'a>(&self, m: &'a Model, v: Option<&Value>) -> Option<&'a Rung> {
        let obj = v?.as_object()?;
        let repo = obj.get("repo").and_then(Value::as_str)?;
        let quant = obj.get("quant").and_then(Value::as_str)?;
        let file = obj.get("file").and_then(Value::as_str).unwrap_or("");
        if !file.is_empty()
            && let Some(r) = m
                .choices
                .iter()
                .find(|r| r.repo == repo && r.quant == quant && r.file == file)
        {
            return Some(r);
        }
        m.choices
            .iter()
            .find(|r| r.repo == repo && r.quant == quant)
    }

    fn resolve_rung_or_synth<'a>(
        &self,
        m: &'a Model,
        v: Option<&Value>,
    ) -> Option<std::borrow::Cow<'a, Rung>> {
        if let Some(r) = self.resolve_rung(m, v) {
            return Some(std::borrow::Cow::Borrowed(r));
        }
        let obj = v?.as_object()?;
        let gib = obj
            .get("gib")
            .and_then(Value::as_f64)
            .filter(|g| *g > 0.0)?;
        Some(std::borrow::Cow::Owned(Rung {
            repo: obj
                .get("repo")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            quant: obj
                .get("quant")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            file: obj
                .get("file")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            gib: Some(gib),
            lookup_gib: None,
            bpw: obj.get("bpw").and_then(Value::as_f64),
            real_bpw: None,
            core_bpw: None,
            lookup: None,
            dynamic_mix: false,
            native_lossless: false,
            has_mmproj: false,
            native_readout: false,
            rt_tier: 4,
            speculative: None,
            draft_gib: 0.0,
            crispasr_backend: None,
            engines_only: None,
            engines_not: Vec::new(),
            rt_tag: None,
            measured_facets: BTreeMap::new(),
        }))
    }

    fn rung_ref(r: &Rung) -> Value {
        json!({"repo": r.repo, "quant": r.quant, "file": r.file})
    }

    fn placement_json(p: &Placement) -> Value {
        json!({
            "fits": p.fits,
            "tier": p.tier,
            "vramGib": p.vram_gib,
            "ramGib": p.ram_gib,
            "nvmeGib": p.nvme_gib,
            "expsRamFrac": p.exps_ram_frac,
            "expsNvmeGib": p.exps_nvme_gib,
            "expsNvmeFrac": p.exps_nvme_frac,
            "layersRamFrac": p.layers_ram_frac,
            "nCpuMoe": p.n_cpu_moe,
            "cpuMoe": p.cpu_moe,
            "ngl": p.ngl,
            "cpuOffloadGb": p.cpu_offload_gb,
            "offloadToCpu": p.offload_to_cpu,
        })
    }

    fn score_json(s: &ScoreResult) -> Value {
        json!({
            "value": s.value,
            "have": s.have,
            "want": s.want,
            "cover": s.cover,
            "provisional": s.provisional,
            "board": s.board,
        })
    }

    /// replace or remove measured sweeps for one model (used by synthetic tests).
    pub fn wasm_set_measured(&mut self, repo: &str, curves: Option<&Value>) {
        match curves.and_then(Value::as_array) {
            Some(list) => {
                let parsed: Vec<MeasuredCurve> = list
                    .iter()
                    .enumerate()
                    .map(|(src_idx, c)| MeasuredCurve {
                        src_idx,
                        quant_repo: c
                            .get("quant_repo")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        discounts: c.get("discounts").and_then(Value::as_bool).unwrap_or(false),
                        is_openevals_score: c
                            .get("metric")
                            .and_then(Value::as_str)
                            .is_some_and(|s| s.to_ascii_lowercase().contains("openevals")),
                        superseded: str_list(c.get("ref").and_then(|r| r.get("superseded")))
                            .into_iter()
                            .collect(),
                        points: monotone(&points_list(c.get("points"))),
                    })
                    .collect();
                self.measured.insert(repo.to_string(), parsed);
            }
            None => {
                self.measured.remove(repo);
            }
        }
        self.arch_donors = Self::build_arch_donors(&self.models, &self.measured, &self.kld_curves);
        self.clear_caches();
    }

    pub fn wasm_best_rung(&self, repo: &str) -> Value {
        self.model_by_repo(repo)
            .and_then(|m| self.best_rung(m))
            .map(Self::rung_ref)
            .unwrap_or(Value::Null)
    }

    pub fn wasm_smallest_rung(&self, repo: &str) -> Value {
        self.model_by_repo(repo)
            .and_then(|m| self.smallest_rung(m))
            .map(Self::rung_ref)
            .unwrap_or(Value::Null)
    }

    pub fn wasm_rung_pool(&self, repo: &str) -> Value {
        let Some(m) = self.model_by_repo(repo) else {
            return json!([]);
        };
        json!(
            self.rung_pool(m)
                .into_iter()
                .map(Self::rung_ref)
                .collect::<Vec<_>>()
        )
    }

    pub fn wasm_fitting_quants(&self, repo: &str) -> Value {
        let Some(m) = self.model_by_repo(repo) else {
            return json!([]);
        };
        json!(
            self.fitting_quants(m)
                .into_iter()
                .map(Self::rung_ref)
                .collect::<Vec<_>>()
        )
    }

    pub fn wasm_fits_budget(&self, repo: &str) -> Value {
        json!(
            self.model_by_repo(repo)
                .is_some_and(|m| self.fits_budget(m))
        )
    }

    /// sort or filter a caller-supplied subset of rungs, returning indices into `rungs`.
    pub fn wasm_sort_rungs(
        &self,
        repo: &str,
        mode: &str,
        rungs: &Value,
        room: Option<f64>,
    ) -> Result<Value, String> {
        let Some(m) = self.model_by_repo(repo) else {
            return Ok(json!([]));
        };
        let arr = rungs.as_array().ok_or("missing rungs array")?;
        let mut resolved: Vec<(usize, &Rung)> = Vec::with_capacity(arr.len());
        for (i, item) in arr.iter().enumerate() {
            if let Some(r) = self.resolve_rung(m, Some(item)) {
                resolved.push((i, r));
            }
        }
        let refs: Vec<&Rung> = resolved.iter().map(|&(_, r)| r).collect();
        let chosen: Vec<&Rung> = match mode {
            "quality" => self.by_quality(&refs, m),
            "perf" => self.by_perf(&refs, m),
            "best_of" => self.best_of(m, &refs).into_iter().collect(),
            "affordable" => self.affordable(m, &refs, room),
            other => return Err(format!("unknown sort mode {}", other)),
        };
        let mut used = vec![false; resolved.len()];
        let mut out: Vec<usize> = Vec::with_capacity(chosen.len());
        for r in chosen {
            if let Some(pos) = resolved
                .iter()
                .enumerate()
                .position(|(j, &(_, cand))| !used[j] && std::ptr::eq(cand, r))
            {
                used[pos] = true;
                out.push(resolved[pos].0);
            }
        }
        Ok(json!(out))
    }

    pub fn wasm_can_offload(
        &self,
        repo: &str,
        rung: Option<&Value>,
        kind: &str,
        runtime_only: bool,
    ) -> Value {
        let Some(m) = self.model_by_repo(repo) else {
            return json!(false);
        };
        let Some(q) = self.resolve_rung(m, rung) else {
            return json!(false);
        };
        let ok = if runtime_only {
            self.runtime_supports_offload(m, q, kind)
        } else {
            self.can_offload(m, q, kind)
        };
        json!(ok)
    }

    pub fn wasm_placement(
        &self,
        repo: &str,
        rung: Option<&Value>,
        room: Option<f64>,
        opts: Option<&Value>,
    ) -> Value {
        let Some(m) = self.model_by_repo(repo) else {
            return Self::placement_json(&Placement {
                fits: false,
                tier: "none",
                vram_gib: 0.0,
                ram_gib: 0.0,
                nvme_gib: 0.0,
                exps_ram_frac: 0.0,
                exps_nvme_gib: 0.0,
                exps_nvme_frac: 0.0,
                layers_ram_frac: 0.0,
                n_cpu_moe: 0,
                cpu_moe: false,
                ngl: None,
                cpu_offload_gb: 0,
                offload_to_cpu: false,
            });
        };
        let Some(q) = self.resolve_rung_or_synth(m, rung) else {
            return Self::placement_json(&Placement {
                fits: false,
                tier: "none",
                vram_gib: 0.0,
                ram_gib: 0.0,
                nvme_gib: 0.0,
                exps_ram_frac: 0.0,
                exps_nvme_gib: 0.0,
                exps_nvme_frac: 0.0,
                layers_ram_frac: 0.0,
                n_cpu_moe: 0,
                cpu_moe: false,
                ngl: None,
                cpu_offload_gb: 0,
                offload_to_cpu: false,
            });
        };
        let po = opts.and_then(PlacementOpts::from_value);
        Self::placement_json(&self.placement_with(m, &q, room, po.as_ref()))
    }

    pub fn wasm_kv_gib(&self, repo: &str, ctx: f64) -> Value {
        let v = self
            .model_by_repo(repo)
            .map(|m| self.kv_gib(m, ctx))
            .unwrap_or(0.0);
        json!(v)
    }

    pub fn wasm_fit_context(&self, repo: &str, exp: Option<&Value>) -> Value {
        let Some(m) = self.model_by_repo(repo) else {
            return Value::Null;
        };
        let rq = self.resolve_rung(m, exp);
        json!(self.fit_context(m, rq))
    }

    pub fn wasm_perf(&self, req: &Value) -> Value {
        let Some(repo) = req.get("repo").and_then(Value::as_str) else {
            return Value::Null;
        };
        let Some(m) = self.model_by_repo(repo) else {
            return Value::Null;
        };
        let kind = req
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("estimate");
        let po = req.get("opts").and_then(PlacementOpts::from_value);
        let has_rung = req
            .get("has_rung")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let rung_val = req.get("rung").filter(|v| !v.is_null());
        let exp_val = req.get("exp").filter(|v| !v.is_null());
        match kind {
            "estimate" => {
                let q = if has_rung {
                    self.resolve_rung_or_synth(m, rung_val)
                } else {
                    self.active_quant(m, self.resolve_rung(m, exp_val))
                        .map(std::borrow::Cow::Borrowed)
                };
                self.perf_estimate_for(m, q.as_deref(), po.as_ref())
                    .map(|p| {
                        json!({
                            "tps": p.tps,
                            "ttft": p.ttft,
                            "gen": p.gen_sec,
                            "tgWork": p.tg_work,
                            "ppPrompt": p.pp_prompt,
                            "promptTok": p.prompt_tok,
                            "workCtx": p.work_ctx,
                            "tokenTax": p.token_tax,
                            "tier": p.tier,
                        })
                    })
                    .unwrap_or(Value::Null)
            }
            "tg" => self
                .tg_tps(m, self.resolve_rung(m, exp_val))
                .map(|t| {
                    json!({
                        "empty": t.empty,
                        "full": t.full,
                        "draft": t.draft,
                        "tier": t.tier,
                    })
                })
                .unwrap_or(Value::Null),
            "tg_at" => {
                let Some(q) = self.resolve_rung_or_synth(m, rung_val) else {
                    return Value::Null;
                };
                let ctx = req.get("ctx").and_then(Value::as_f64).unwrap_or(0.0);
                json!(self.tg_at_with(m, &q, ctx, po.as_ref()))
            }
            "pp" => json!(self.pp_tps(m, self.resolve_rung(m, exp_val))),
            "pp_at" => {
                let q = self.resolve_rung_or_synth(m, rung_val);
                let ctx = req.get("ctx").and_then(Value::as_f64).unwrap_or(0.0);
                json!(self.pp_at_with(m, q.as_deref(), ctx, po.as_ref()))
            }
            _ => Value::Null,
        }
    }

    pub fn wasm_curve(&self, repo: &str, rung: Option<&Value>, has_rung: bool) -> Value {
        let Some(m) = self.model_by_repo(repo) else {
            return Value::Null;
        };
        let q = if has_rung {
            self.resolve_rung(m, rung)
        } else {
            self.active_quant(m, None)
        };
        let n_eff = self.n_eff_of(m);
        if let Some(mine) = self.measured_for(m, q) {
            return json!({
                "kind": "measured",
                "points": mine.points,
                "nEff": n_eff,
                "srcKind": "measured",
                "srcRepo": m.repo,
                "srcIdx": mine.src_idx,
            });
        }
        if let Some(kld) = self.kld_for(m, q) {
            return json!({
                "kind": "kld",
                "points": kld.points,
                "nEff": n_eff,
                "srcKind": "proxy",
                "srcRepo": m.repo,
                "srcIdx": kld.src_idx,
            });
        }
        if q.is_some_and(|r| r.native_lossless) {
            return json!({
                "kind": "native",
                "points": [[1.0, 1.0], [16.0, 1.0]],
                "nEff": n_eff,
                "srcKind": "native",
            });
        }
        if let Some(sib) = self.arch_donor_for(m, q) {
            return json!({
                "kind": "arch",
                "donorKind": sib.donor_kind,
                "donorRepo": sib.donor_repo,
                "points": sib.points,
                "nEff": n_eff,
                "srcKind": if sib.donor_kind == "measured" { "measured" } else { "proxy" },
                "srcRepo": sib.donor_repo,
                "srcIdx": sib.src_idx,
            });
        }
        if q.is_some_and(|r| r.dynamic_mix) {
            let pts: Vec<(f64, f64)> = self
                .fit_of(m)
                .iter()
                .map(|&(b, _)| (b, self.read_fit(self.fit_of(m), n_eff, dynamic_eff_bpw(b))))
                .collect();
            return json!({
                "kind": "fitted-dynamic",
                "points": pts,
                "nEff": n_eff,
                "srcKind": "fitted-dynamic",
            });
        }
        json!({
            "kind": "fitted",
            "points": self.fit_of(m),
            "nEff": n_eff,
            "srcKind": "fitted",
        })
    }

    pub fn wasm_retention(
        &self,
        repo: &str,
        bpw: f64,
        rung: Option<&Value>,
        has_rung: bool,
        use_default_fit: bool,
    ) -> Value {
        if use_default_fit {
            return json!(self.read_fit(&self.fitted_points, 32.0, bpw));
        }
        let Some(m) = self.model_by_repo(repo) else {
            return json!(1.0);
        };
        let q = if has_rung {
            self.resolve_rung(m, rung)
        } else {
            self.active_quant(m, None)
        };
        json!(self.retention(bpw, m, q))
    }

    pub fn wasm_retention_bpw(&self, repo: &str, rung: Option<&Value>) -> Value {
        let Some(m) = self.model_by_repo(repo) else {
            return Value::Null;
        };
        let Some(q) = self.resolve_rung(m, rung) else {
            return Value::Null;
        };
        json!(self.retention_bpw(m, q))
    }

    pub fn wasm_rung_keeps(&self, repo: &str, exp: Option<&Value>) -> Value {
        let Some(m) = self.model_by_repo(repo) else {
            return Value::Null;
        };
        let rq = self.resolve_rung(m, exp);
        json!(self.rung_keeps(m, rq))
    }

    pub fn wasm_facet(&mut self, repo: &str, key: &str, kind: &str, exp: Option<&Value>) -> Value {
        let Some(&m_idx) = self.repo_idx.get(repo) else {
            return Value::Null;
        };
        let exp_owned = self.resolve_rung(&self.models[m_idx], exp).cloned();
        let exp_ref = exp_owned.as_ref();
        match kind {
            "retention" => {
                let m = &self.models[m_idx];
                if !self.effective
                    || !self.scaled_set.contains(key)
                    || self.measured_facet_value(m, exp_ref, key).is_some()
                {
                    return json!(1.0);
                }
                let r = self.model_retention(m, exp_ref);
                if r >= 1.0 {
                    return json!(1.0);
                }
                let sens = self.sensitivity.get(key).copied().unwrap_or(1.0);
                json!(r.max(0.0).powf(sens))
            }
            "value" => {
                let m = &self.models[m_idx];
                if !m.facets.contains_key(key) {
                    return Value::Null;
                }
                json!(self.facet_value(m, exp_ref, key))
            }
            "pct_raw" => json!(self.facet_pct_raw(m_idx, exp_ref, key)),
            "pct" => json!(self.facet_pct(m_idx, exp_ref, key)),
            "chain_pct" => json!(self.chain_pct(m_idx, exp_ref, key)),
            "chain_fill" => json!(self.chain_fill(m_idx, exp_ref, key)),
            _ => Value::Null,
        }
    }

    pub fn wasm_score(&mut self, repo: &str, exp: Option<&Value>) -> Value {
        let Some(&m_idx) = self.repo_idx.get(repo) else {
            return json!({"value": null, "have": 0, "want": 0, "cover": 0.0});
        };
        let exp_owned = self.resolve_rung(&self.models[m_idx], exp).cloned();
        let s = self.score(m_idx, exp_owned.as_ref());
        Self::score_json(&s)
    }

    /// compact ranked output for wasm dashboard (`rankedRows` + `filterCounts`).
    pub fn wasm_rank(&mut self) -> Value {
        let ranked = self.ranked_rows();
        let rows: Vec<Value> = ranked
            .iter()
            .map(|r| {
                let m = &self.models[r.model_idx];
                let q = r.expanded_quant.as_ref().map(Self::rung_ref);
                let best = if r.expanded_quant.is_none() {
                    self.best_rung(m).map(Self::rung_ref)
                } else {
                    None
                };
                json!({
                    "repo": m.repo,
                    "rank": r.rank,
                    "q": q,
                    "best": best,
                    "score": Self::score_json(&r.score),
                })
            })
            .collect();
        let filters: Vec<Value> = self
            .filter_counts()
            .into_iter()
            .map(|f| json!({"k": f.k, "t": f.t, "dropped": f.dropped}))
            .collect();
        json!({"rows": rows, "filters": filters})
    }
}

pub fn col_def(k: &str) -> Option<&'static ColumnDef> {
    COLUMNS.iter().find(|c| c.k == k)
}

/// size-scaled and openevals-calibrated KLD decay constant `C` for a model,
/// shared across all quant repos of that model to avoid cross-publisher inversions.
fn kld_c_for_model(
    n_eff: f64,
    score_curves: Option<&Vec<MeasuredCurve>>,
    raw_klds: &[RawKldEntry],
) -> f64 {
    let c_prior = (KLD_RETENTION_C * (32.0 / n_eff.max(8.0)).powf(KLD_SIZE_ALPHA))
        .clamp(KLD_C_PRIOR_MIN, KLD_C_PRIOR_MAX);
    let Some(curves) = score_curves else {
        return c_prior;
    };
    let (mut num, mut den, mut n_pairs) = (0.0_f64, 0.0_f64, 0.0_f64);
    for sc in curves.iter().filter(|c| c.is_openevals_score) {
        for entry in raw_klds {
            if entry.quant_repo != sc.quant_repo || entry.points.len() < 2 {
                continue;
            }
            let kpts = &entry.points;
            let x_lo = kpts.first().map(|p| p.0).unwrap_or(0.0);
            let x_hi = kpts.last().map(|p| p.0).unwrap_or(0.0);
            for &(x, r) in &sc.points {
                if !(0.1..0.995).contains(&r) || x < x_lo - 0.05 || x > x_hi + 0.05 {
                    continue;
                }
                let kl = interpolate(kpts, x);
                if kl <= 0.01 {
                    continue;
                }
                let xp = kl.powf(KLD_RETENTION_P);
                num += (-r.ln()) * xp;
                den += xp * xp;
                n_pairs += 1.0;
            }
        }
    }
    if den <= 0.0 {
        return c_prior;
    }
    let c_emp = (num / den).clamp(KLD_C_EMP_MIN, KLD_C_EMP_MAX);
    let w = n_pairs / (n_pairs + KLD_EMP_SHRINK);
    w * c_emp + (1.0 - w) * c_prior
}

/// effective bpw uplift for dynamically protected mixed-precision rungs (<4 bpw).
fn dynamic_eff_bpw(bpw: f64) -> f64 {
    if bpw < DYNAMIC_MIX_CEIL {
        bpw + DYNAMIC_MIX_BPW_MAX * ((DYNAMIC_MIX_CEIL - bpw) / 2.0).clamp(0.0, 1.0)
    } else {
        bpw
    }
}

/// true when the tensor table shows genuine multi-tier dynamic mixed-precision
/// quantization with protected high-bit (>= Q5) tensors rather than a uniform
/// low-bit quant plus lookup/norm layers.
fn is_dynamic_protected(types: Option<&Value>, lookup: Option<f64>) -> bool {
    let Some(map) = types.and_then(Value::as_object) else {
        return false;
    };
    let mut entries: Vec<(&str, f64)> = map
        .iter()
        .filter_map(|(k, v)| v.as_f64().map(|s| (k.as_str(), s)))
        .collect();
    if let Some(lk) = lookup.filter(|&v| v > 0.05)
        && let Some((idx, _)) = entries
            .iter()
            .enumerate()
            .filter(|(_, (_, s))| *s >= lk - 0.005 && (*s - lk) <= 0.15)
            .min_by(|(_, a), (_, b)| (a.1 - lk).abs().total_cmp(&(b.1 - lk).abs()))
    {
        entries[idx].1 = (entries[idx].1 - lk).max(0.0);
    }
    let mut tiers = 0usize;
    let mut total_core = 0.0;
    let mut max_core = 0.0_f64;
    let mut high_share = 0.0;
    for (k, share) in entries {
        if matches!(k, "F32" | "F64" | "I8" | "I16" | "I32" | "I64") || share < 0.0005 {
            continue;
        }
        tiers += 1;
        total_core += share;
        if share > max_core {
            max_core = share;
        }
        if matches!(
            k,
            "BF16"
                | "F16"
                | "Q8_0"
                | "Q8_1"
                | "Q8_K"
                | "F8_E4M3"
                | "Q6_K"
                | "Q5_K"
                | "Q5_0"
                | "Q5_1"
        ) {
            high_share += share;
        }
    }
    tiers >= 3 && total_core > 0.0 && (max_core / total_core) <= 0.75 && high_share >= 0.005
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_payload() -> Value {
        json!({
            "weights": {"aa5.frontiercode": 0.5, "openevals.index": 0.5},
            "board_needs": {"aa5": "text", "openevals": "text"},
            "config": {
                "hardware": {"budget": 256, "reserve": 16, "minCtx": 0, "slots": 1, "cap": "none", "floor": "none", "fitMode": "vram", "offload": ["lookup", "experts", "components"]},
                "filters": {"modalities": ["text"], "flags": [], "licenses": ["permissive"], "engines": ["llama.cpp"]},
                "caps": [{"k": "none", "bpw": null}],
                "floors": [{"k": "none", "bpw": 0}],
                "presets": [{"k": "default", "title": "default", "base": true}],
                "speed": {}
            },
            "retention": {
                "points": [[1.5, 0.5], [2.0, 0.7], [3.0, 0.88], [4.0, 0.96], [8.0, 1.0]],
                "scaled": ["aa5.frontiercode", "openevals.index"],
                "sensitivity": {"aa5.frontiercode": 1.0, "openevals.index": 1.0},
                "scale": {},
                "measured": {
                    "org/Giant-Model": [{
                        "kind": "score",
                        "discounts": false,
                        "quant_repo": "unsloth/Giant-Model-GGUF",
                        "metric": "openevals intelligence index v0.1 (50% deepswe-113 + 50% terminal-bench 2.1, pi harness)",
                        "points": [[2.44, 0.9173], [3.15, 0.952], [3.51, 0.991], [8.0, 1.0]]
                    }]
                },
                "proxies": {
                    "org/Small-Model": [{
                        "kind": "proxy",
                        "quant_repo": "unsloth/Small-Model-GGUF",
                        "metric": "kl divergence",
                        "points": [[2.44, 0.1609], [3.15, 0.0635], [5.31, 0.0047]]
                    }],
                    "org/Giant-Model": [
                        {
                            "kind": "proxy",
                            "quant_repo": "unsloth/Giant-Model-GGUF",
                            "metric": "kl divergence",
                            "points": [[2.44, 0.1609], [3.15, 0.0635], [3.51, 0.0369], [5.31, 0.0047]]
                        },
                        {
                            "kind": "proxy",
                            "quant_repo": "AtomicChat/Giant-Model-GGUF",
                            "metric": "kl divergence",
                            "points": [[2.44, 0.1609], [3.15, 0.0635], [5.31, 0.0047]]
                        }
                    ]
                }
            },
            "models": [
                {
                    "repo": "org/Small-Model",
                    "short": "small model",
                    "kind": "text",
                    "n_eff": 32.0,
                    "modalities": {"input": ["text"], "output": ["text"]},
                    "license": {"tier": "permissive"},
                    "facts": {"params_total_b": 32.0},
                    "repos": [{
                        "repo": "unsloth/Small-Model-GGUF",
                        "available": [{"quant": "UD-IQ2_XXS", "gib": 12.0, "bpw": 3.15}]
                    }],
                    "facets": {"aa5.frontiercode": {"value": 60.0}}
                },
                {
                    "repo": "org/Giant-Model",
                    "short": "giant model",
                    "kind": "text",
                    "n_eff": 94.0,
                    "modalities": {"input": ["text"], "output": ["text"]},
                    "license": {"tier": "permissive"},
                    "facts": {"params_total_b": 760.0},
                    "repos": [
                        {
                            "repo": "unsloth/Giant-Model-GGUF",
                            "available": [
                                {"quant": "UD-IQ1_M", "gib": 130.0, "bpw": 2.62},
                                {"quant": "UD-IQ2_XXS", "gib": 160.0, "bpw": 3.15,
                                 "measured_facets": {"openevals.index": 77.65}}
                            ]
                        },
                        {
                            "repo": "AtomicChat/Giant-Model-GGUF",
                            "available": [{"quant": "IQ2_XXS", "gib": 150.0, "bpw": 3.15}]
                        }
                    ],
                    "facets": {
                        "aa5.frontiercode": {"value": 80.0},
                        "openevals.index": {"value": 81.4}
                    }
                }
            ]
        })
    }

    #[test]
    fn kld_calibration_scales_with_model_size_and_openevals_sweep() {
        let r = Roster::from_value(&test_payload()).expect("valid roster");
        let small = r.model_by_repo("org/Small-Model").unwrap();
        let giant = r.model_by_repo("org/Giant-Model").unwrap();
        let small_q = &small.choices[0];
        let giant_u = giant
            .choices
            .iter()
            .find(|c| c.repo == "unsloth/Giant-Model-GGUF" && c.quant == "UD-IQ2_XXS")
            .unwrap();
        let giant_a = giant
            .choices
            .iter()
            .find(|c| c.repo == "AtomicChat/Giant-Model-GGUF")
            .unwrap();

        let r_small = r.retention(3.15, small, Some(small_q));
        let r_giant_u = r.retention(3.15, giant, Some(giant_u));
        let r_giant_a = r.retention(3.15, giant, Some(giant_a));

        assert!(
            (r_small - 0.882).abs() < 0.01,
            "32B uncalibrated KLD stays ~88.2%, got {r_small}"
        );
        assert!(
            r_giant_u > 0.92,
            "94B OpenEvals-calibrated KLD retains >92% at kl=0.0635, got {r_giant_u}"
        );
        assert!(
            (r_giant_u - r_giant_a).abs() < 1e-6,
            "calibrated KLD C propagates to sibling publishers"
        );
    }

    #[test]
    fn exact_rung_measured_facets_bypass_discount() {
        let mut r = Roster::from_value(&test_payload()).expect("valid roster");
        let giant = r.model_by_repo("org/Giant-Model").unwrap().clone();
        let iq2 = giant
            .choices
            .iter()
            .find(|c| c.quant == "UD-IQ2_XXS")
            .unwrap()
            .clone();
        let iq1m = giant
            .choices
            .iter()
            .find(|c| c.quant == "UD-IQ1_M")
            .unwrap()
            .clone();

        // measured rung uses exact score with no double discount
        let v_meas = r.facet_value(&giant, Some(&iq2), "openevals.index");
        assert!(
            (v_meas - 77.65).abs() < 1e-6,
            "measured rung returns exact 77.65, got {v_meas}"
        );
        let ret_meas = r.wasm_facet(
            "org/Giant-Model",
            "openevals.index",
            "retention",
            Some(&json!({"repo": iq2.repo, "quant": iq2.quant})),
        );
        assert_eq!(ret_meas, json!(1.0), "measured rung reports retention 1.0");

        // unmeasured rung discounts from base reference 81.4
        let v_unmeas = r.facet_value(&giant, Some(&iq1m), "openevals.index");
        assert!(
            v_unmeas < 81.4 && v_unmeas > 60.0,
            "unmeasured rung discounts base score, got {v_unmeas}"
        );

        // raw mode returns unquantized base reference 81.4
        r.effective = false;
        let v_raw = r.facet_value(&giant, Some(&iq2), "openevals.index");
        assert!(
            (v_raw - 81.4).abs() < 1e-6,
            "raw mode returns base reference 81.4, got {v_raw}"
        );
    }
}
