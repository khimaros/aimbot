// the roster's arithmetic, with no page around it.
//
// this is everything the dashboard COMPUTES rather than displays: which quant
// fits a box, what its kv cache costs, how far a context can be stretched, what
// a quant cost in quality, and the composite that ranks the result. it touches
// no dom and reads no localStorage, so it runs the same under node as it does
// in a browser.
//
// it exists because three things need those answers and only one of them is a
// browser. `docs/index.html` inlines this file alongside `docs/aimbot.wasm`,
// `aimbot` runs the same arithmetic from `crates/core`, and
// `research/dashboard-table` boots the page to generate MODELS.md's ranking. one
// implementation, because two of them drifted once already -- the page scored a
// mean of percentiles while a second composite in python min-max normalised raw
// values, and they disagreed about which model was first.
//
// the FACTS come from `docs/data.json`, which `scripts/build-viewer` writes out
// of `registry/models.yaml` and the research captures. the DEFAULTS come from
// `registry/dashboard.yaml` through the same file. nothing is hardcoded here
// that a reader of the registry would want to argue with.

let D = null;                       // the payload
let NODE_CORE = null;               // bare-node wasm core, initialized in module tail
let wasmSyncedKey = null;
const wasmCore = () => (typeof CORE !== 'undefined' && CORE) || NODE_CORE;
const rungRef = c => c ? {
  repo: c.repo, quant: c.quant, file: c.file || '',
  gib: c.gib ?? null, bpw: c.bpw ?? null,
} : null;
const expRef = m => m && m._q !== undefined ? rungRef(m._q) : null;
const findRung = (m, ref) => {
  if (!m || !ref) return null;
  const cs = quantChoices(m);
  return (ref.file && cs.find(c => c.repo === ref.repo && c.quant === ref.quant && c.file === ref.file))
    || cs.find(c => c.repo === ref.repo && c.quant === ref.quant) || null;
};
const serializeOpts = o => o ? {
  engine: o.engine || null,
  offload: o.offload ? [...o.offload] : null,
  lazy: o.lazy,
  fitMode: o.fitMode,
  sram: o.sram,
  ctx: o.ctx,
} : null;
const wasmStateKey = () => JSON.stringify([
  budget, reserve, sram, fitMode, [...offload], minCtx, slots, cap, floor,
  effective, lazy, allQuants, bestPerf, bandwidth, sramBw, nvmeBw, flops,
  sort.k, sort.dir, W,
  filters.q, [...filters.pubs], [...filters.mods], [...filters.flags],
  [...filters.engines], [...filters.licenses], filters.minParams, filters.maxParams,
]);
function syncWasm() {
  const k = wasmStateKey();
  if (k !== wasmSyncedKey) {
    wasmCore().rosterSync(rosterState());
    wasmSyncedKey = k;
  }
}
let W = {};                         // facet key -> weight
// where the table starts: the best score first, which is the question the page
// is built to answer. the page overwrites this from localStorage once it
// boots, and its own table reset puts it back, so it is a constant here rather
// than a literal at two sites that can disagree.
const DEFAULT_SORT = {k: 'score', dir: -1};
let sort = {...DEFAULT_SORT};
// the runtimes selected by default: the three that load most of this roster and
// that a reader here is likely to have built. it is a multi-select rather than
// one choice because a model can have two -- whisper's files load in crispasr
// and in stock whisper.cpp -- and because narrowing to one runtime is a
// question about a box rather than about the models.
let DEFAULT_ENGINES = [];
// the licence tiers selected by default. `permissive` alone: a reader here is
// deciding what to run, and a licence they cannot ship under is not a
// candidate. the other two tiers are a tick away rather than unreachable.
let DEFAULT_LICENSES = [];
// `params` is a band in BILLIONS and is not the same question as whether a
// model fits: a 27b at Q1_0 is 3.5 gib and is not a small model. off by
// default at both ends, the way every other filter here is.
let filters = {q: '', kind: new Set(), pub: '', flags: new Set(),
               engines: new Set(), mods: new Set(), pubs: new Set(),
               licenses: new Set(), minParams: null, maxParams: null};
let folded = new Set();             // collapsed factor groups
let hidden = new Set();
let order = [];
let openRepo = null;
let tab = 'overview';

const fmt = new Intl.NumberFormat();
const esc = s => String(s ?? '').replace(/[&<>"]/g, c =>
  ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;'}[c]));
const num = (v, d = 1) => v === null || v === undefined ? '' : (+v).toFixed(d);
const pctOf = v => Math.round((v || 0) * 100) + '%';
// the thinking vocabulary, with the level a client gets by sending nothing in
// bold. that level is not always the cheap one: kimi k3 defaults to `max`, and
// the gemma 4 templates do not think at all until asked.
const levels = (t, sep = ' ') => {
  // a switch has two states and no vocabulary. the words are for reading --
  // what a client sends is the boolean itself
  if (t.kind === 'boolean') {
    return ['off', 'on'].map(s => t.default === (s === 'on') ? `<b>${s}</b>` : s).join(sep);
  }
  return (t.accepts || []).map(l => l === t.default ? `<b>${esc(l)}</b>` : esc(l)).join(sep);
};
const gib = v => v === undefined || v === null ? '' : (+v).toFixed(1);
const ctxLabel = v => !v ? '' : v >= 1000 ? Math.round(v / 1024) + 'k' : String(v);
// a counted parameter total is 27.78b and the vendor calls it 27b. neither is
// wrong, and one decimal is as much as anyone reads -- the exact figure is on
// hover
const round1 = v => v === undefined || v === null ? '' : (Math.round(v * 10) / 10);

// a note or a verdict, as plain text. the parts carry rendered references --
// `{gib}` became a figure at build time -- and the ones that are objects know
// what they are SHOWN as. lives here rather than with the modal because the
// search haystack reads it, and a grep that could not see a note would miss
// the sentence that says what a model is for.
const proseText = parts => !parts ? ''
  : (Array.isArray(parts) ? parts : [parts])
      .map(p => typeof p === 'string' ? p : p.shown).join('');

// active parameters: the vendor's own naming convention first, since it is
// exact and covers models nobody has scored, then artificial analysis, and for
// a dense model the total it already has. never larger than the total, which
// is what comparing a counted 29.78b against an advertised 30b produced.
function activeB(m) {
  const total = m.facts.params_total_b ?? m.params.advertised_total_b;
  const a = m.facts.params_active_b ?? m.params.advertised_active_b
    ?? ((m.facts.experts || 0) > 1 ? undefined : total);
  if (a === undefined) return undefined;
  return total ? Math.min(a, total) : a;
}

// --- scoring -----------------------------------------------------------------
//
// a weight key is either a facet key (aa4.scicode) or a prefix wildcard
// (card.*), which averages every facet under it. the wildcard exists because
// card claims and epoch runs are per benchmark: a reader wants one knob for
// "how much do i trust what the vendor says", not eleven.

const facetKeys = (m, key) => key.endsWith('.*')
  ? Object.keys(m.facets).filter(k => k.startsWith(key.slice(0, -1)))
  : (m.facets[key] ? [key] : []);

// --- effective values --------------------------------------------------------
//
// a benchmark measures the model; a local roster runs a QUANT of it. `raw` is
// what the source published, `effective` is that discounted by the retention
// build-tables' curve predicts for the pinned quant's bits per weight -- the
// same adjustment MODELS.md's composite makes, from the same curve.
//
// only the three artificial analysis indices are scaled. the other sources
// measured a served endpoint whose precision this repo does not know, so
// discounting them would invent a number rather than adjust one.

let effective = true;
// lookup tables over 4 gib (llama.cpp's TENSOR_READ_LAZY threshold) are paged
// lazily off disk under `--lazy-mode on` instead of pinned in vram.
let lazy = true;
// non-unified system ram (gib; 0 = unified memory / vram-only), fit tier
// ('vram' | 'hybrid' | 'any-ram' | 'all'), and enabled offload mechanisms
// (grounded in what the selected runtimes actually support).
let sram = 0;
let fitMode = 'vram';
let offload = new Set(['lookup', 'experts', 'components']);
let DEFAULT_OFFLOAD = ['lookup', 'experts', 'components'];
const FIT_MODES = [
  {k: 'vram', t: 'fits vram',
   help: 'weights (minus enabled nvme lookup tables), kv cache and drafter must fit in vram'},
  {k: 'hybrid', t: 'fits vram + ram (competent)',
   help: 'fits vram, or offloads sparse MoE experts / diffusion encoders to system ram under a runtime that supports it'},
  {k: 'any-ram', t: 'fits vram + ram (all)',
   help: 'allows general partial layer offloading to system ram for any model that fits vram + system ram'},
  {k: 'all', t: 'show all (ignore fit)',
   help: 'do not filter out models that exceed memory'},
];
const OFFLOAD_KINDS = [
  {k: 'lookup', t: 'engram / lookup -> nvme',
   help: 'page large (>4 gib) engram and per-layer embedding lookup tables off nvme (--lazy-mode on)'},
  {k: 'experts', t: 'MoE experts -> sys ram',
   help: 'keep attention and shared layers in vram while offloading sparse routed experts to system ram (--n-cpu-moe / --cpu-moe)'},
  {k: 'experts-nvme', t: 'MoE experts -> nvme (lru)',
   help: 'stream cold routed MoE experts from nvme via mmap / lru cache (--load-mode mmap)'},
  {k: 'layers', t: 'partial layers -> sys ram',
   help: 'split transformer layers across vram and system ram (-ngl / --cpu-offload-gb)'},
  {k: 'components', t: 'encoders / vae -> sys ram',
   help: 'offload diffusion text encoders and vae components to system ram (--offload-to-cpu)'},
];
const runtimeOffloads = eng => {
  const rt = (RUNTIMES || []).find(r => r.k === eng);
  return (rt && rt.offload) || [];
};
const runtimeSupportsOffload = (m, q, kind) => {
  if (!m || !q) {
    return (RUNTIMES || []).some(r => (!filters.engines.size || filters.engines.has(r.k))
                                      && (r.offload || []).includes(kind));
  }
  syncWasm();
  return wasmCore().rosterCanOffload(m.repo, rungRef(q), kind, true);
};
function canOffload(m, q, kind) {
  if (!m || !q) return false;
  syncWasm();
  return wasmCore().rosterCanOffload(m.repo, rungRef(q), kind, false);
}
function routedFrac(m) {
  if (!m || !((m.facts.experts || 0) > 1)) return 0;
  if (m.facts.routed_frac > 0) return Math.min(0.98, m.facts.routed_frac);
  const tot = m.facts.params_total_b ?? m.params.advertised_total_b;
  const act = activeB(m);
  if (tot && act && act < tot) return Math.min(0.98, Math.max(0, (tot - act) / tot));
  return 0;
}
const lazyGib = (q, m) => q && q.lookupGib
  && (m ? canOffload(m, q, 'lookup') : (lazy && offload.has('lookup')))
  ? q.lookupGib : 0;
const residentGib = (q, m) => q && q.gib ? Math.max(0, q.gib - lazyGib(q, m)) : q && q.gib;
let budget = null;                  // gib of vram, or null
let reserve = 0;
const usable = () => budget === null ? null : Math.max(0, budget - reserve);

// memory placement of one rung across vram, system ram, and nvme (computed in rust/wasm).
function placement(m, q, vramRoomOverride, opts) {
  syncWasm();
  return wasmCore().rosterPlacement(
    m ? m.repo : '', rungRef(q),
    vramRoomOverride === undefined ? null : vramRoomOverride,
    serializeOpts(opts),
  );
}

// the quant ladder's ceiling and floor, and every other default, come from
// `registry/dashboard.yaml` through `docs/data.json`. they are judgements --
// how far up the ladder is worth climbing, how much of a box to hold back --
// and they were consts in the page where nothing but the page could read them
// and nobody reviewing the registry would find them. applyConfig fills them in
// before anything reads them.
let CAPS = [];
let FLOORS = [];
let cap = null;
let floor = null;
const parseBpwValue = (val, table, fallback) => {
  if (val == null || val === '' || val === 'none') return fallback;
  const hit = table.find(c => c[0] === val);
  if (hit) return hit[1];
  const n = Number(val);
  return Number.isFinite(n) && n >= 0 ? n : fallback;
};
const capBpw = () => parseBpwValue(cap, CAPS, Infinity);
const floorBpw = () => parseBpwValue(floor, FLOORS, 0);

// the cap and the floor pick a rung off a LADDER, and a ladder is a text
// model's problem: a speech or image model publishes one or two files and there
// is nothing to choose between. applying them there disqualified every non-text
// model on the roster -- 22 of 87 -- on a box with 116gib free.
//
// the bpw they compare is not trustworthy for those models either, which is why
// this is a rule about ladders rather than a wider cap. `bpw` is size over
// parameter count, and for a speech model the parameter count names a COMPONENT
// where the gguf carries several: qwen3-tts 0.6b ships a 1.23gib file tagged
// Q8_0 against a `0.6` figure counting only the talker, which computes to 17.7
// bits per weight. reading the tag instead is no better -- unsloth's
// UD-Q8_K_XL is genuinely ~11.8 bpw and the 11 ceiling excludes it correctly,
// which a tag saying `Q8` would undo.
const laddered = m => m.kind === 'text';

// the bits a plain quant tag names. `max q8` used to do nothing at all to a
// speech or image model -- the ceiling compares bits per weight, that number is
// not trustworthy there, so the whole test was skipped and z-image went on
// offering its f16 rung under a q8 ceiling. the TAG is trustworthy where the
// bpw is not: a repo that publishes `F16` and `Q8_0` is telling you which is
// which, and a speech repo publishes nothing more exotic than that.
//
// text models keep the bpw comparison, because there the tag is the thing that
// lies: unsloth's UD-Q8_K_XL is genuinely ~11.8 bpw and the ceiling excludes it
// correctly, which a tag reading `Q8` would undo.
function affordable(m, all, room) {
  if (!all || !all.length) return [];
  syncWasm();
  const r = room === Infinity || room === undefined ? null : room;
  return wasmCore().rosterSortRungs(m.repo, 'affordable', all.map(rungRef), r).map(i => all[i]);
}

const BPW_DISAGREE = 0.25;
const rungBpw = c => c.realBpw && c.bpw
  && Math.abs(c.realBpw - c.bpw) / c.bpw > BPW_DISAGREE ? c.realBpw : c.bpw;

const byQuality = (list, m) => {
  if (!list || list.length < 2) return [...(list || [])];
  syncWasm();
  return wasmCore().rosterSortRungs(m.repo, 'quality', list.map(rungRef)).map(i => list[i]);
};

let KV_BYTES = 2;                   // f16 keys and values, llama.cpp's default
let minCtx = 0;
let slots = 1;

const kvPerToken = a => a.latent
  ? a.latent * KV_BYTES : 2 * a.kv_heads * a.head_dim * KV_BYTES;

function kvGib(m, ctx) {
  if (!m || !ctx) return 0;
  syncWasm();
  return wasmCore().rosterKvGib(m.repo, ctx);
}

const trainCtx = m => m.facts.context_trained || m.facts.context_native;
const wantCtx = m => m.facts.context_native
  ? Math.min(minCtx, m.facts.context_native) : minCtx;

function fitContext(m) {
  syncWasm();
  return wasmCore().rosterFitContext(m.repo, expRef(m));
}

// every (repo, quant) this model can be read as: each of its repos, every rung
// that repo publishes. what the repo is (its role, the crispasr backend that
// reads it, whether its build drafts) rides on each of its rungs, and what the
// registry writes about one file rides on that rung alone.
let choicesOf = new WeakMap();
function quantChoices(m) {
  const repos = m.repos;
  if (repos && choicesOf.has(repos)) return choicesOf.get(repos);
  const seen = new Map();
  (repos || []).forEach(r => (r.available || []).forEach(a => {
    const key = r.repo + ':' + a.quant;
    if (seen.has(key)) return;
    // `file` is what to fetch, `quant` is what to call it. they differ where
    // a repo does not name its files after the tag -- whisper.cpp's
    // `ggml-large-v3-turbo-q8_0.bin` is the Q8_0 rung
    seen.set(key, {repo: r.repo, quant: a.quant, file: a.file || a.quant,
                   gib: a.gib, lookupGib: a.lookup_gib, bpw: a.bpw,
                   // what the file IS, where its tensor table has been read.
                   // `realBpw` is over the block geometry of every tensor;
                   // `bpw` beside it is file size over parameter count
                   types: a.types, realBpw: a.real_bpw,
                   measured_facets: a.measured_facets,
                   coreBpw: a.core_bpw, lookup: a.lookup,
                   nativeLossless: !!a.native_lossless,
                   hasMmproj: !!r.mmproj,
                   nativeReadout: !!(r.readout && r.readout.kind === 'native'),
                   role: r.role, speculative: r.speculative, crispasr: r.crispasr,
                   ...('draft' in a ? {draft: a.draft} : 'draft' in r ? {draft: r.draft} : {}),
                   // a package audio.cpp installs, which only it loads, and a
                   // pinned file it does not read
                   package: a.package, enginesOnly: a.engines_only || r.engines_only,
                   // a repo audio.cpp does not read, and a file whose own
                   // runtime keeps it off a release build
                   enginesNot: [...(r.engines_not || []), ...(a.engines_not || [])],
                   forkType: a.fork_type, runtime: a.runtime, voices: a.voices,
                   // the words for the tables that print text, and the parts --
                   // references and all -- for the page that links them
                   note: a.note ? proseText(a.note) : undefined, noteParts: a.note});
  }));
  const out = [...seen.values()];
  if (repos) choicesOf.set(repos, out);
  return out;
}

// whether a rung can draft at all. the capability is a property of the GGUF
// rather than of the model: `draft-mtp` needs the nextn head, which qwen ships
// only in the `-MTP-GGUF` build, so the plain build of the same model cannot
// draft however the model entry describes the method. it used to be answered
// about a REPO, which made choosing a build a decision about which of several
// repos to read a model from at all; it is a fact about the file.
const rungDrafts = c => c.speculative !== false;

// which rung this model is being READ as: the best-quality one whose footprint
// fits, out of every rung the registry lists for the model. the pool has always
// been the whole list -- `quantChoices` expands each entry's published files --
// and what used to be scoped to one repo was only the CHOICE, which is why a
// model could be reported as too big for a box with room for it: mimo v2.6 flash
// publishes 117.55 gib at its first-listed repo and 91.91 at its last, and the
// search stopped at the first.
//
// the same rule answers where there is no budget, with unlimited room -- so the
// ceiling and the floor still decide, and the best rung under them wins -- and
// where a repo publishes no file sizes (hy3), by type alone, since reporting it
// as too big would be a measurement this repo does not have. nothing the
// registry writes picks a rung.
//
// over whatever set the caller hands it, which is the whole pool for the fit and
// one repo's rungs once a reader has narrowed the choice by hand on the operate
// tab. same test either way, so the two cannot disagree about what fits.
// fastest first, for `best perf`: highest effective turn throughput, then decode
// speed, then vram-resident before ram-spilled, then smaller resident size, then
// quality tiebreak so identical-speed rungs keep the better quant/publisher.
const byPerf = (list, m) => {
  if (!list || list.length < 2) return [...(list || [])];
  syncWasm();
  return wasmCore().rosterSortRungs(m.repo, 'perf', list.map(rungRef)).map(i => list[i]);
};

function bestOf(m, all) {
  if (!all || !all.length) return null;
  syncWasm();
  const idx = wasmCore().rosterSortRungs(m.repo, 'best_of', all.map(rungRef));
  return idx.length ? all[idx[0]] : null;
}

let bestRungState = null;
let bestRungCache = new WeakMap();
function rungStateKey() {
  return budget + '|' + reserve + '|' + sram + '|' + fitMode + '|' + minCtx + '|' + slots + '|' + cap + '|'
    + floor + '|' + lazy + '|' + bestPerf + '|' + bandwidth + '|' + sramBw + '|' + nvmeBw
    + '|' + flops + '|' + [...offload].sort().join(',') + '|'
    + [...filters.engines].sort().join(',');
}
function bestRung(m) {
  const sk = rungStateKey();
  if (sk !== bestRungState) {
    bestRungState = sk;
    bestRungCache = new WeakMap();
  }
  if (bestRungCache.has(m)) return bestRungCache.get(m);
  syncWasm();
  const q = findRung(m, wasmCore().rosterBestRung(m.repo));
  bestRungCache.set(m, q);
  return q;
}

// --- speculative decoding ----------------------------------------------------
//
// drafting proposes n tokens and the target verifies them in ONE pass, keeping
// everything up to the first rejection. so the gain is tokens per target pass,
// and with a per-token acceptance p the expected yield is 1 + sum(p^k) over
// k=1..n -- geometric, which is why the terms past the third are worth almost
// nothing and why the registry drafts 3 for qwen3.8 and 6 for qwen3.6.
//
// p is a single number for every model, which is the weak part of this. it is
// set to the value that reproduces the only end-to-end measurement this repo
// holds: qwen3.8 27b on a strix halo under vulkan with the MTP predictor, at
// 16.68 / 14.24 / 12.74 t/s for UD-Q5_K_XL / Q6_K / Q8_0. against the same
// arithmetic without drafting that is 1.97x, 1.90x and 2.16x; 1 + sum(0.55^k,
// k=1..3) is 2.02. MODELS.md records the same log reporting acceptance between
// 0.546 and 0.88 on one model, so treat this as the middle of a wide range.
const DRAFT_ACCEPT = 0.55;

// the drafter's weights have to be resident either way; what differs is only
// whether the publisher put them in the quant or beside it. qwen's -MTP- build
// carries the head, so the quant already paid; gemma, deepseek and glimmer
// ship a sidecar, so it is added here and comes out of the vram budget.
const draftKind = m => (m.speculative || {}).type || '';
// `q` is the rung being charged: a build shipped without the head has no
// drafter to keep resident, a built-in MTP rung carries `draft: null` (0 gib),
// and a sidecar rung carries its own repo's sidecar (or cross-repo fallback).
function draftOfRung(m, q) {
  const s = (m && m.speculative) || {};
  if (!s.type) return null;
  const pick = q !== undefined ? q : activeQuant(m);
  if (pick && !rungDrafts(pick)) return null;
  if (pick && 'draft' in pick) return pick.draft || null;
  return s.draft || null;
}
const draftGib = (m, q) => ((draftOfRung(m, q) || {}).gib) || 0;
// what drafting yields, wherever the vendor ships a drafter. the read cost of
// the draft pass itself is NOT modelled -- for a head of half a gib beside 30
// of weights that is noise, for deepseek's 10gib dspark it is not -- so this
// is an upper bound, tightest where the drafter is smallest.
function draftYield(m, q = activeQuant(m)) {
  const n = (m.speculative || {}).n_max;
  if (!draftKind(m) || (q && !rungDrafts(q))) return 1;
  let out = 1, p = 1;
  for (let k = 0; k < (n || 3); k++) { p *= DRAFT_ACCEPT; out += p; }
  return out;
}

// which RUNTIMES load one rung. the model's engines answer wherever the rung
// says nothing of its own, and there is one place a rung does speak: crispasr
// reads the conversion whose backend the registry names and loads the others
// WITHOUT complaint, into noise -- cstr's qwen3-tts conversion and ours
// namespace their metadata differently and ship different codec tensor counts.
// so once any sibling declares a backend, the rungs that do not are not
// crispasr files, and a view whose runtimes are crispasr has no business
// ranking one. where nothing distinguishes them, they are all candidates.
//
// the rule is the operate tab's repo picker's, lifted to where the fit can use
// it: a rung no selected runtime loads never failed the fit, and ranking it at
// all is answering with a file nobody can serve. it is what made a 1.23 gib
// qwen3-tts file beat the 0.9 gib one crispasr loads -- more bits per parameter
// by its own tensor table, and no engine on the roster that reads it.
//
// gufo is the other rung that speaks: it loads the files its guide measured, so
// it is an engine for those rungs only, and for none where the guide names the
// checkpoint rather than a gguf.
//
// audio.cpp loads the package it installs and not the rung on the row, so its
// packages are rungs of their own that nothing else loads, and a pinned file no
// package downloads from is one it does not read.
const crispasrNamed = m => quantChoices(m).some(c => (c.crispasr || {}).backend);
const gufoLoads = (m, c) => ((m.gufo || {}).rungs || [])
  .some(r => r.repo === c.repo && r.quant === c.quant);
function rungEngines(m, c, named) {
  if (c.enginesOnly) return new Set(c.enginesOnly);
  const out = new Set(c.engine || []);
  if ((c.crispasr || {}).backend) out.add('crispasr');
  else if (named) (m.engines || []).forEach(e => { if (e !== 'crispasr') out.add(e); });
  else { if ((m.crispasr || {}).backend) out.add('crispasr');
         (m.engines || []).forEach(e => out.add(e)); }
  if (!gufoLoads(m, c)) out.delete('gufo');
  (c.enginesNot || []).forEach(e => out.delete(e));
  return out;
}

// the pool the choice is made from: every rung the registry lists that one of
// the runtimes this view has selected can actually load. no runtime picked is
// no runtime filter, which is also how the entries nothing here runs stay.
//
// audio.cpp is on by default for the speech models nothing else runs, so where
// another selected runtime loads the model, audio.cpp's rungs stand back:
// ranking them first would move every qwen3-tts and breeze-tts-2 row off the
// file crispasr serves and off the speaker list that file carries.
const FALLBACK_ENGINE = 'audio.cpp';
function rungPool(m) {
  syncWasm();
  return wasmCore().rosterRungPool(m.repo).map(r => findRung(m, r)).filter(Boolean);
}

const activeQuant = m => m._q !== undefined ? m._q : bestRung(m);
const readQuant = m => activeQuant(m) || smallestRung(m);

function smallestRung(m) {
  syncWasm();
  return findRung(m, wasmCore().rosterSmallestRung(m.repo));
}

const fitsBudget = m => {
  syncWasm();
  return wasmCore().rosterFitsBudget(m.repo);
};

const hfTag = q => (q.quant || q.file);
const quantAuthor = q => (q.repo || '').split('/')[0];

function fittingQuants(m) {
  syncWasm();
  return wasmCore().rosterFittingQuants(m.repo).map(r => findRung(m, r)).filter(Boolean);
}

// one row per model, or one per (model, quant). the expanded row inherits the
// model rather than copying it, so every column reads the same facts and only
// the quant differs -- and it carries its own score, because quant adjusted
// discounts by the quant, which is the whole reason to look at the ladder.
function expand(models) {
  if (!allQuants) return models;
  return models.flatMap(m => {
    const qs = fittingQuants(m);
    if (qs.length < 2) return [m];
    return qs.map(q => Object.assign(Object.create(m), {_q: q, _s: null}));
  });
}

// --- speed -------------------------------------------------------------------
//
// the two halves of inference are limited by two different things, so they read
// two different settings and neither is derivable from the other. generating a
// token reads every active weight and the whole cache once, which is bandwidth;
// prefilling a prompt multiplies through the same weights, which is flops.
//
// both selects take the SPEC SHEET number, because that is what a reader knows
// about their box, and the efficiencies below turn it into what the box does.
// they are rules of thumb rather than measurements -- decode streams weights
// almost perfectly, a prefill matmul lands nowhere near peak -- so the columns
// are worth an order of magnitude and a comparison between models, not a
// promise. 256 gb/s of strix halo through this arrives at the 160 gb/s
// build-tables measures.
let BW_EFFICIENCY = 0;
let SRAM_EFFICIENCY = 0.55;
let NVME_EFFICIENCY = 0.50;
let FLOPS_EFFICIENCY = 0;
let BANDWIDTHS = [];
let SRAM_BANDWIDTHS = [];
let NVME_BANDWIDTHS = [];
let FLOPSES = [];
let HARDWARE_PRESETS = [];
let bandwidth = 0;
let sramBw = 90;
let nvmeBw = 7;
let flops = 0;
let allQuants = false;             // one row per model, or one per rung offered
let bestPerf = false;              // pick fastest fitting rung instead of highest quality

const PERF_GEN = 512;
const NATIVE_LOSSLESS_SRC = {source: 'native checkpoint precision (lossless MXFP4/BF16 weights)',
                             file: 'scripts/build-viewer'};
const DYNAMIC_FITTED_SRC = {source: 'fitted dynamic mixed-precision curve (protected >=Q5 tensors)',
                            file: 'crates/core/src/roster.rs'};

// decode, prefill, and aggregate interactive turn performance (computed in rust/wasm).
function tgAt(m, q, ctx, opts) {
  if (!m || !q || activeB(m) === undefined) return null;
  syncWasm();
  return wasmCore().rosterPerf({
    repo: m.repo, kind: 'tg_at', rung: rungRef(q), ctx: ctx || 0, opts: serializeOpts(opts),
  });
}

function tgTps(m) {
  if (!m || activeB(m) === undefined) return null;
  syncWasm();
  return wasmCore().rosterPerf({repo: m.repo, kind: 'tg', exp: expRef(m)});
}

function ppAt(m, q, promptCtx, opts) {
  if (!m || activeB(m) === undefined) return null;
  syncWasm();
  return wasmCore().rosterPerf({
    repo: m.repo, kind: 'pp_at', rung: rungRef(q), ctx: promptCtx || 0, opts: serializeOpts(opts),
  });
}

function ppTps(m) {
  if (!m || activeB(m) === undefined) return null;
  syncWasm();
  return wasmCore().rosterPerf({repo: m.repo, kind: 'pp', exp: expRef(m)});
}

function perfEstimate(m, q, opts) {
  if (!m || activeB(m) === undefined) return null;
  syncWasm();
  const hasRung = arguments.length >= 2 && q !== undefined;
  return wasmCore().rosterPerf({
    repo: m.repo, kind: 'estimate', has_rung: hasRung,
    rung: hasRung ? rungRef(q) : null, exp: expRef(m), opts: serializeOpts(opts),
  });
}

const fitOf = m => m.fit_curve || D.retention.fitted.points;
const nEffOf = m => (m.fit_curve && m.n_eff) ? m.n_eff : 32;

function retentionParam(bpw, nEff) {
  return wasmCore().rosterRetentionParam(bpw, nEff ?? 32);
}

function curveFor(m, q) {
  syncWasm();
  const hasRung = arguments.length >= 2 || m._q !== undefined;
  const rq = arguments.length >= 2 ? q : m._q;
  const c = wasmCore().rosterCurve(m.repo, rungRef(rq), hasRung);
  const r = D.retention;
  const src = c.srcKind === 'measured' ? ((r.measured || {})[c.srcRepo] || [])[c.srcIdx]
    : c.srcKind === 'proxy' ? ((r.proxies || {})[c.srcRepo] || [])[c.srcIdx]
    : c.srcKind === 'native' ? NATIVE_LOSSLESS_SRC
    : c.srcKind === 'fitted-dynamic' ? DYNAMIC_FITTED_SRC
    : r.fitted;
  const out = {points: c.points, kind: c.kind, src, fit: fitOf(m), nEff: c.nEff,
               _m: m, _q: rq, _hasRung: hasRung};
  if (c.donorKind) { out.donorKind = c.donorKind; out.donorRepo = c.donorRepo; }
  return out;
}

const unusedSweeps = (m, c) => ((D.retention.measured || {})[m.repo] || [])
  .filter(s => s !== c.src);

const readCurve = (c, bpw) => c._hasRung
  ? retention(bpw, c._m, c._q) : retention(bpw, c._m);

function retention(bpw, m, q) {
  syncWasm();
  const hasRung = arguments.length >= 3 || m._q !== undefined;
  const rq = arguments.length >= 3 ? q : m._q;
  const useDefaultFit = Object.prototype.hasOwnProperty.call(m, 'fit_curve') && !m.fit_curve;
  return wasmCore().rosterRetention(m.repo, bpw, rungRef(rq), hasRung, useDefaultFit);
}

function retentionBpw(m, q) {
  if (!m || !q) return null;
  syncWasm();
  return wasmCore().rosterRetentionBpw(m.repo, rungRef(q));
}

function rungKeeps(m) {
  syncWasm();
  return wasmCore().rosterRungKeeps(m.repo, expRef(m));
}
const modelRetention = m => effective ? rungKeeps(m) ?? 1 : 1;

function belowCurve(m, q = m && activeQuant(m)) {
  if (!m || m.native_low_bpw) return false;
  return !!(q && rungBpw(q) && retentionBpw(m, q) < curveFor(m, q).points[0][0]);
}

let scaledSet = null;
let codeSet = null;
const scaledFacet = key =>
  (scaledSet || (scaledSet = new Set(D.retention.scaled))).has(key);
const codeFacet = key =>
  (codeSet || (codeSet = new Set(D.retention.code || D.retention.scaled))).has(key);

const discounted = m => Object.keys(m.facets).some(scaledFacet);

let evidenceOf = null;
function whyNotScaled(key) {
  if (!evidenceOf) {
    evidenceOf = {};
    D.retention.evidence.forEach(e => e.facets.forEach(k => { evidenceOf[k] = e; }));
  }
  return (evidenceOf[key] || {}).why || '';
}

function facetRetention(m, key) {
  syncWasm();
  return wasmCore().rosterFacet(m.repo, key, 'retention', expRef(m));
}

function facetValue(m, key) {
  syncWasm();
  return wasmCore().rosterFacet(m.repo, key, 'value', expRef(m));
}

let pctCache = null;

function facetPctRaw(m, key) {
  syncWasm();
  return wasmCore().rosterFacet(m.repo, key, 'pct_raw', expRef(m));
}

function facetPct(m, key) {
  syncWasm();
  return wasmCore().rosterFacet(m.repo, key, 'pct', expRef(m));
}

// whether a weighted factor is a question anybody asks of this model. one
// weight set spans text, speech and image, and a text model has no word error
// rate -- counting the speech sliders against it would read in the evidence
// column as MISSING EVIDENCE rather than as a question nobody put to it.
//
// a board-scored factor asks by CAPABILITY, from `board_needs`, which is
// resolve-ids' own table of what each source measures. kind is close and wrong
// at the edges: gemma 4 e4b is a text model with an audio encoder and voice
// arena publishes its word error rate, and reading `some text model carries
// this` off that one row put a transcription factor in every text model's
// denominator. anything not scored by a board -- a card claim, a forum, a
// per-language rate -- falls back to the kind, where it belongs.
function can(m) {
  const ins = m.modalities.input || [], outs = m.modalities.output || [];
  const out = new Set();
  if (m.kind === 'text') out.add('text');
  if (ins.includes('audio') && outs.includes('text')) out.add('transcribes');
  if (outs.includes('audio')) out.add('synthesizes');
  if (outs.includes('image')) out.add('draws');
  if (outs.includes('video')) out.add('animates');
  // a capability and not a shape: what a decision model emits is a probability,
  // which is no modality. `resolve-ids`' BOARD_NEEDS says the same thing about
  // what jevbench measures, and the two have to agree or the derive scores a
  // model the page then leaves out of the factor's denominator
  if (m.kind === 'decision') out.add('decides');
  if (m.kind === 'diarize') out.add('diarizes');
  return out;
}

let kindFacets = null;
function asked(m, key) {
  if (key === 'derived.perf') return m.kind === 'text' && perfEstimate(m) !== null;
  if (key === 'derived.evidence') return true;
  const need = (D.board_needs || {})[key.split('.')[0]];
  if (need) return can(m).has(need);
  if (!kindFacets) {
    kindFacets = {};
    D.models.forEach(x => {
      const s = kindFacets[x.kind] || (kindFacets[x.kind] = new Set());
      Object.keys(x.facets).forEach(k => s.add(k));
    });
  }
  const have = kindFacets[m.kind] || new Set();
  return key.endsWith('.*')
    ? [...have].some(k => k.startsWith(key.slice(0, -1)))
    : have.has(key);
}

// the composite: weighted mean of percentiles over the facets PRESENT, shrunk
// toward the middle by the weight that measured nothing.
//
// dividing by the weight actually used and stopping there is the obvious
// choice and the wrong one, and research/build-tables rejected it first: it
// redistributes the missing weight onto whatever the model DOES have, so a
// model measured by one source has that source counted twenty times harder
// than a model measured by seven. bonsai 27b took 19th of 92 that way, on a
// single forum percentile at weight 0.05 -- ahead of the qwen3.6 27b it is a
// 1-bit rebuild of, which carries six of the seven factors.
//
// so the uncovered weight is scored as the middle instead of as nothing. these
// are percentiles, whose median is 50 by construction, which is what makes the
// prior a constant rather than a fit: `unmeasured` becomes `typical`, which is
// the honest reading of an absence. a model measured on everything has no
// uncovered weight and is untouched by construction.
const SHRINK_PRIOR = 50;            // the percentile an unmeasured factor is worth
const SHRINK_LAMBDA = 0.5;          // how much of the uncovered weight speaks

// the prior cuts both ways, and only one of them is argued for above. it stops
// one good factor carrying a model up, and by the same arithmetic it stops one
// bad factor pulling it down: at 5% coverage the prior is 91% of the
// denominator, so the number is about the roster's median and not about the
// model. minicpm5 1b read 47 off a single 13th-percentile forum score, ahead of
// the 2b that beat it on that factor and on three more.
//
// so below this share of the asked weight there is no number worth printing,
// the same way there is none at zero coverage. this is a share of WEIGHT rather
// than a count of factors because the composite spends weight: four of the 0.05
// factors and one of the 0.3 ones are the same evidence, and `evidence` reports
// this share for that reason.
const COVER_FLOOR = 0.20;

// the weighted benchmark factors this view asks of a model, which is the loop
// `score` and `benchmark_cover` both walk (derived sliders blend after coverage)
const isDerivedKey = key => key === 'derived.perf' || key === 'derived.evidence';
const askedFactors = m => Object.entries(W)
  .filter(([key, w]) => w && !isDerivedKey(key) && relevant(key) && asked(m, key));

// what an unmeasured CODING factor is worth: halfway between the median and the
// model's own mean over the coding factors it WAS measured on. the median alone
// read qwen3.8 flash next at 75 -- in the 80s and 90s on the three coding
// boards that ran it, and missing the four that have not -- behind a one-bit
// rung measured everywhere. coding boards agree with each other far more than
// with the median, and the halfway keeps a model from being carried by
// predictions of itself. coding is the quant curve's own allowlist, the one set
// of factors already argued to measure the same thing; a missing preference
// vote or forum still reads as the median.
//
// the prediction reads every coding facet the model carries, weighted or not:
// read off the weighted ones alone, qwen3.5-27b's single swe-rebench p91 stood
// in for five boards while gbench, epoch and eleven language rates had it in
// the 30s. each board is averaged first so its eleven language rates are one
// voice, not eleven
function codingFill(m) {
  const from = Object.keys(m.facets)
    .filter(key => codeFacet(key) && relevant(key) && facetPct(m, key) !== null);
  if (!from.length) return {value: null, from};
  const boards = {};
  from.forEach(key => (boards[key.split('.')[0]] ||= []).push(chainPct(m, key)));
  const means = Object.values(boards).map(ps => ps.reduce((a, p) => a + p, 0) / ps.length);
  const own = means.reduce((a, p) => a + p, 0) / means.length;
  return {value: (own + SHRINK_PRIOR) / 2, from};
}

function chainPct(m, key) {
  syncWasm();
  return wasmCore().rosterFacet(m.repo, key, 'chain_pct', expRef(m));
}

function chainFill(m, key) {
  syncWasm();
  return wasmCore().rosterFacet(m.repo, key, 'chain_fill', expRef(m));
}

function score(m) {
  syncWasm();
  return wasmCore().rosterScore(m.repo, expRef(m));
}

const scored = m => (m._s || (m._s = score(m)));
const clearScores = () => { D.models.forEach(m => { m._s = null; }); };

function quantRuntimeTag(m, q) {
  if (!q) return '';
  if (q.forkType) return 'fork';
  const rt = (q.runtime && typeof q.runtime === 'object') ? q.runtime
    : (m.runtime && typeof m.runtime === 'object') ? m.runtime : null;
  if (!rt || rt.mainline !== false) return '';
  if (rt.fork === 'https://github.com/unslothai/llama.cpp') return 'unsloth';
  if (rt.fork) return 'fork';
  if (rt.patch) return 'patch';
  const pr = String(rt.tracking || '').match(/github\.com\/ggml-org\/llama\.cpp\/pull\/(\d+)/);
  if (pr) return rt.pr_state === 'merged' ? 'master' : 'pr#' + pr[1];
  return 'non-mainline';
}

function quantRuntimeHelp(m, q) {
  if (!q) return '';
  if (q.forkType) return `requires a llama.cpp fork supporting ${q.forkType}`;
  const rt = (q.runtime && typeof q.runtime === 'object') ? q.runtime
    : (m.runtime && typeof m.runtime === 'object') ? m.runtime : null;
  if (!rt || rt.mainline !== false) return '';
  if (!rt.fork && !rt.patch && rt.pr_state === 'merged' && rt.tracking) {
    return 'recent llama.cpp build (master): merged in ' + rt.tracking.split('/').slice(-2).join(' ')
      + ' (awaiting release tag capture)';
  }
  const parts = [];
  if (rt.fork) parts.push('fork ' + rt.fork.replace(/^https?:\/\/github\.com\//, '')
    + (rt.branch ? ` (${rt.branch} branch)` : ''));
  if (rt.patch) parts.push('patch in ' + rt.patch);
  if (rt.tracking) {
    const tags = [];
    if (rt.pr_state) tags.push(rt.pr_draft ? rt.pr_state + ' draft' : rt.pr_state);
    if (rt.pr_author) tags.push(rt.pr_author);
    if (rt.pr_maintainer) tags.push('maintainer');
    parts.push(rt.tracking.split('/').slice(-2).join(' ') + (tags.length ? ` (${tags.join(', ')})` : ''));
  }
  return parts.length ? 'non-mainline build: ' + parts.join(' / ') : 'non-mainline build';
}

// --- columns -----------------------------------------------------------------
//
// defined once: each column knows its label, how to pull a sortable value, and
// how to draw its cell. sorting, hiding and reordering are generic over this
// list rather than written per column.

const facetCell = (m, key, digits) => {
  const f = m.facets[key];
  if (!f) return '<td class="n faint">-</td>';
  const pct = facetPctRaw(m, key);
  const scaled = effective && scaledFacet(key) && modelRetention(m) < 1;
  // a number left alone under `quant adjusted` says so, rather than looking
  // like one the discount forgot
  const held = effective && !scaledFacet(key) && modelRetention(m) < 1;
  return `<td class="n${scaled ? ' eff' : ''}"${scaled
    ? ` title="${num(f.value, digits)} raw, x${facetRetention(m, key).toFixed(3)} `
      + `${curveFor(m).kind} retention at ${(activeQuant(m) || {}).bpw} bpw"`
    : held ? ` title="published as-is: ${esc(whyNotScaled(key))}"` : ''}>`
    + `<span class="bar" style="--w:${pct === null ? 0 : pct}%">`
    + `<span>${num(facetValue(m, key), digits)}</span></span></td>`;
};
const facetVal = (m, key) => m.facets[key] ? facetValue(m, key) : -1;

// an arithmetic estimate never wears the certainty of a measured column: no
// percentile bar behind it, and a `~` in front of the number
const tps = v => v >= 100 ? String(Math.round(v)) : num(v, 1);
const noEstimate = (on, hint) => on
  ? '<td class="n faint" title="it publishes no active parameter count, or nothing'
    + ' it publishes fits the budget">?</td>'
  : `<td class="n faint" title="${esc(hint)}">-</td>`;

const COLUMNS = [
  {k: 'rank', t: '#', num: true, get: m => m._rank,
   help: 'rank under the current weights. it renumbers when you change them',
   cell: m => `<td class="n faint">${m._rank}</td>`},
  {k: 'short', t: 'model', num: false, get: m => m.short,
   help: "the registry's name for it, and who publishes it",
   // the quant rides along here too: with one row per quant the name repeats,
   // and the `quant` column is one somebody may have hidden
   cell: m => `<td>${esc(m.short)}<span class="sub"> ${esc(m._q ? m._q.quant
     : m.publisher)}</span></td>`},
  {k: 'score', t: 'quality', num: true, get: m => scored(m).value ?? -1,
   help: 'weighted mean of benchmark percentiles (requires at least 20% weight coverage)',
   cell: m => {
     const s = scored(m);
     if (s.value === null) {
       return `<td class="n faint" title="${s.have
         ? `measured on ${pctOf(s.cover)} of the weight this view asks for, `
           + `under the ${pctOf(COVER_FLOOR)} a composite needs before it says `
           + `more about this model than about the middle of the roster`
         : 'none of the weighted factors measured this model'}">-</td>`;
     }
     // a percentile is a rank, so it steps rather than slides: the ladder can
     // hold one number over several rungs while the discount behind it moves
     // the whole way. say what the discount was, so a flat column reads as
     // "still ahead of everything" rather than as a number that never updated
     const r = modelRetention(m), q = activeQuant(m);
     // below the curve's lowest measured point the multiplier stops falling, so
     // the number is a floor rather than a prediction and has to say which
     const floored = effective && belowCurve(m)
       ? `; ${retentionBpw(m, q)} bpw is below the lowest rung the curve measured `
         + `(${curveFor(m).points[0][0]}), so this is its floor rather than a `
         + `prediction -- that arm already scored at chance`
       : '';
     const title = effective && r < 1 && q
       ? ` title="${num(s.value, 1)}, scored at x${r.toFixed(3)} `
         + `${curveFor(m).kind} retention for ${esc(q.quant)} at ${retentionBpw(m, q)} bpw${floored}"`
       : ` title="${num(s.value, 1)}"`;
     if (s.provisional) {
       return `<td class="n faint" title="${num(s.value, 1)}, provisional: too few roster `
         + `models share ${esc(s.board.join(', '))}, so it is ranked against that `
         + `board's open-weights rows rather than the roster">`
         + `<span class="bar" style="--w:${s.value}%"><span>${num(s.value, 0)}</span></span></td>`;
     }
     return `<td class="n"${title}><span class="bar" style="--w:${s.value}%">`
       + `<span>${num(s.value, 0)}</span></span></td>`;
   }},
  {k: 'evidence', t: 'evidence', num: true, get: m => scored(m).cover,
   help: 'share of active benchmark weight measured for this model (under 20%, quality is hidden)',
   cell: m => {
     const s = scored(m);
     const cls = s.cover >= 0.999 ? 'dim' : s.cover >= COVER_FLOOR ? 'warn' : 'faint';
     return `<td class="n ${cls}" title="${s.have} of ${s.want} weighted factors`
       + ` measured this model, ${pctOf(s.cover)} of the weight asked for">`
       + `${pctOf(s.cover)}</td>`;
   }},
  {k: 'kind', t: 'kind', num: false, get: m => m.kind,
   help: 'what the registry classifies it as: text, speech, image, video, decision or a crispasr pipeline kind',
   cell: m => `<td class="dim">${esc(m.kind)}</td>`},
  {k: 'params', t: 'params', num: true, get: m => m.facts.params_total_b ?? -1,
   help: 'total parameters, counted from the weights that ship. a * means the vendor advertises a different number; hover for both',
   cell: m => {
     const p = m.facts.params_total_b, adv = m.params.advertised_total_b;
     const act = m.params.advertised_active_b;
     if (!p && !adv) return '<td class="n faint">-</td>';
     // the counted total and the advertised one disagree by 7% on deepseek v4
     // flash, so the number is labelled rather than quietly averaged
     const off = p && adv && Math.abs(p - adv) / adv > 0.03;
     const shown = p || adv;
     const named = m.facts.params_source === 'name';
     const title = !p
       ? ` title="${adv}b, the vendor's figure; nothing here counted the tensors"`
       : named
         ? ` title="${p}b, taken from the name -- this repo's safetensors index does not add up"`
         : ` title="${p}b counted from the safetensors index${adv ? `, ${adv}b advertised` : ''}"`;
     return `<td class="n"${title}>${round1(shown)}b`
       + (off ? '<span class="sub" data-help="the counted total and the advertised one'
         + ' disagree by more than 3%; hover the number for both"> *</span>' : '') + '</td>';
   }},
  {k: 'active', t: 'active', num: true, get: m => activeB(m) ?? -1,
   help: 'parameters used per token. taken from the name a vendor encodes it in (-A3B), or artificial analysis where it has one. a dense model uses all of them, so it repeats the total',
   cell: m => {
     const a = activeB(m);
     if (a === undefined) return '<td class="n faint">-</td>';
     return `<td class="n">${round1(a)}b</td>`;
   }},
  {k: 'experts', t: 'experts', num: true, get: m => m.facts.experts ?? -1,
   help: 'active experts routed per token out of total experts',
   cell: m => {
     const e = m.facts.experts, a = m.facts.experts_active;
     if (e) return `<td class="n dim">${a ? a + ' / ' : ''}${e}</td>`;
     // a model activating far fewer parameters than it holds is a mixture
     // whose config did not name its experts in any key this reads. calling
     // that dense would be asserting something false
     const act = activeB(m), total = m.facts.params_total_b;
     if (act && total && act < total * 0.9) return '<td class="n faint"'
       + ' data-help="a mixture of experts, but its config does not publish the counts">?</td>';
     return '<td class="n faint">dense</td>';
   }},
  {k: 'ctx', t: 'train ctx', num: true, get: m => trainCtx(m) ?? -1,
   help: 'trained context length before RoPE or YaRN scaling',
   cell: m => `<td class="n">${ctxLabel(trainCtx(m)) || '<span class="faint">-</span>'}</td>`},
  {k: 'extctx', t: 'ext ctx', num: true, get: m => m.facts.context_native ?? -1,
   help: 'maximum context length with RoPE or YaRN scaling (what llama.cpp reads from the GGUF)',
   cell: m => {
     const ext = m.facts.context_native, r = m.facts.rope;
     if (!ext) return '<td class="n"><span class="faint">-</span></td>';
     return `<td class="n${r ? ' warn' : ' dim'}"${r
       ? ` title="${esc(r.type)} x${r.factor} over a ${ctxLabel(r.original)} trained`
         + ' window: extrapolated, not trained"' : ''}>${ctxLabel(ext)}</td>`;
   }},
  {k: 'fitctx', t: 'fits ctx', num: true, get: m => fitContext(m) ?? -1,
   help: 'longest f16 kv context that fits beside resident weights and reserve, capped at native context',
   cell: m => {
     if (!budget) return '<td class="n faint" title="set a vram budget under hardware">-</td>';
     const c = fitContext(m);
     if (c === null) return '<td class="n faint">-</td>';
     const full = c >= (m.facts.context_native || 0);
     return `<td class="n${full ? '' : ' warn'}">${ctxLabel(c)}</td>`;
   }},
  {k: 'quant', t: 'quant', num: false, get: m => (readQuant(m) || {}).quant || '',
   help: 'best fitting quant and publisher for the current hardware and runtime range',
   cell: m => {
     const q = readQuant(m);
     // two different nothings. an entry with no files published is a gap in the
     // roster, and an entry whose files no runtime on this page is known to
     // load is a fact about runtimes -- `does not fit` would blame the box for
     // either, and a dash says the roster is empty when it is not
     if (!q && quantChoices(m).length && !rungPool(m).length) {
       return '<td class="faint" title="no runtime this page offers is known to load it">no runtime</td>';
     }
     if (!q) return '<td class="faint" title="the roster carries no gguf for this entry">-</td>';
     const miss = !activeQuant(m);
     const rtTag = quantRuntimeTag(m, q);
     const rtHelp = rtTag ? quantRuntimeHelp(m, q) : '';
     const tip = miss
       ? 'nothing this repo publishes clears the budget and context set on the page: this is its smallest rung'
       : (rtHelp ? `${q.repo} -- ${rtHelp}` : q.repo);
     return `<td${miss ? ' class="warn"' : ''} title="${esc(tip)}">${esc(q.quant)}`
       + `<span class="sub"> ${esc(quantAuthor(q))}</span>`
       + (rtTag ? `<span class="sub${rtTag === 'master' ? '' : ' warn'}"> [${esc(rtTag)}]</span>` : '')
       + '</td>';
   }},
  {k: 'size', t: 'gib', num: true,
   get: m => {
     const q = readQuant(m);
     if (!q) return -1;
     const p = placement(m, q);
     const res = p.expsNvmeGib > 0 ? p.vramGib + p.ramGib : residentGib(q, m);
     return res + draftGib(m, q);
   },
   help: 'resident weight size in gib before kv cache (-l excludes lazy lookup table, -lru excludes nvme MoE experts, +d includes drafter, +ram shows system ram spill)',
   cell: m => {
     const q = readQuant(m);
     if (!q || q.gib === undefined) return '<td class="n"><span class="faint">-</span></td>';
     const d = draftGib(m, q), p = placement(m, q), l = p.nvmeGib, el = p.expsNvmeGib;
     const res = (el > 0 ? p.vramGib + p.ramGib : residentGib(q, m)) + d;
     const parts = [];
     if (l || el || d || p.ramGib > 0) parts.push(`${gib(q.gib)} weights`);
     if (p.ramGib > 0) parts.push(`(${gib(p.vramGib)} vram + ${gib(p.ramGib)} sys ram)`);
     if (l) parts.push(`- ${gib(l)} lazy table (--lazy-mode on)`);
     if (el) parts.push(`- ${gib(el)} nvme experts (--load-mode mmap)`);
     if (d) {
      const df = draftOfRung(m, q);
      parts.push(`+ ${gib(d)} for ${esc((df && df.file) || draftKind(m))}, the ${esc(draftKind(m))} head`);
    }
     return `<td class="n${!activeQuant(m) ? ' warn' : ''}"${parts.length ? ` title="${parts.join(' ')}"` : ''}>`
       + `${gib(res)}`
       + (d ? '<span class="sub"> +d</span>' : '')
       + (l ? '<span class="sub"> -l</span>' : '')
       + (el ? '<span class="sub"> -lru</span>' : '')
       + (p.ramGib > 0 ? '<span class="sub"> +ram</span>' : '') + '</td>';
   }},
  {k: 'kv', t: 'kv gib', num: true, get: m => kvGib(m, wantCtx(m)),
   help: 'f16 kv cache size in gib at the configured context length',
   cell: m => {
     const v = kvGib(m, wantCtx(m));
     if (!minCtx) return '<td class="n faint" title="set a context under hardware">-</td>';
     if (!m.facts.attn) return '<td class="n faint" title="its config publishes no attention geometry">?</td>';
     return `<td class="n dim">${gib(v)}</td>`;
   }},
  {k: 'keeps', t: 'keeps', num: true,
   get: m => discounted(m) ? rungKeeps(m) ?? -1 : -1,
   help: 'estimated fraction of full-precision quality retained at the selected quant',
   cell: m => {
     if (!discounted(m)) {
       return '<td class="n faint" title="quant adjusted touches none of this model\'s scores">-</td>';
     }
     if (m.native_low_bpw) {
       return '<td class="n faint" title="natively low-bpw weights, so not quantization loss">exempt</td>';
     }
     const k = rungKeeps(m), q = activeQuant(m);
     if (k === null) return '<td class="n faint">-</td>';
     return `<td class="n${effective ? '' : ' faint'}" title="${esc(q.quant)} at`
       + ` ${num(retentionBpw(m, q), 2)} bpw on the ${curveFor(m).kind} curve`
       + (belowCurve(m) ? ', below everything it measured, so a floor rather than a prediction' : '')
       + (effective ? '' : '. not applied while quant adjusted is off') + `">`
       + `${num(k * 100, 1)}%</td>`;
   }},
  {k: 'bpw', t: 'bpw', num: true, get: m => (readQuant(m) || {}).bpw ?? -1,
   help: 'average bits per weight of the selected quant file',
   cell: m => `<td class="n dim">${num((readQuant(m) || {}).bpw, 2) || '-'}</td>`},
  {k: 'perf', t: 'perf', num: true, get: m => (perfEstimate(m) || {}).tps ?? -1,
   help: 'effective turn throughput (~t/s for a 4k prompt + 512 reply at working context) combining prefill, kv-aware decode, drafting, and vram/ram/nvme offloading',
   cell: m => {
     const p = perfEstimate(m);
     if (!p) return noEstimate(bandwidth || flops, 'set bandwidth or compute under hardware');
     const badge = p.tier === 'nvme-lru' ? ' lru'
       : p.tier === 'hybrid' || p.tier === 'split' ? ' ram'
       : p.tier === 'vram+nvme' ? ' nvme' : '';
     const tip = `~${tps(p.tps)} t/s effective (${ctxLabel(p.promptTok)} prompt ${num(p.ttft, 1)}s`
       + ` + ${PERF_GEN} reply ${num(p.gen, 1)}s @ ${ctxLabel(p.workCtx)} ctx`
       + (p.tgWork ? `; decode ${tps(p.tgWork)} t/s` : '')
       + (p.ppPrompt ? `, prefill ${tps(p.ppPrompt)} t/s` : '')
       + (p.tokenTax && p.tokenTax > 1.01 ? `; x${num(p.tokenTax, 2)} low-bit token tax` : '')
       + `; ${p.tier})`;
     return `<td class="n dim" title="${esc(tip)}">~${tps(p.tps)}`
       + (badge ? `<span class="sub">${badge}</span>` : '') + '</td>';
   }},
  {k: 'tg', t: 'tg t/s', num: true, get: m => (tgTps(m) || {}).empty ?? -1,
   help: 'estimated decode speed in tokens/sec from bandwidth, active weights, and speculative yield (second figure at full context)',
   cell: m => {
     const t = tgTps(m);
     if (!t) return noEstimate(bandwidth, 'set a memory bandwidth under hardware');
     const decay = t.full < t.empty * 0.85;
     return `<td class="n dim" title="${tps(t.empty)} t/s with the cache empty`
       + (minCtx ? `, ${tps(t.full)} t/s with ${ctxLabel(minCtx)} of it resident` : '')
       + (t.draft > 1 ? `. includes x${t.draft.toFixed(2)} from ${esc(draftKind(m))}`
         + ` drafting ${(m.speculative.n_max || 3)} tokens; without it, `
         + `${tps(t.empty / t.draft)} t/s` : '')
       + `">~${tps(t.empty)}`
       + (decay ? `<span class="sub"> ${tps(t.full)}</span>` : '') + '</td>';
   }},
  {k: 'pp', t: 'pp t/s', num: true, get: m => ppTps(m) ?? -1,
   help: 'estimated prefill speed in tokens/sec from compute and active parameters',
   cell: m => {
     const v = ppTps(m);
     return v === null ? noEstimate(flops, 'set a compute figure under hardware')
       : `<td class="n dim">~${tps(v)}</td>`;
   }},
  {k: 'scicode', t: 'aa4 scicode', num: true, get: m => facetVal(m, 'aa4.scicode'),
   help: 'scicode pass rate on artificial analysis\' harness, from the v4 board. intelligence index v5 dropped it, so it carries less weight than frontiercode',
   cell: m => facetCell(m, 'aa4.scicode', 1)},
  {k: 'tbench', t: 'aa4 tbench', num: true, get: m => facetVal(m, 'aa4.terminalbench'),
   help: 'terminal-bench 2.1 pass rate: tool use and multi-step terminal work, from the v4 board. it carries less weight than terminal-bench 4.0 on v5',
   cell: m => facetCell(m, 'aa4.terminalbench', 1)},
  {k: 'gbench', t: 'gbench', num: true, get: m => facetVal(m, 'gbench.agentic'),
   help: 'gbench agentic coding score. models play generated games, so there is no problem set to train against',
   cell: m => facetCell(m, 'gbench.agentic', 3)},
  {k: 'swe', t: 'swe-reb', num: true, get: m => facetVal(m, 'swerebench.resolved'),
   help: 'swe-rebench resolved rate, on pull requests merged after the model shipped',
   cell: m => facetCell(m, 'swerebench.resolved', 1)},
  {k: 'arena', t: 'arena', num: true, get: m => facetVal(m, 'lmarena.rating'),
   help: 'style-controlled LMArena human-preference Elo',
   cell: m => facetCell(m, 'lmarena.rating', 0)},
  {k: 'community', t: 'community', num: true,
   get: m => facetVal(m, 'community.reddit-localllama'),
   help: 'mentions on r/LocalLLaMA, and how many of the opinionated ones were positive',
   cell: m => {
     const f = m.facets['community.reddit-localllama'];
     if (!f) return '<td class="n faint">-</td>';
     const a = f.approval;
     return `<td class="n"><span class="bar" style="--w:${f.pct || 0}%"><span>${f.mentions}`
       + (a === null || a === undefined ? '' : `<span class="sub"> ${a}%</span>`) + '</span></span></td>';
   }},
  {k: 'langs', t: 'best langs', num: false, get: m => (m.languages[0] || {}).lang || '',
   help: 'the languages gbench scored it highest on',
   cell: m => `<td class="dim">${esc(m.languages.slice(0, 3).map(l => l.lang).join(' ')) || '-'}</td>`},
  {k: 'bestfor', t: 'best for', num: false, get: m => (m.derived.best_for || [])[0] || '',
   help: 'the uses where it lands in the top third of the models measured on them',
   cell: m => `<td class="dim">${esc((m.derived.best_for || []).slice(0, 2).join(', ')) || '-'}</td>`},
  {k: 'think', t: 'thinking', num: false,
   get: m => (m.thinking.accepts || []).join(' / ') || (m.thinking.knob ? 'off / on' : ''),
   help: 'the thinking levels its chat template takes, with the default in bold',
   cell: m => {
     const t = m.thinking;
     if (!t.knob) return '<td class="faint"'
       + ' data-help="its chat template reads no thinking control, so there is nothing to set">'
       + 'none</td>';
     const undef = t.default === undefined && t.gate_default === undefined;
     return `<td class="dim"${undef
       ? ' data-help="no default: sending nothing injects no directive at all, so the model\'s own behaviour applies"'
       : ''}>${levels(t, ' / ')}${undef ? '<span class="sub"> ?</span>' : ''}</td>`;
   }},
  {k: 'infill', t: 'infill', num: false, get: m => infillStatus(m),
   help: 'fill-in-the-middle code completion support: native (fim-trained) or tokens (tokenizer tokens only)',
   cell: m => {
     const st = infillStatus(m);
     if (!st) return '<td class="faint">-</td>';
     const toks = (m.infill || {}).tokens;
     const tokStr = toks ? `${toks.prefix} / ${toks.suffix} / ${toks.middle}` : '';
     if (st === 'native') {
       return `<td class="dim" data-help="trained for fill-in-the-middle code completion (/infill)${tokStr ? ': ' + esc(tokStr) : ''}">native</td>`;
     }
     return `<td class="faint" data-help="tokenizer carries fim tokens (${esc(tokStr)}) but model is not marked fim-trained">tokens</td>`;
   }},
  {k: 'profiles', t: 'profiles', num: false, get: m => Object.keys(m.sampling).join(','),
   help: 'the sampling profiles the registry defines for it',
   cell: m => `<td class="dim">${esc(Object.keys(m.sampling).join(' ')) || '-'}</td>`},
  {k: 'spec', t: 'draft', num: false, get: m => m.speculative.type || '',
   help: 'the speculative decoding method it supports, if any',
   cell: m => `<td class="dim">${esc(m.speculative.type || '')}${m.speculative.n_max ? `<span class="sub"> n${m.speculative.n_max}</span>` : ''}</td>`},
  // the id rather than the hub's tag: 29 models declare the tag `other` and
  // sort together under it, which tells a reader nothing. the tier rides in the
  // cell because the filter acts on the tier, and a model that vanished should
  // be identifiable by the same column that explains why
  {k: 'license', t: 'license', num: false, get: m => licenseOf(m).id || '',
   help: 'declared licence and classification tier (permissive, restricted, or unknown)',
   cell: m => {
     const l = licenseOf(m);
     return `<td class="dim">${esc(l.id || '-')}`
       + `<span class="sub" title="${esc(l.why || tierHelp(l.tier))}"> ${esc(l.tier)}</span></td>`;
   }},
  {k: 'downloads', t: 'downloads', num: true, get: m => (m.card.hub || {}).downloads ?? -1,
   help: 'huggingface downloads last month. adoption, not quality',
   cell: m => `<td class="n dim">${(m.card.hub || {}).downloads ? fmt.format(m.card.hub.downloads) : '-'}</td>`},
  {k: 'repo', t: 'repo', num: false, get: m => m.repo,
   help: 'the huggingface repo. every join in this registry is keyed on it',
   cell: m => `<td class="dim">${esc(m.repo)}</td>`},
  {k: 'updated', t: 'updated', num: false, get: m => m.updated || '',
   help: 'most recent update across model weights, GGUF repos, and written assessment',
   cell: m => `<td class="dim">${m.updated || '-'}</td>`},
];

// the tier a licence nobody has classified lands in. spelled in
// registry/licenses.yaml; named here so the column, the filter and that file
// cannot disagree about it. the filter names no tier of its own -- it selects
// over whatever that file declares, so a fourth tier would need no code here.
//
// `license` is JOINED in build-viewer out of the captured string and the
// classification table, so this is a read rather than a derivation: the licence
// is a fact and the tier is a judgement, and neither moves when a reader moves
// a slider.
const UNKNOWN_TIER = 'unknown';
const licenseOf = m => m.license || {tier: UNKNOWN_TIER};
const tierHelp = k => ((D.licenses || []).find(t => t.k === k) || {}).help || '';

// which table columns read a scaled facet, so the header can say so
const SCALED_COLUMNS = {scicode: 'aa4.scicode', tbench: 'aa4.terminalbench',
                        gbench: 'gbench.agentic', swe: 'swerebench.resolved',
                        arena: 'lmarena.rating'};

// what the page opens on, all of it out of `registry/dashboard.yaml`: the
// column order and which of them start hidden, the box a reader is assumed to
// have, and the filters that are already pressed.
//
// `pp` and `tg` are hidden AND gated on their hardware figure: switching one
// on under the gear does nothing until there is a bandwidth or a compute
// number for it to read.
//
// the modality list is carried as a set because the filter tests membership
// and the share link carries a list, but the control is ONE choice: the shapes
// overlap rather than partition -- `audio to text` and `language models` share
// gemma 4, `any to text` contains both -- so picking two of them says less
// than picking the one that describes what you are after.
let DEFAULT_ORDER = [];
let DEFAULT_HIDDEN = [];
let DEFAULT_HARDWARE = {};
let DEFAULT_FLAGS = [];
let DEFAULT_MODALITIES = [];
let DEFAULT_MODALITY = '';
const col = k => COLUMNS.find(c => c.k === k);
// a column of `-` reads as missing data rather than as a setting you have not
// made, so the two estimates come and go with the hardware figure behind them
// instead of being one more thing to find under the gear
const NEEDS = {tg: () => !!bandwidth, pp: () => !!flops, perf: () => !!(bandwidth || flops)};
const available = k => !NEEDS[k] || NEEDS[k]();
const shown = () => order.filter(k => !hidden.has(k) && available(k));

// --- filtering ---------------------------------------------------------------

// what a model turns into what. `text` and `vision` used to be two chips you
// could hold down together, which said "a text model that also takes images"
// and could say nothing at all about the speech half of the roster -- there is
// no combination of two toggles that means audio in and text out. one list of
// shapes replaces them, and the shapes are the ones llama-swap-groups derives
// its group membership from, so a reader and a host name the same things.
//
// `text` stays first and stays the default because it is what a reader of this
// roster is usually after. it used to stay for a second reason -- MODELS.md's
// ranking blocks are generated by booting this page, so the default view WAS
// the document's roster -- and `research/dashboard-table` pins its own now,
// modality and flags both, because a ui default that rewrites a document is one
// decision doing two jobs.
//
// `language models` is the registry's own `kind`, which is a classification
// rather than a shape: it means an LLM you serve as a chat endpoint. that is
// neither a superset nor a subset of `any to text` -- 34 of its members take
// images,
// video or audio in, one of them emits embeddings and no text at all, and the
// twelve transcribers that DO emit text are `kind: speech` and not in it.
const MODALITIES = [
  {k: 'text', t: 'language models', test: m => m.kind === 'text',
   help: 'chat and completion language models'},
  {k: 'any2t', t: 'any to text', test: m => modOut(m, 'text'),
   help: 'all models that emit text (language models plus transcribers)'},
  {k: 't2t', t: 'text to text', test: m => m.kind === 'text'
     && !modIn(m, 'image') && !modIn(m, 'audio'),
   help: 'text in, text out, and nothing else in'},
  {k: 'v2t', t: 'vision to text', test: m => m.kind === 'text' && modIn(m, 'image'),
   help: 'takes images in, according to its own config'},
  // no `kind` test: this used to read `kind === 'speech'` on the grounds that an
  // LLM which merely accepts audio is not a transcription model, and the
  // evidence went the other way. crispasr carries a backend for gemma 4 and
  // voice arena publishes its word error rate in seven languages -- it
  // transcribes, in 140 languages, and a filter for `audio in, text out` that
  // hides it is answering a different question than the one it asks
  {k: 'a2t', t: 'audio to text', test: m => modIn(m, 'audio') && modOut(m, 'text'),
   help: 'transcription: audio in, text out, whether that is all it does or one of several things'},
  {k: 't2a', t: 'text to audio', test: m => modOut(m, 'audio'),
   help: 'speech synthesis'},
  {k: 't2i', t: 'text to image', test: m => modOut(m, 'image'),
   help: 'image generation'},
  // the same binary as `text to image` and a different output. without its own
  // chip a model that emits frames sits in the image roster answering a
  // question it was not asked, and its percentiles would be computed against
  // models no image board scores
  {k: 't2v', t: 'text to video', test: m => modOut(m, 'video'),
   help: 'video generation models run on stable-diffusion.cpp'},
  {k: 't2e', t: 'text to embeddings', test: m => modOut(m, 'embeddings'),
   help: 'embedding models'},
  // served, unlike the three pipeline kinds below it, and it answers nothing: it
  // reads a state and typed questions and returns a probability per option. so
  // it is in no shape at all -- `any to text` is right to leave it out, since it
  // emits no tokens -- and the kind is the only way to ask for it
  // a text model that measured as one joins them on its `decides:` block
  {k: 'decision', t: 'decisions', test: m => m.kind === 'decision' || !!m.decides,
   help: 'typed decision models emitting option probabilities in one pass (scored on JevBench and AA Decision)'},
  {k: 'diar', t: 'diarization', test: m => m.kind === 'diarize',
   help: 'diarization weights loaded via --diarize alongside or instead of an ASR pipeline'},
  // `post` and `translate` carry no `modalities` block so crispasr pipeline
  // tools do not mix into `any to text`.
  {k: 'post', t: 'transcript post', test: m => m.kind === 'post',
   help: 'punctuation and language ID applied after transcription (loaded via crispasr flags)'},
  {k: 'mt', t: 'translation', test: m => m.kind === 'translate',
   help: 'transcript translation models loaded by crispasr'},
  // audio.cpp non-speech families stay unshaped so music models do not mix into TTS.
  {k: 'sound', t: 'music & effects', test: m => m.kind === 'sound',
   help: 'music and sound-effect generation models (audio.cpp --family)'},
  {k: 'audio', t: 'audio to audio', test: m => m.kind === 'audio',
   help: 'audio-to-audio models: separation, enhancement, voice conversion, codecs (audio.cpp)'},
  {k: 'detect', t: 'audio analysis', test: m => m.kind === 'detect',
   help: 'audio analysis models: VAD, wake words, end-of-turn, tagging, alignment (audio.cpp)'},
];
const modIn = (m, x) => (m.modalities.input || []).includes(x);
const modOut = (m, x) => (m.modalities.output || []).includes(x);
// the shapes currently picked. nothing picked filters nothing out, so the test
// is a union over what IS picked rather than over the whole list.
const modsOn = () => MODALITIES.filter(x => filters.mods.has(x.k));
const inModality = m => !filters.mods.size || modsOn().some(x => x.test(m));

// the size band, as one predicate so the filter, the account of an empty table
// and the row's reset all answer for the same test. an unknown size cannot
// satisfy a band. this is the opposite of the rule the fit uses -- there a model
// with no context window has not FAILED to reach one, so it passes -- and the
// difference is what the filter is about: `fits vram` asks a question about a
// box and this one asks a question about the attribute itself. 32 entries
// publish no count, and answering "what is in the 1-4b class" with them at the
// top of the list is answering with the models whose size nobody knows.
// `!= null` rather than `!== null`, so an UNSET bound is off whether it is null
// or undefined: the strict test read an absent field as a bound that had been
// set, and every model publishing no parameter count -- 32 of them -- vanished
// from every view including the default one.
const fitsParams = m => {
  if (filters.minParams == null && filters.maxParams == null) return true;
  const tp = m.facts.params_total_b;
  return tp != null && (filters.minParams == null || tp >= filters.minParams)
    && (filters.maxParams == null || tp <= filters.maxParams);
};

// the band in the words a reader would use for it, since it reaches the empty
// table as the name of the thing to put down
const paramsBand = () => (filters.minParams != null && filters.maxParams != null)
  ? filters.minParams + '-' + filters.maxParams + 'b'
  : (filters.minParams != null ? 'at least ' : 'at most ')
    + (filters.minParams != null ? filters.minParams : filters.maxParams) + 'b';

// what each shape is ABOUT, in the same capability vocabulary `board_needs`
// uses. this is a claim about the VIEW rather than about whichever model in it
// happens to qualify, and that distinction is the whole point: eight models are
// `kind: text` and also transcribe -- the gemma 4 family, mimo v2.5, inkling --
// so asking "can any model here be asked this" turned on all 105 factors in
// both `language models` and `audio to text`, and the two lists came out
// byte-identical. it also put inkling 12th on an audio-to-text board on the
// strength of its reasoning scores, where its transcription evidence puts it
// 34th.
//
// `any to text` is the one that is genuinely about both, and says so: its help
// text calls it the language models plus the transcribers. the shapes with an
// empty list are the ones no board this repo collects rates at all.
const MODALITY_ABOUT = {
  text: ['text'], t2t: ['text'], v2t: ['text'],
  any2t: ['text', 'transcribes'],
  a2t: ['transcribes'], t2a: ['synthesizes'], t2i: ['draws'],
  t2v: ['animates'], t2e: [], decision: ['decides'], diar: ['diarizes'], post: [], mt: [],
};

// chip ids that were renamed, old -> new, so a share link or a script written
// against the old id reads the chip it meant rather than an empty filter.
// `decide` was the one verb among the kind ids; it is the kind's noun now
const MOD_RENAMED = {decide: 'decision'};
const knownMods = ks => ks.map(k => MOD_RENAMED[k] || k);

// the capabilities the current view is asking about, or null for no restriction
// -- nothing picked is every shape, so it is every question.
function askingAbout() {
  if (!filters.mods.size) return null;
  const out = new Set();
  filters.mods.forEach(k => (MODALITY_ABOUT[k] || []).forEach(c => out.add(c)));
  return out;
}

// whether the view is asking this question at all, as distinct from whether a
// model could answer it. a group with no declared capability is asked
// everywhere: `community` is the only one, because any model can be discussed.
function relevant(key) {
  if (key === 'derived.perf') {
    const about = askingAbout();
    return !about || about.has('text');
  }
  const need = (D.board_needs || {})[key.split('.')[0]];
  if (!need) return true;
  const about = askingAbout();
  return !about || about.has(need);
}

const infillTrained = m => (m.infill || {}).trained
  ?? Object.values(m.sampling || {}).some(p => (p.tuned || []).includes('fim'));
const infillStatus = m => (m.infill || {}).status || (infillTrained(m) ? 'native' : '');
const hasSpeechFeature = (m, k) => (m.speech_features || []).includes(k);

// boolean capability and fit flags (`fits` lives in the limit row; the rest populate `#features-ms`)
const FLAGS = [
  {k: 'fim', t: 'infill (fim)', test: m => infillTrained(m),
   help: 'trained for fill-in-the-middle code completion (/infill)'},
  {k: 'draft', t: 'speculative', test: m => !!m.speculative.type,
   help: 'the registry records a speculative decoding method for it'},
  {k: 'think', t: 'thinking knob', test: m => !!m.thinking.knob,
   help: 'its chat template reads a thinking control'},
  {k: 'clone', t: 'voice cloning', test: m => hasSpeechFeature(m, 'clone'),
   help: 'supports zero-shot or reference-clip voice cloning'},
  {k: 'design', t: 'voice design', test: m => hasSpeechFeature(m, 'design'),
   help: 'supports generating a voice from a text description'},
  {k: 'stream', t: 'streaming', test: m => hasSpeechFeature(m, 'stream'),
   help: 'supports real-time streaming audio input or output'},
  {k: 'fits', t: 'fits vram', test: m => fitsBudget(m),
   help: 'hide models with no quant that fits available memory'},
];

// a stored or shared filter set can name a flag this page no longer offers, the
// way a stored column order can name a column since dropped -- carrying the key
// would put it in every share link with nothing left to test it. the licence
// tiers get the same treatment against registry/licenses.yaml, which is what
// drops a stored `permissive` boolean rather than reading it as a tier
const knownFlags = ks => ks.filter(k => FLAGS.some(f => f.k === k));
const licenseTiers = () => (D.licenses || []).map(t => t.k);
const knownLicenses = ks => ks.filter(k => licenseTiers().includes(k));

function haystack(m) {
  return m._hay || (m._hay = [m.repo, m.short, m.match, m.facts.arch, m.facts.model_type,
    proseText(m.notes), m.card.summary, (m.derived.best_for || []).join(' '),
    ((m.card.hub || {}).tags || []).join(' '), Object.keys(m.tasks).join(' '),
    (m.repos || []).map(r => r.repo).join(' '),
    infillTrained(m) ? 'fim infill' : '',
    hasSpeechFeature(m, 'clone') ? 'voice cloning clone' : '',
    hasSpeechFeature(m, 'design') ? 'voice design' : '',
    hasSpeechFeature(m, 'stream') ? 'streaming' : ''].join(' ').toLowerCase());
}

// whether a selected runtime serves the model. where the model has files, one of
// them has to load: hy4 lists llama.cpp off its header arch while every file
// needs an open PR, and a row with no rung is one the vram filter passes
// unmeasured. a runtime that reads the checkpoint -- vllm, gufo where its guide
// names no gguf -- has no file to refuse.
function runsUnderFilter(m) {
  const picked = (m.engines || []).filter(e => filters.engines.has(e));
  const checkpoint = e => e === 'gufo' ? !((m.gufo || {}).rungs || []).length
    : !(RUNTIMES.find(r => r.k === e) || {gguf: true}).gguf;
  return picked.length > 0 && (!quantChoices(m).length || picked.some(checkpoint)
    || rungPool(m).length > 0);
}

function visible() {
  const q = filters.q.trim().toLowerCase();
  return D.models.filter(m => {
    if (q && !haystack(m).includes(q)) return false;
    if (filters.pubs.size && !filters.pubs.has(m.publisher)) return false;
    if (!inModality(m)) return false;
    if (!fitsParams(m)) return false;
    // no runtime selected means no runtime filter, the way no flags does. a
    // model with an EMPTY engine list is one nothing here loads, so it only
    // appears once the filter is off entirely
    if (filters.engines.size && !runsUnderFilter(m)) return false;
    // the same rule for the licence, over the tiers registry/licenses.yaml
    // declares. every model is in exactly one, so this is a pick rather than
    // the engines' any-of -- and selecting none is no licence filter, which is
    // how the restricted and the unclassified come back
    if (filters.licenses.size
        && !filters.licenses.has(licenseOf(m).tier)) return false;
    for (const f of filters.flags) {
      const flag = FLAGS.find(x => x.k === f);
      if (flag && !flag.test(m)) return false;
    }
    return true;
  });
}

function sorted(rows) {
  const c = col(sort.k) || col('score');
  const out = [...rows].sort((a, b) => {
    const x = c.get(a), y = c.get(b);
    const d = c.num ? (x - y) : String(x).localeCompare(String(y));
    // expanded rows of one model tie on everything the model owns, so the
    // quant breaks it and the ladder reads largest to smallest
    return d * sort.dir || a.short.localeCompare(b.short)
      || ((b._q || {}).gib || 0) - ((a._q || {}).gib || 0);
  });
  return out;
}

// snapshot of mutable view state for the wasm roster engine.
const rosterState = () => ({
  weights: W,
  budget, reserve, sram, fitMode, offload: [...offload],
  minCtx, slots, cap, floor, bandwidth, sramBw, nvmeBw, flops, effective, lazy, allQuants, bestPerf,
  sort, order, hidden: [...hidden],
  filters: {
    q: filters.q,
    pubs: [...filters.pubs],
    mods: [...filters.mods],
    flags: [...filters.flags],
    engines: [...filters.engines],
    licenses: [...filters.licenses],
    minParams: filters.minParams,
    maxParams: filters.maxParams,
  },
});

// the rows a table would draw, in order, each carrying the rank it landed at.
// rank is a position in the CURRENT ranking rather than a property of a model,
// so it renumbers when the weights move -- which is the point of it. split out
// of drawTable so that something with no dom can ask for the same list.
function rankedRows() {
  const byRepo = new Map(D.models.map(m => [m.repo, m]));
  syncWasm();
  const res = wasmCore().rosterRank();
  const sk = rungStateKey();
  if (sk !== bestRungState) {
    bestRungState = sk;
    bestRungCache = new WeakMap();
  }
  return res.rows.map(r => {
    const m = byRepo.get(r.repo);
    if (r.q) {
      const q = findRung(m, r.q);
      return Object.assign(Object.create(m), {_q: q, _s: r.score, _rank: r.rank});
    }
    if (r.best !== undefined) bestRungCache.set(m, findRung(m, r.best));
    m._s = r.score;
    m._rank = r.rank;
    return m;
  });
}

// --- configuration -----------------------------------------------------------

// every default, out of the payload. the config travels from
// `registry/dashboard.yaml` through `scripts/build-viewer` into
// `docs/data.json`, so the page, `aimbot` and MODELS.md read one copy
// of it and a judgement about what the ranking means lives beside the models
// it ranks. must run before anything renders, and before the page restores
// whatever a reader stored over the top.
function applyConfig(cfg) {
  CAPS = cfg.caps.map(c => [c.k, c.bpw === null ? Infinity : c.bpw, c.label]);
  FLOORS = cfg.floors.map(c => [c.k, c.bpw, c.label]);
  cap = cfg.hardware.cap;
  floor = cfg.hardware.floor;
  BW_EFFICIENCY = cfg.speed.bandwidth_efficiency;
  SRAM_EFFICIENCY = cfg.speed.sram_efficiency ?? 0.55;
  NVME_EFFICIENCY = cfg.speed.nvme_efficiency ?? 0.50;
  FLOPS_EFFICIENCY = cfg.speed.flops_efficiency;
  KV_BYTES = cfg.speed.kv_bytes;
  BANDWIDTHS = cfg.speed.bandwidths.map(b => [b.value, b.label]);
  SRAM_BANDWIDTHS = (cfg.speed.sram_bandwidths || []).map(b => [b.value, b.label]);
  NVME_BANDWIDTHS = (cfg.speed.nvme_bandwidths || []).map(b => [b.value, b.label]);
  FLOPSES = cfg.speed.flopses.map(f => [f.value, f.label]);
  HARDWARE_PRESETS = cfg.hardware_presets || [];
  DEFAULT_OFFLOAD = [...(cfg.hardware.offload || ['lookup', 'experts', 'components'])].sort();
  DEFAULT_ORDER = cfg.columns.order;
  DEFAULT_HIDDEN = cfg.columns.hidden;
  DEFAULT_HARDWARE = {...cfg.hardware, offload: DEFAULT_OFFLOAD};
  DEFAULT_FLAGS = cfg.filters.flags;
  DEFAULT_MODALITIES = cfg.filters.modalities;
  DEFAULT_MODALITY = cfg.filters.modalities[0];
  DEFAULT_ENGINES = cfg.filters.engines;
  DEFAULT_LICENSES = cfg.filters.licenses;
  RUNTIMES = cfg.runtimes;
  // a list in the config so the order it was written in survives a payload
  // written with sorted keys, and an object here because every caller looks a
  // preset up by name
  PRESETS = Object.fromEntries(cfg.presets.map(p => [p.k, {
    t: p.title,
    w: () => {
      if (!p.base) return {...(p.weights || {})};
      const w = {...D.weights};
      (p.drop_prefixes || []).forEach(pre => Object.keys(w).forEach(
        x => { if (x.startsWith(pre)) delete w[x]; }));
      return w;
    },
  }]));
}

// the named weightings and the runtimes a snippet can be written for. filled
// by applyConfig; declared here because the page reads both.
let PRESETS = {};
let RUNTIMES = [];

// the state a reader gets with nothing stored and nothing shared, which is the
// view MODELS.md is generated from. the page calls this and then layers its
// localStorage and any shared link over the top; a consumer with no browser
// calls it and stops, and the two therefore start from the same place.
function loadRoster(payload) {
  D = payload;
  applyConfig(D.config);
  W = {...D.weights};
  order = [...DEFAULT_ORDER];
  COLUMNS.forEach(c => { if (!order.includes(c.k)) order.push(c.k); });
  hidden = new Set(DEFAULT_HIDDEN);
  filters = {q: '', kind: new Set(), pub: '', pubs: new Set(),
             mods: new Set(DEFAULT_MODALITIES), flags: new Set(DEFAULT_FLAGS),
             engines: new Set(DEFAULT_ENGINES),
             licenses: new Set(DEFAULT_LICENSES),
             minParams: null, maxParams: null};
  budget = DEFAULT_HARDWARE.budget;
  reserve = DEFAULT_HARDWARE.reserve;
  sram = DEFAULT_HARDWARE.sram || 0;
  fitMode = DEFAULT_HARDWARE.fitMode || 'vram';
  offload = new Set(DEFAULT_OFFLOAD);
  minCtx = DEFAULT_HARDWARE.minCtx;
  slots = Math.max(1, Math.floor(DEFAULT_HARDWARE.slots || 1));
  cap = DEFAULT_HARDWARE.cap;
  floor = DEFAULT_HARDWARE.floor;
  bandwidth = DEFAULT_HARDWARE.bandwidth;
  sramBw = DEFAULT_HARDWARE.sramBw || 90;
  nvmeBw = DEFAULT_HARDWARE.nvmeBw || 7;
  flops = DEFAULT_HARDWARE.flops;
  effective = true;
  lazy = offload.has('lookup');
  allQuants = false;
  bestPerf = false;
  scaledSet = null;
  codeSet = null;
  evidenceOf = null;
  pctCache = null;
  kindFacets = null;
  choicesOf = new WeakMap();
  bestRungState = null;
  bestRungCache = new WeakMap();
  clearScores();
  wasmSyncedKey = null;
  wasmCore().rosterLoad(payload);
  return D;
}

// one place to apply the settings a caller without controls would otherwise
// have to reach in and set, which is what a cli is. every field is optional and
// an absent one leaves the default alone.
function applySettings(o) {
  o = o || {};
  if (o.hardware) {
    const hp = HARDWARE_PRESETS.find(p => p.k === o.hardware);
    if (hp) {
      if (hp.budget !== undefined) budget = hp.budget > 0 ? hp.budget : null;
      if (hp.reserve !== undefined) reserve = hp.reserve;
      if (hp.sram !== undefined) sram = Math.max(0, hp.sram);
      if (hp.bandwidth !== undefined) bandwidth = hp.bandwidth;
      if (hp.sramBw !== undefined) sramBw = hp.sramBw;
      if (hp.nvmeBw !== undefined) nvmeBw = hp.nvmeBw;
      if (hp.flops !== undefined) flops = hp.flops;
    }
  }
  // zero is the page's way of saying no budget rather than a budget of none,
  // which is what its own `#ram` control does with it
  if (o.ram !== undefined && o.ram !== null) budget = o.ram > 0 ? o.ram : null;
  if (o.reserve !== undefined && o.reserve !== null) reserve = o.reserve;
  if (o.sram !== undefined && o.sram !== null) sram = Math.max(0, o.sram);
  if (o.fitMode) {
    fitMode = o.fitMode;
    if (fitMode === 'all') filters.flags.delete('fits');
    else filters.flags.add('fits');
  }
  if (o.offload && Array.isArray(o.offload)) {
    offload = new Set(o.offload);
    lazy = offload.has('lookup');
  }
  if (o.ctx !== undefined && o.ctx !== null) minCtx = o.ctx;
  if (o.slots !== undefined && o.slots !== null) slots = Math.max(1, Math.floor(o.slots));
  if (o.cap) cap = o.cap;
  if (o.floor) floor = o.floor;
  if (o.bandwidth !== undefined && o.bandwidth !== null) bandwidth = o.bandwidth;
  if (o.sramBw !== undefined && o.sramBw !== null) sramBw = o.sramBw;
  if (o.nvmeBw !== undefined && o.nvmeBw !== null) nvmeBw = o.nvmeBw;
  if (o.flops !== undefined && o.flops !== null) flops = o.flops;
  if (o.raw !== undefined) effective = !o.raw;
  if (o.lazy !== undefined && o.lazy !== null) {
    lazy = !!o.lazy;
    if (lazy) offload.add('lookup'); else offload.delete('lookup');
  }
  if (o.ladder !== undefined) {
    allQuants = !!o.ladder;
    if (allQuants) bestPerf = false;
  }
  if (o.bestPerf !== undefined) {
    bestPerf = !!o.bestPerf;
    if (bestPerf) allQuants = false;
  }
  // the page opens with filters already on, so naming one REPLACES that
  // default and `all` drops the four of them
  if (o.all) {
    filters.mods = new Set(); filters.flags = new Set(); filters.engines = new Set();
    filters.licenses = new Set();
  }
  if (o.modalities && o.modalities.length) filters.mods = new Set(knownMods(o.modalities));
  if (o.flags && o.flags.length) filters.flags = new Set(o.flags);
  if (o.engines && o.engines.length) filters.engines = new Set(o.engines);
  if (o.licenses && o.licenses.length) filters.licenses = new Set(o.licenses);
  if (o.publishers && o.publishers.length) filters.pubs = new Set(o.publishers);
  if (o.minParams !== undefined && o.minParams !== null) filters.minParams = o.minParams;
  if (o.maxParams !== undefined && o.maxParams !== null) filters.maxParams = o.maxParams;
  if (o.grep) filters.q = o.grep;
  if (o.weights && PRESETS[o.weights]) W = PRESETS[o.weights].w();
  if (o.sort) {
    const c = col(o.sort);
    // a number reads largest first and a name reads A first, which is what the
    // page does when a header is clicked for the first time
    sort = {k: o.sort, dir: o.asc === undefined || o.asc === null
            ? (c && c.num ? -1 : 1) : (o.asc ? 1 : -1)};
  } else if (o.asc !== undefined && o.asc !== null) {
    sort = {k: sort.k, dir: o.asc ? 1 : -1};
  }
  clearScores();
}

// what the page offers, read off this file rather than restated by a consumer.
// a column added here is askable from the cli the same day.
const vocabulary = () => ({
  columns: COLUMNS.map(c => ({k: c.k, t: c.t, num: !!c.num, help: c.help || ''})),
  modalities: MODALITIES.map(m => ({k: m.k, t: m.t, help: m.help || ''})),
  renamed: {modalities: MOD_RENAMED},
  flags: FLAGS.map(f => ({k: f.k, t: f.t, help: f.help || ''})),
  presets: Object.keys(PRESETS).map(k => ({k: k, t: PRESETS[k].t})),
  hardware_presets: HARDWARE_PRESETS.map(p => ({k: p.k, t: p.label})),
  engines: [...new Set(D.models.flatMap(m => m.engines || []))].sort(),
  publishers: [...new Set(D.models.map(m => m.publisher))].sort(),
  caps: CAPS.map(c => c[0]), floors: FLOORS.map(c => c[0]),
  fit_modes: FIT_MODES.map(m => m.k),
  offloads: OFFLOAD_KINDS.map(o => o.k),
  licenses: (D.licenses || []).map(t => ({k: t.k, t: t.label || t.k,
                                          help: t.help || ''})),
});

// how many models each active filter is responsible for removing, so a caller
// can say WHY the roster is shorter than the registry. one pass per filter with
// that filter ALONE, which is the number a reader is asking for -- "this many
// are not permissive" -- rather than the marginal one, which depends on the
// order they happen to be applied in and is a fact about nothing. they overlap,
// so they do not sum to the difference, and a caller printing them should say
// so rather than imply an accounting.
const filterCounts = () => {
  syncWasm();
  return wasmCore().rosterFilterCounts();
};

// the current hardware, for a caller that wants to print what it answered under
const hardware = () => ({budget, reserve, sram, fitMode, offload: [...offload].sort(),
                         minCtx, slots, cap, floor, effective, lazy,
                         bandwidth, sramBw, nvmeBw, flops});

// under node this is a module; inlined into the page it is not, and the page
// reads every one of these as a plain global from the same scope.
if (typeof module !== 'undefined' && module.exports) {
  const fs = require('fs'), path = require('path');
  const buf = fs.readFileSync(path.join(__dirname, '..', 'docs', 'aimbot.wasm'));
  const ex = new WebAssembly.Instance(new WebAssembly.Module(buf), {}).exports;
  const enc = new TextEncoder(), dec = new TextDecoder();
  const rpc = req => {
    const bytes = enc.encode(JSON.stringify(req));
    const ptr = ex.alloc(bytes.length);
    new Uint8Array(ex.memory.buffer, ptr, bytes.length).set(bytes);
    const packed = ex.call(ptr, bytes.length);
    ex.dealloc(ptr, bytes.length);
    const outPtr = Number(packed >> 32n), outLen = Number(packed & 0xffffffffn);
    const text = dec.decode(new Uint8Array(ex.memory.buffer, outPtr, outLen));
    ex.dealloc(outPtr, outLen);
    const res = JSON.parse(text);
    if (res.err) throw new Error(res.err);
    return res.ok;
  };
  NODE_CORE = {
    wasm: true,
    rosterLoad: payload => rpc({op: 'roster_load', payload}),
    rosterSync: state => rpc({op: 'roster_sync', state}),
    rosterSetMeasured: (repo, curves) => rpc({op: 'roster_set_measured', repo, curves: curves ?? null}),
    rosterRank: state => rpc({op: 'roster_rank', state: state || null}),
    rosterFilterCounts: state => rpc({op: 'roster_filter_counts', state: state || null}),
    rosterBestRung: repo => rpc({op: 'roster_best_rung', repo}),
    rosterSmallestRung: repo => rpc({op: 'roster_smallest_rung', repo}),
    rosterRungPool: repo => rpc({op: 'roster_rung_pool', repo}),
    rosterFittingQuants: repo => rpc({op: 'roster_fitting_quants', repo}),
    rosterFitsBudget: repo => rpc({op: 'roster_fits_budget', repo}),
    rosterSortRungs: (repo, mode, rungs, room) =>
      rpc({op: 'roster_sort_rungs', repo, mode, rungs, room: room ?? null}),
    rosterCanOffload: (repo, rung, kind, runtimeOnly) =>
      rpc({op: 'roster_can_offload', repo, rung: rung || null, kind, runtime_only: !!runtimeOnly}),
    rosterPlacement: (repo, rung, room, opts) =>
      rpc({op: 'roster_placement', repo, rung: rung || null, room: room ?? null, opts: opts || null}),
    rosterKvGib: (repo, ctx) => rpc({op: 'roster_kv_gib', repo, ctx}),
    rosterFitContext: (repo, exp) => rpc({op: 'roster_fit_context', repo, exp: exp || null}),
    rosterPerf: req => rpc(Object.assign({op: 'roster_perf'}, req)),
    rosterCurve: (repo, rung, hasRung) =>
      rpc({op: 'roster_curve', repo, rung: rung || null, has_rung: !!hasRung}),
    rosterRetention: (repo, bpw, rung, hasRung, useDefaultFit) =>
      rpc({op: 'roster_retention', repo, bpw, rung: rung || null,
           has_rung: !!hasRung, use_default_fit: !!useDefaultFit}),
    rosterRetentionBpw: (repo, rung) => rpc({op: 'roster_retention_bpw', repo, rung: rung || null}),
    rosterRetentionParam: (bpw, nEff) => rpc({op: 'roster_retention_param', bpw, n_eff: nEff}),
    rosterRungKeeps: (repo, exp) => rpc({op: 'roster_rung_keeps', repo, exp: exp || null}),
    rosterFacet: (repo, key, kind, exp) =>
      rpc({op: 'roster_facet', repo, key, kind, exp: exp || null}),
    rosterScore: (repo, exp) => rpc({op: 'roster_score', repo, exp: exp || null}),
  };
  module.exports = {loadRoster, applySettings, rankedRows, vocabulary, hardware,
                    filterCounts, licenseOf, lazyGib, residentGib, placement,
                    runtimeSupportsOffload, canOffload, routedFrac,
                    visible, sorted, expand, col, shown, scored, activeQuant, readQuant,
                    fittingQuants, quantChoices, rungPool, rungEngines,
                    unusedSweeps, kvGib, fitContext, tgTps, ppTps, perfEstimate,
                    modelRetention, rungKeeps, retention, retentionParam, retentionBpw,
                    curveFor, belowCurve, discounted, scaledFacet, codeFacet, facetRetention,
                    facetValue, facetPctRaw,
                    FIT_MODES, OFFLOAD_KINDS, HARDWARE_PRESETS,
                    COLUMNS, MODALITIES, FLAGS, proseText, esc, num, gib, ctxLabel};
}
