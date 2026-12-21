"""Shared pairwise comparison resolution and regularized Bradley-Terry Elo solver.

Used by both `score-youtube-reviews` (`reviews.elo`) and `score-sentiment`
(`community.elo`) so creator video verdicts and forum comparisons share one
1500-anchored scale, one canonical model resolver, and one non-quality filter.
"""

import importlib.machinery
import importlib.util
import math
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))

ELO_BASE = 1500.0
ELO_SCALE = 400.0
ELO_PRIOR = 1.5
ELO_ITERS = 60

# tasks that compare hardware/cost/orchestration rather than model capability
NON_QUALITY_CMP_TASKS = frozenset((
    "speed", "pricing", "cost_efficiency", "orchestration", "hardware_bench",
    "pricing_comparison", "benchmark_comparison", "inference_optimization",
))
NON_QUALITY_TASK_RE = re.compile(
    r"(?:speed|pric|cost|vram|memory|size|fast|slow|tps|token|latency|"
    r"throughput|hardware|orch|benchmark_comp|inference_opt)",
    re.I,
)

# closed frontier models used ONLY as temporary bridge anchors inside
# Bradley-Terry fitting and dropped before emitting open-weight Elo ratings
ANCHOR_PREFIX = "_anchor/"
CLOSED_ANCHOR_PATTERNS = [
    (re.compile(r"\b(?:claude[\s-]*)?fable(?:[\s-]*5\.2)?\b", re.I), "_anchor/claude-fable"),
    (re.compile(r"\b(?:claude[\s-]*)?opus[\s-]*5\.5\b", re.I), "_anchor/claude-opus-5.5"),
    (re.compile(r"\b(?:claude[\s-]*)?opus[\s-]*5\b", re.I), "_anchor/claude-opus-5"),
    (re.compile(r"\b(?:claude[\s-]*)?opus[\s-]*4(?:\.\d)?\b", re.I), "_anchor/claude-opus-4"),
    (re.compile(r"\b(?:claude[\s-]*)?sonnet[\s-]*5\.5\b", re.I), "_anchor/claude-sonnet-5.5"),
    (re.compile(r"\b(?:claude[\s-]*)?sonnet[\s-]*5\b", re.I), "_anchor/claude-sonnet-5"),
    (re.compile(r"\b(?:claude[\s-]*)?sonnet\b", re.I), "_anchor/claude-sonnet"),
    (re.compile(r"\b(?:claude[\s-]*)?opus\b", re.I), "_anchor/claude-opus"),
    (re.compile(r"\bclaude\b", re.I), "_anchor/claude"),
    (re.compile(r"\b(?:gpt[\s-]*6(?:\.1|3)?[\s-]*)?astra\b", re.I), "_anchor/gpt-astra"),
    (re.compile(r"\bgpt[\s-]*6(?:\.1)?\b", re.I), "_anchor/gpt-6"),
    (re.compile(r"\bgpt[\s-]*5(?:\.\d)?\b", re.I), "_anchor/gpt-5"),
    (re.compile(r"\bgemini[\s-]*4\b", re.I), "_anchor/gemini-4"),
    (re.compile(r"\bgemini[\s-]*3\b", re.I), "_anchor/gemini-3"),
    (re.compile(r"\b(?:qwen|quen)[\s-]*4[\s-]*max\b", re.I), "_anchor/qwen4-max"),
    (re.compile(r"\bminimax[\s-]*m4\b", re.I), "_anchor/minimax-m4"),
]

# common YouTube auto-caption misspellings of open-weight model names
ASR_REPLACEMENTS = [
    (r"\b(?:quen|qun)\s*-?\s*4\b", "qwen4 35b"),
    (r"\bquen\s*3\.8\s*27b\b", "qwen3.8 27b"),
    (r"\bquen\s*3\.827b\b", "qwen3.8 27b"),
    (r"\bqanba\s*3\.8\s*flash\s*next\b", "qwen3.8 flash next"),
    (r"\bquenfor\s*max\b", "qwen 4 max"),
    (r"\bqwen\s*27b\b", "qwen3.8 27b"),
    (r"\b(?:deepsync|deepsea|deepse\s+seek)\b", "deepseek v4.1 flash"),
    (r"\bkimi[\s-]*k[\s-]*31[\s-]*pro\b", "kimi k3.1 pro"),
    (r"\bk3\.1[\s-]*pro\b", "kimi k3.1 pro"),
    (r"\binkling\s+tiny\b", "inkling 2 mini"),
    (r"\bmini[\s-]*max\b", "minimax"),
    (r"\bmuse\s+amber\b", "muse ember"),
    (r"\b(?:mistro|mistrol|mistl)\b", "mistral"),
    (r"_+", " "),
]

# within-thread upvote percentile weight bounds for forum comparisons
FORUM_WEIGHT_FLOOR = 0.25
FORUM_WEIGHT_SPAN = 0.75
FORUM_WEIGHT_UNSCORED = 0.50


def load_match_models():
    """Load research/match-models as a module."""
    spec = importlib.util.spec_from_loader(
        "match_models",
        importlib.machinery.SourceFileLoader(
            "match_models", os.path.join(HERE, "match-models")),
    )
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def short_to_repo():
    """Return (match_models_mod, {short_lower: canonical_repo})."""
    mm = load_match_models()
    out = {}
    for repo, m in (mm.registry().get("models") or {}).items():
        short = ((m.get("name") or {}).get("short") or "").strip().lower()
        if short:
            out[short] = repo
    return mm, out


def normalize_asr_name(name):
    """Fix common YouTube auto-caption misspellings before alias matching."""
    s = (name or "").strip()
    for pat, repl in ASR_REPLACEMENTS:
        s = re.sub(pat, repl, s, flags=re.I)
    return re.sub(r"\s+", " ", s).strip()


def is_quality_comparison(task, aspect=None):
    """True when a pairwise comparison judges model capability rather than speed/cost."""
    if aspect is not None and str(aspect).strip().lower() not in ("", "quality"):
        return False
    t = (task or "").strip().lower()
    if t in NON_QUALITY_CMP_TASKS:
        return False
    if t and NON_QUALITY_TASK_RE.search(t):
        return False
    return True


def resolve_anchor_node(name):
    """Map a named closed frontier model to an internal `_anchor/*` bridge ID."""
    if not name:
        return None
    s = re.sub(r"\s+", " ", str(name).strip())
    for rx, anchor in CLOSED_ANCHOR_PATTERNS:
        if rx.search(s):
            return anchor
    return None


def resolve_model_repo(name, compiled, s2r, asr=False, allow_anchors=False):
    """Map a free-text model name to a canonical registry repo (or anchor ID)."""
    if not name:
        return None
    norm = normalize_asr_name(name) if asr else re.sub(r"_+", " ", name.strip())
    low = norm.lower()
    if low in s2r:
        return s2r[low]
    best = None
    for short, rx in compiled.items():
        m = rx.search(norm)
        if m:
            cand = (len(m.group(0)), short)
            if best is None or cand[0] > best[0]:
                best = cand
    if best:
        return s2r.get(best[1])
    if allow_anchors:
        return resolve_anchor_node(norm)
    return None


def forum_pair_weight(rel):
    """Convert within-thread percentile `rel` (0..100 or None) into pair weight."""
    if rel is None:
        return FORUM_WEIGHT_UNSCORED
    clamped = max(0.0, min(100.0, float(rel)))
    return round(FORUM_WEIGHT_FLOOR + FORUM_WEIGHT_SPAN * (clamped / 100.0), 4)


def fit_bradley_terry(pairs, prior=ELO_PRIOR, drop_anchors=True):
    """Fit anchored Elo ratings (mean 1500) from [(winner_repo, loser_repo, weight)].

    `weight` is >0 for a decisive win (A better than B) and split evenly in both
    directions for a tie. Regularized MM updates against a virtual 1500 anchor
    keep sparse 1-2 comparison graphs finite and well-conditioned. Closed-model
    `_anchor/*` nodes participate in the fit as bridges and are dropped (with
    the remaining open-weight ratings re-centered at 1500) when `drop_anchors`.
    """
    nodes = sorted({a for a, b, _ in pairs if a != b} | {b for a, b, _ in pairs if a != b})
    if len(nodes) < 2:
        return {}
    wins = {n: 0.0 for n in nodes}
    matches = {n: {} for n in nodes}
    for a, b, w in pairs:
        if a == b or w <= 0:
            continue
        wins[a] += w
        matches[a][b] = matches[a].get(b, 0.0) + w
        matches[b][a] = matches[b].get(a, 0.0) + w
    strength = {n: 1.0 for n in nodes}
    for _ in range(ELO_ITERS):
        nxt = {}
        for i in nodes:
            denom = prior / (strength[i] + 1.0)
            for j, n_ij in matches[i].items():
                denom += n_ij / (strength[i] + strength[j])
            nxt[i] = (wins[i] + prior * 0.5) / denom if denom > 0 else 1.0
        g = math.exp(sum(math.log(max(v, 1e-9)) for v in nxt.values()) / len(nxt))
        strength = {k: v / g for k, v in nxt.items()}
    if drop_anchors:
        open_s = {k: v for k, v in strength.items() if not k.startswith(ANCHOR_PREFIX)}
        if not open_s:
            return {}
        g_open = math.exp(sum(math.log(max(v, 1e-9)) for v in open_s.values()) / len(open_s))
        strength = {k: v / g_open for k, v in open_s.items()}
    return {k: round(ELO_BASE + ELO_SCALE * math.log10(v), 1) for k, v in strength.items()}
