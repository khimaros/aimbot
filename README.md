# aimbot

a single-source model registry, benchmark research corpus, interactive dashboard, and Rust CLI for choosing and serving local open-weights models.

## facts vs policy

aimbot separates shared facts from host-specific policy:

- **facts** live here: parameter counts, GGUF sizes and tensor mixes, native context, chat-template role and thinking behavior, `llama.cpp` architecture history, and benchmark scores.
- **policy** stays in each consumer's host config: which models to run, at what context, on which hardware, and under which sampling profile.

rule of thumb: if two consumers can reasonably disagree about a setting, it is policy.

## repository layout

```
registry/models.yaml            per-model facts keyed by Hugging Face base repo
registry/sampling.yaml          named sampling profiles and vocabularies
registry/layouts.yaml           decision-model prompt layouts (for Verdict)
registry/licenses.yaml          license tier classifications
registry/dashboard.yaml         dashboard weights, presets, hardware defaults, trusted publishers
crates/                         Rust workspace:
                                  aimbot-core (shared ranking, fit, and host logic)
                                  aimbot-wasm (docs/aimbot.wasm for the web UI)
                                  aimbot (CLI for queries and host operations)
scripts/roster.js               pure JS mirror of aimbot-core arithmetic (parity-tested)
scripts/build-viewer            builds docs/index.html, docs/data.json, docs/runtime.json
scripts/viewer.html             dashboard DOM shell
scripts/models-validate         registry consistency checks
scripts/resolve-{ids,turns,samplers,runtime,readout}
                                derivers that fill generated blocks in registry/models.yaml
scripts/sweep                   runs the full collect -> derive -> build -> check pipeline
docs/                           GitHub Pages dashboard and generated payloads
research/                       collectors, analysis scripts, and point-in-time captures
MODELS.md                       generated benchmark comparison report
CONTRIBUTING.md                 sweep workflow, prose rules, and how to add models
ROADMAP.md                      high-level project roadmap
```

each model is keyed by its Hugging Face base repo (`owner/Model`) so every collector joins on one canonical ID.

## quick start

build and query the roster from a terminal:

```
make bin
target/release/aimbot                                                  # default ranked view
target/release/aimbot --list                                           # available columns, filters, presets
target/release/aimbot --ram 24 --reserve 2 --ctx 32768 --limit 10
target/release/aimbot --hardware desktop-4090-64 --ctx 32768 --fit hybrid --best-perf --sort perf
target/release/aimbot --grep qwen --columns short,quant,size,perf,score --json
target/release/aimbot --modality a2t --columns short,kind,langs
target/release/aimbot --weights coding --limit 10
target/release/aimbot --min-params 1b --max-params 4b --sort params --asc
target/release/aimbot --all --sort downloads --json
```

host serving and cache management:

```
target/release/aimbot generate --config host.yaml --out llama-swap.yaml --manifest host-manifest.json
target/release/aimbot validate --config host.yaml
target/release/aimbot groups --config host.yaml --check llama-swap.yaml
target/release/aimbot requirements --config host.yaml --json
target/release/aimbot argv Qwen/Qwen3.8-Flash-Next --quant UD-IQ4_XS --profile tool-use
target/release/aimbot locate --single unsloth/Z-Image-Turbo-GGUF:Q8_0
target/release/aimbot refs --config host.yaml
target/release/aimbot prefetch --config host.yaml --yes
target/release/aimbot cleanup --config host.yaml --dry-run
target/release/aimbot clients                                          # reads ~/.config/aimbot/clients.yaml
target/release/aimbot clients --api-base http://localhost:7860/v1 ~/.pi/agent/models.json
target/release/aimbot link --config host.yaml --prune
target/release/aimbot data update                                      # refresh data.json + runtime.json from latest release
target/release/aimbot data status
```

## the `aimbot` binary

`aimbot` is a standalone Rust binary that embeds `docs/data.json`, `docs/runtime.json`, and example host configs (`examples/default.yaml`, `gpu-24.yaml`, `mac-64.yaml`, `strix-halo-128.yaml`). it runs without a git checkout, Node, or Python.

prebuilt binaries (`aimbot-vX.Y.Z-<target>.tar.gz`), `data.json`, `runtime.json`, `SHA256SUMS`, and the GitHub Pages dashboard (`docs/`) are published automatically whenever a `vX.Y.Z` tag is pushed.

### querying the roster

calling `aimbot` with no subcommand (or with query flags) runs the same fit, KV cache, retention, and scoring engine as the web dashboard.

- **defaults**: match the dashboard (128 GiB memory, 12 GiB reserve, 128k context, `max q8` cap, language models that fit on default runtimes, all license tiers).
- **overrides**: passing `--modality`, `--flag`, `--engine`, or `--license` replaces that default; `--all` clears all filters; `--ram 0` removes memory limits.
- **parameter bounds**: `--min-params` and `--max-params` filter by model parameter class (excluding entries with no published parameter count).
- **filter accounting**: the footer lists each active filter and how many models it hides on its own.
- **output formats**: default padded table, `--tsv` for scripts, and `--json` for full-precision values.

### host operations

a host config (`--config`, default `~/.config/aimbot/models.yaml`, fallback `/etc/aimbot/models.yaml`) declares hardware, enabled engines, resident models, swap groups, and served entries (`extends:` inherits from `examples/`). `aimbot generate` derives server flags, drafters, speech backends, license gates, image components, samplers, thinking settings, `--chat-template-file` overrides (from per-repo `chat_template:` plus host `templates_dir`), mmproj-gated input modalities, and prompt cache headroom, writing `llama-swap.yaml` (default `$XDG_STATE_HOME/aimbot/llama-swap.yaml`) and an optional neutral `--manifest` JSON file.

- **engine selection**: an entry without `engine:` uses the registry's recommended runtime for that rung (mainline `llama.cpp` when supported, `unslothai/llama.cpp` when required, `crispasr` for speech backends, `stable-diffusion.cpp` for image pipelines). use `substitute:` or per-entry `engine:` to override. an unenabled engine fails explicitly.
- **`validate`**: checks registry references, profiles, engines, context limits (including the 4x YaRN ceiling), and memory budgets.
- **`groups`**: prints derived swap-group membership or diffs against a live `llama-swap.yaml` (`--check`).
- **`requirements`**: prints the engines and `llama.cpp` build requirements (minimum mainline `since` tag, upstream PRs with live status, forks/branches, and patches) needed by a host config; the same `requirements` block and per-entry `runtime` metadata also ship inside `--manifest host-manifest.json`.
- **`argv`**: prints the runnable server command for a single model and rung (with `--json` also emitting `runtime` metadata, including required PRs or forks).
- **`locate`, `refs`, `prefetch`, `cleanup`**: inspect the local Hugging Face cache (`HF_HUB_CACHE` / `HF_HOME`) directly, handling sharded GGUFs and scaled LoRAs, calling `hf` only for downloads and full-repo removals. `prefetch` scans repos in parallel with `[i/N]` progress, narrows sidecars (`mmproj`, `dspark`, `mtp`, `dflash`, `eagle3`) to the single `.gguf` file loaded by `llama-server`, streams native `hf` progress on a TTY, and polls `blobs/` periodically on non-TTY logs (`AIMBOT_PROGRESS_SECS`, `-q`, `-v`). `cleanup` prunes unreferenced repos, repairs broken pointers (`--repair`), and removes orphaned `*.incomplete` / `*.downloadInProgress` blobs while skipping active downloads.
- **`clients`**: syncs `pi`, `opencode`, `goose`, `qwen`, and `llm` configs from live `/v1/models` (`--api-base`), offline host configs (`--config` / `--swap`), or declarative `~/.config/aimbot/clients.yaml` (`--clients-config`) supporting `files:` with `~/` expansion, per-file `source:` bindings for `goose`, and multi-endpoint `sources:` (`local: true` tries live first and falls back offline; unreachable sources warn and keep existing entries unless `optional: false`). writes are atomic via temp file and rename.
- **`link`**: maintains deterministic symlinks under `${models_dir}` (default `$XDG_CACHE_HOME/aimbot/models`, overrideable via `AIMBOT_MODELS_DIR` or `vars.models_dir`) pointing into Hugging Face snapshots so local-path runtimes run without commit-hash churn.
- **`data`**: refreshes cached `data.json` and `runtime.json` under `$AIMBOT_DATA_DIR` (default `$XDG_DATA_HOME/aimbot`, fallback `~/.local/share/aimbot`) without rebuilding the binary. `aimbot data update` fetches from the latest GitHub Release (verifying `SHA256SUMS`, `runtime.json` schema version, and roster compatibility before writing atomically); `--tag vX.Y.Z`, `--pages` (rolling GitHub Pages data), and `--url BASE_URL` select alternate sources. `aimbot data status` inspects active data and `aimbot data reset` reverts to embedded data; cached tags older than the binary's version are ignored automatically.

## registry schema

a trimmed entry in `registry/models.yaml`:

```yaml
Qwen/Qwen3.8-27B:
  kind: text
  name: {short: qwen3.8 27b, match: 'qwen\s*-?3\.8[\s-]*27b|qwen3\.8-27b'}
  repos:
    - repo: unsloth/Qwen3.8-27B-GGUF
      files:
        Q8_0:
          note: measured +0.02% perplexity against bf16 over 580 chunks ...
  speculative: {type: draft-mtp, n_max: 3}
  sampling:
    thinking: {temp: 1.0, top_p: 0.95, top_k: 20, min_p: 0.0,
               tuned: [instruct, chat, reason, code, tools], thinking: xhigh}
    instruct: {temp: 0.7, top_p: 0.8, top_k: 20, min_p: 0.0,
               tuned: [instruct, chat, code, tools], thinking: 'off'}
  modalities: {input: [text, image], output: [text]}
  ids: {aa: '', gbench: '', lmarena: '', swerebench: '', epoch: ''}
```

### sampling profiles and provenance

each profile pairs sampler parameters with the capabilities validated at those parameters. `registry/sampling.yaml` defines profile names, `tuned` capability tags, and valid thinking levels; each model sets its own values. where a profile departs from vendor recommendations, the vendor settings sit beside it as `upstream-<profile>`.

`scripts/resolve-samplers` derives each profile's `source:` by comparing shared fields against captured sources: `quant-card`, `vendor-card`, `sdcpp-recipe`, `generation-config`, or `tuned-here`. every `tuned-here` profile requires a `note:` explaining the override.

for image and video diffusion models, the `image` profile holds `stable-diffusion.cpp` flags (`steps`, `cfg_scale`, `guidance`, `flow_shift`, `sampling_method`, `scheduler`, `sigmas`) checked against captured `sd.cpp` server recipes.

### thinking controls and chat-template turns

`research/analyze-chat-templates` executes every captured Jinja chat template against probe inputs, and `scripts/resolve-turns` writes two derived blocks:

- **`thinking:`**: records `knob` (e.g. `reasoning_effort`, `thinking_effort`, or boolean `enable_thinking`), `kind: boolean` for switches, `gate:` when a template pairs a graded knob with a separate boolean off-switch, `accepts` for distinct validated levels, `aliases` for byte-identical spellings (e.g. `high: xhigh`), and `default` (rendered with the knob omitted).
- **`turns:`**: records how the served GGUF template handles `developer` messages (`own`, `as-system`, `dropped`, `rejected`), `leading_system_max`, `mid_system`, `mid_developer`, the probed `source` repo, and `upstream_differs` where the GGUF template differs from the base checkpoint's template.

### runtime support

runtime compatibility is derived from each engine's own tables where available:

- **`llama.cpp`**: `research/fetch-llama-support` reads `general.architecture` from GGUF headers and locates the introducing commit and `bNNNN` release tag in `llama.cpp` git history (`scripts/resolve-runtime`). it also fetches GitHub status and maintainer authorship for `ggml-org/llama.cpp/pull/*` links in `tracking:`. hand-written `fork`, `branch`, `patch`, `tracking`, and per-rung `runtime:` overrides are preserved across refreshes.
- **`unslothai/llama.cpp`**: `research/fetch-unsloth-support` tracks Unsloth's prebuilt base tag, supported architectures, and pinned PRs.
- **`crispasr`**: speech models set `crispasr.backend` for verified GGUF repos, validated against crispasr's `--list-backends-json` matrix and header dispatch table. diarization models use `kind: diarize` with `crispasr.diarize` (`embedder`, `segmentation`, or `end-to-end`).
- **`audio.cpp` and `gufo`**: derived automatically by `scripts/build-viewer` from `audio.cpp`'s `model_specs/*.json` (or explicit `audiocpp: <family>` for shared-repo families) and `gufo`'s model guides. `audio.cpp` packages are sized as `audio.cpp`-only rungs; non-speech audio families use `kind: sound`, `audio`, or `detect`.
- **`stable-diffusion.cpp`**: `research/fetch-sdcpp-support` evaluates `sd.cpp`'s tensor-name detector against captured GGUF tensor tables.
- **`vllm`**: offered for text models against the base Hugging Face repo.

### adapters (LoRAs)

LoRA and rank-1 abliteration entries set `base: {repo: <base>, relation: adapter}` and an `adapter:` block (`repo`, `file`, `scale`, and optional `built_on` when computed from a single quantized rung). adapters inherit their base model's `repos:` and ship in `docs/data.json` under `adapters[]` (not as separate dashboard rows). `aimbot generate` emits `--lora-scaled ${models_dir}/<repo>/<file>:<scale>`.

### modalities and validation

`models-validate` checks `modalities.input` against each model's `config.json` (plus `alias` disjointness, runtime blocks, sampling vocabularies, and cross-repo drafter specs).

## the web dashboard (`docs/`)

`docs/index.html` is a single-page dashboard loading `docs/data.json` and `docs/aimbot.wasm` (built by `make site` and served via GitHub Pages). every state change syncs as a diff to the URL hash (`#...`), including open model modals (`#model=<repo>&tab=operate`).

### modalities, filters, and presets

- **modality selector**: `language models` (default), `any to text`, `text to text`, `vision to text`, `audio to text`, `text to audio`, `text to image`, `text to video`, `text to embeddings`, `diarization`, `decisions`, and audio-pipeline kinds. the factor sidebar, presets, and composite score adapt automatically to the selected modality.
- **multi-select filters**: `engines`, `license` (all tiers enabled by default: `permissive`, `restricted`, `unknown` from `registry/licenses.yaml`), and `publishers`. when a table is empty, the page lists each active filter with its individual hidden-model count and one-click clear button.
- **per-row resets**: hardware, ranking, filter, and table rows each have their own reset control at the end of the row.
- **ranking presets**: `balanced` (default), `writing code`, `agentic and tool use`, `ml development and kernels`, `cybersecurity`, `research and knowledge work`, `chat and general assistant`, `factual and careful`, `science and math`, `long documents`, `third-party measurement only`, and `what people report`. dragging any factor slider switches to `custom ranking`.

### scoring, percentiles, and missing data

quality is a weighted mean of within-roster percentiles across third-party leaderboards (Artificial Analysis v5 and v4, Artificial Analysis Cyber/Speech/Image/Video/Decision, GBench + per-language breakdowns, LMArena, LiveBench v1/v2, Scale SEAL, SWE-rebench, Epoch, JevBench, Verdict, Open ASR, TTS Arena, Voice Arena, GenAI Showdown), community sentiment (per forum, log-damped mentions times smoothed approval), and self-reported card claims (at zero default weight).

- **retired board bridging**: `successors:` in `registry/dashboard.yaml` maps retired board versions (such as AA v4) onto their replacement scale (AA v5) using overlapping models, and fills unrun predecessor facets from the successor.
- **missing-evidence shrinkage**: uncovered weight shrinks halfway toward the roster median (50), preventing single-source models from jumping to the top. for missing coding facets, the prior averages 50 with the model's own mean across measured coding boards. models below 20% weight coverage show `-` for quality while reporting their exact share in `evidence`.
- **speech and media rules**: all speech boards filter to open-weights rows only (excluding hosted API SKUs). word error rates are stored inverted as accuracy (`100 - WER%`) so higher is always better. when a media board contains only one roster model, its percentile ranks against that board's open-weights cohort and is dimmed with a hover note.
- **provenance hovers**: every cell and cited figure in prose carries a hover panel naming the source, capture file, delisted date (if retired), or original forum quote.

### hardware fitting, KV cache, and offloading

pick a hardware preset (Strix Halo, Gorgon Halo, DGX Spark, Framework 13, Mac M4/M5/M3 Ultra, desktop 3090/4090/5090, RTX Pro 6000, Jetson Orin) or enter VRAM, reserve, system RAM, bandwidths, and FP16 TFLOPS directly.

- **KV cache**: computed from each model's `config.json` attention geometry: full-attention layers, sliding-window layers, linear-attention layers, and multi-head latent attention (`kv_lora_rank` / `qk_rope_head_dim`). `train ctx` and `ext ctx` (RoPE/YaRN) appear in separate columns.
- **fit modes and offloading**: `fits vram` (VRAM only), `fits vram+ram` (offload lookup tables, routed MoE experts, or diffusion encoders), `fits any ram` (spill dense layers to system RAM), and `all`. the `offload` multi-select toggles `lookup` (`--lazy-mode on`), `experts` (`--n-cpu-moe` / `--cpu-moe`), `experts-nvme` (`--load-mode mmap` LRU streaming), `layers` (`-ngl` / `--cpu-offload-gb`), and `components` (`--offload-to-cpu`), constrained by both model and runtime capabilities.
- **throughput estimates**: `perf` estimates effective tokens/sec over a standard interactive turn (4k prompt prefill + 512 decode tokens at 16k context), combining bandwidth-bound decode (`tg t/s`, including speculative drafting yield `1 + sum(0.55^k)` when a drafter is present) and compute-bound prefill (`pp t/s`).

### quantization retention and best-quant selection

when `quant adjusted` is enabled (default), ratio-scale benchmark facets scale by each rung's estimated quality retention (interval scales like Elo and sentiment are never scaled). retention resolves in four tiers:

1. **measured benchmark curves** (least-squares monotone fit per publisher repo).
2. **KLD-derived curves** (mapped from clean published KL-divergence sweeps).
3. **native lossless** (`100%` for native MXFP4/NVFP4 checkpoints whose tensors are >= 99.8% lossless types).
4. **same-architecture sibling donor** -> **size-dependent parametric curve** (`1 - (c / n_eff^alpha) * (b0 / b)^p`, with `n_eff = sqrt(active_b * total_b)` excluding lookup/PLE tables).

`best quant` (default) searches all listed repos and ranks fitting rungs across six signals:

1. **runtime compatibility tier**: mainline `llama.cpp` > merged or maintainer-authored upstream PR > active community upstream PR > prebuilt `unslothai/llama.cpp` fork > ad-hoc forks, patches, closed PRs, or fork-only quant types.
2. **quality retention (`kept`)**: grouped per `(runtime_tier, native_lossless, quant)` so incompatible builds never piggyback on a shared tag name.
3. **native lossless and compactness**: native lossless beats upcast rungs at equal retention; among lossless rungs, higher `kept` and then smaller `gib` wins.
4. **capability completeness**: native `/v1/systemone` readout on decision models, `mmproj` sidecars on multimodal models, and speculative drafting heads (`speculative != false`).
5. **publisher provenance**: official model vendor and `trusted_publishers` in `registry/dashboard.yaml` beat ad-hoc day-0 uploaders.
6. **registry order**: `repos:` order in `registry/models.yaml` breaks ties within the same tier.

`best perf` (`--best-perf`) picks each model's fastest fitting rung within the active bpw floor and cap. releasing both expands the table to one row per fitting rung.

### model modal and `operate` tab

clicking any row opens a six-tab modal (`overview`, `quality`, `community`, `vendor`, `quantization`, `operate`).

- **`quantization`**: lists every repo's ladder with nominal bpw, tensor-table `real_bpw`, GGML type mix, retention curve plot, and best-first sweep tables.
- **`operate`**: emits the exact runnable server command matching the table's fitted quant, context, and offload flags, with live offload toggles/counts, VRAM/RAM/NVMe placement readout, `match list` reset, and `pi` `models.json` snippets. models requiring an off-mainline `llama.cpp` PR, fork, or patch appear under `llama.cpp-fork` (visible when `llama.cpp-fork` or `runtime any` is active), show a `[pr#N]` / `[fork]` / `[patch]` / `[unsloth]` badge in the `quant` column, display a build-requirements banner in `operate`, and prepend `# requires ...` to the generated command. decision models display native (`/v1/systemone`), layout, or head (`--embeddings` + Verdict) instructions; chat models with `decides:` also offer a `decisions` chip.

## sweeps, `MODELS.md`, and testing

- **`make sweep`**: runs collect -> derive -> build -> check and prints the human punch list (`make sweep-report` prints it offline). see [CONTRIBUTING.md](CONTRIBUTING.md) and [research/README.md](research/README.md).
- **`make tables`**: boots the built dashboard via `research/dashboard-table` and renders `MODELS.md` from `research/models-md.json` and `research/usecase-assessed.json` so `MODELS.md` always matches the dashboard.
- **`make precommit`**: runs `make lint` (registry validation, deriver checks, build freshness, `cargo fmt --check`, `cargo clippy`) and all test suites in parallel (`tests/e2e`, `tests/collectors`, `cargo test`, `tests/generate`, `tests/validate`, `tests/cache`, `tests/clients`, and `tests/query` enforcing full Rust/JS parity).
