# research

committed benchmark captures, community corpora, GGUF probes, and analysis scripts behind [docs/models.md](../docs/models.md) and the dashboard.

captures are committed so numbers can be audited and rebuilt offline, and refreshes produce reviewable diffs.

## data files

| file | source |
|---|---|
| `data/artificial-analysis.json` | Artificial Analysis text leaderboards (v5 live, v4 frozen, cyber) |
| `data/artificial-analysis-speech.json` | Artificial Analysis STT (batch, streaming) and TTS arenas |
| `data/artificial-analysis-image.json` | Artificial Analysis text-to-image arena |
| `data/artificial-analysis-video.json` | Artificial Analysis text-to-video arena |
| `data/artificial-analysis-decision.json` | Artificial Analysis decision index v2 and six sub-evals |
| `data/gbench.json` | Gert Labs GBENCH v1 rankings (frozen), per-mode scores, and 11-language breakdown |
| `data/gbench2.json` | Gert Labs GBENCH 2.0 rankings (coding, electrical engineering, chemistry, and 11 languages) |
| `data/gbench-compare-observed.json` | observed GBENCH compare-view numbers (see `_provenance`) |
| `data/lmarena.json` | LMArena boards (text, image, video, webdev, agent) with vote counts |
| `data/livebench.json` | LiveBench v1 pinned cutoff (23 tasks across 7 categories) |
| `data/livebench2.json` | LiveBench v2 suite |
| `data/seal.json` | Scale SEAL leaderboards (SWE Atlas, SWE-bench Pro v2, MultiChallenge, MCP Atlas) |
| `data/openevals.json` | OpenEvals Local LLM Leaderboard (DeepSWE-113, TB 2.1, TB 4.1, PLE, Pi-harness quant sweeps) |
| `data/surge.json` | Surge AI Tuesday@Work Index and 16 specialist leaderboards (SUDO L7, CoreCraft, Riemann, DayJob, writing Elo) |
| `data/swe-rebench.json` | SWE-rebench resolved rates per task-date window (zero-sample windows dropped) |
| `data/tbench.json` | Terminal-Bench 2.0 per-task pass/fail results from Hugging Face dataset |
| `data/epoch.json` | Epoch AI Capabilities Index (ECI) and ~75 per-benchmark CSVs |
| `data/jevbench.json` | JevBench frozen System One revision (intelligence, calibration, sealed tier) |
| `data/verdict.json` | Verdict quantized GGUF runs of JevBench public items |
| `data/open-asr.json` | Open ASR leaderboard accuracy |
| `data/tts-arena.json` | TTS Arena v2 blind A/B Elo ratings with vote counts and uncertainty |
| `data/voicearena.json` | Voice Arena WER sliced by language and acoustic conditions (`All` aggregates) |
| `data/genai-showdown.json` | GenAI Showdown pass/fail image generation and editing evaluations |
| `data/gguf-sizes.json` | summed GGUF byte totals per repo and quant tag (sharded files aggregated, `mmproj:` kept separate) |
| `data/gguf-tensors.json` | GGML tensor type mix, `real_bpw`, `core_bpw`, and lookup-table shares from GGUF headers |
| `data/gguf-voices.json` | built-in TTS speaker names (`qwen3tts.spk_names`, `kokoro.voices`) read from GGUF headers |
| `data/llama-support.json` | `llama.cpp` arch introduction commits/tags, known quant types, and upstream tracking PR metadata |
| `data/unsloth-support.json` | Unsloth prebuilt `llama.cpp` base tags, supported arches, and pinned PRs |
| `data/crispasr.json` | crispasr backend catalog, repo mappings, and `--list-backends-json` matrix |
| `data/audiocpp.json` | `audio.cpp` `model_specs/*.json` family and package specs |
| `data/gufo-support.json` | `gufo` per-model guides, pinned revisions, and speculative modes |
| `data/sdcpp-support.json` | `stable-diffusion.cpp` tensor-name detector matches |
| `data/sdcpp-recipes.json` | `stable-diffusion.cpp` server recipe defaults (sampler, cfg, steps, sigmas) |
| `data/model-facts.json` | derived config facts: arch, params, native quant (`mxfp4`/`nvfp4`/`fp8`), attention/KV geometry, context |
| `data/chat-templates/` | verbatim `.jinja` chat templates (base repo and GGUF header) |
| `data/chat-templates.json` | template index (source, size, hash, base/GGUF pairing) |
| `data/template-probes.json` | derived role and thinking probe results from `analyze-chat-templates` |
| `data/model-cards.json` | Hugging Face model card summaries, sampler recommendations, self-reported claims, and hub metadata |
| `data/reddit-localllama.json` | r/LocalLLaMA search and listing threads |
| `data/hackernews.json` | Hacker News Algolia stories per model and theme |
| `data/level1techs.json` | Level1Techs Discourse topics and posts |
| `data/hf-discussions.json` | Hugging Face discussion tabs per tracked repo (quant-level bug reports) |
| `data/github-issues.json` | `ggml-org/llama.cpp` issue search results |
| `data/hf-catalog.json` / `-new.json` | trending and newest Hugging Face GGUF listings for model discovery |
| `data/sentiment.json` | derived per-forum mention counts, approval, and prose quotes |
| `data/usecase.json` | derived per-model facet rollup with percentiles and provenance refs |
| `usecase-assessed.json` | hand-written per-model judgements (source) |
| `data/proposals.json` / `sentiment-llm.json` | optional `make llm` outputs (never read downstream) |

### source notes

- **open-weights filtering**: speech, image, video, and LiveBench key spaces filter out closed hosted API SKUs using each board's open-weights flag (or license allowlist on LMArena) so hosted variants never attach to local checkpoints.
- **error-rate inversion**: all dashboard facets are higher-is-better. WER metrics (`aaWerIndex`, `corpusErrorPct`) are stored as accuracy (`(1 - wer) * 100` or `100 - pct`).
- **image arenas**: `fetch-artificial-analysis --board image` deduplicates each model's overall + 19 category rows by keeping the row with the highest `appearances`. `fetch-genai-showdown` reads the site's static JSON files via `generatorsPath`, computes pass rates over the prompts each model actually ran, and uses exact matching so multi-size families (e.g. FLUX.2 Klein 4B/9B) do not collide.
- **decision boards**: JevBench scores Intelligence and Calibration (excluding pod-specific Speed/Cost) and carries a frozen sealed tier as a contamination check in `ref.note`. Artificial Analysis Decision Index v2 folds Brier calibration directly into each eval score and joins by exact model name.
- **GGUF header probes**: `fetch-gguf-voices` and `fetch-gguf-tensors` use ranged HTTP GETs (`--immutable`) to read KV metadata and tensor tables directly from GGUF headers (skipping non-GGUF `.bin` files like whisper.cpp). `core_bpw` excludes lookup/PLE/engram tables so fitted retention curves score only multiplied transformer weights.
- **chat template probing**: `analyze-chat-templates` renders every base and GGUF Jinja template against 18 fixed role-ordering conversations and candidate thinking values. this detects silently dropped developer/system messages, distinguishes enforced vs ignored thinking values, collapses byte-identical aliases, and identifies defaults and boolean `enable_thinking` gates.
- **community sentiment**: `sentiment.json` keeps Reddit, Hacker News, Level1Techs, and Hugging Face Discussions separate under `by_source` (preserving Reddit-only top-level aggregates). comments are ranked by percentile within `(thread, depth)`, and quotes must read as prose (at least five words, excluding file paths and shell flags).

## analysis commands

```
./build-tables                                       # docs/models.md size tables
./build-tables --table speed                         # bandwidth-based decode estimates
./build-tables --budget 96                           # tables at a custom memory budget
./build-tables --table unscored                      # models with no benchmark scores
./dashboard-table --table ranking                    # main ranking by booting docs/index.html
./dashboard-table --table weights                    # ranking sensitivity across presets
./dashboard-table --table modalities                 # non-text modality rankings
./analyze-task-mentions                              # model/task sentence co-occurrence
./analyze-task-mentions --sentiment                  # thread-and-depth reception percentiles
./analyze-task-mentions --json data/sentiment.json   # build sentiment.json
./analyze-contamination --lang rust --markdown       # pre- vs post-release SWE-rebench check
./analyze-operational --strix --open --min-engagement 2
./analyze-catalog --candidates                       # trending untracked GGUF repos
./analyze-catalog --coverage                         # publisher coverage matrix
./analyze-self-report                                # card claims vs third-party boards
./analyze-correlations --redundancy                  # new information per source over AA
./analyze-tbench --stability                         # per-task Terminal-Bench correlation
./analyze-chat-templates --thinking                  # probed thinking vocabularies
./analyze-chat-templates --diverged                  # GGUF vs base template diffs
./refresh-tables                                     # regenerate all blocks in docs/models.md
./refresh-tables --check                             # fail if docs/models.md is stale
../scripts/resolve-ids --write                       # match models to leaderboard IDs
```

key analytical choices:

- **canonical ranking**: the composite score lives in `crates/core` and `scripts/roster.js`, surfaced in `docs/models.md` via `./dashboard-table`.
- **redundancy control**: AA's composite `intelligenceIndex` correlates at R^2 = 0.9845 with its coding and agentic components, so default weights use individual evals instead of double-counting the composite. GBENCH entries under 1,000 matches are treated as missing.
- **sentence-level co-occurrence**: `analyze-task-mentions` pairs models and tasks within the same sentence to avoid false pairings in multi-model comments.

## refreshing captures

```
cd research
./fetch-artificial-analysis
./fetch-gguf-sizes
./fetch-gguf-tensors
./fetch-llama-support
./fetch-unsloth-support
./fetch-gbench
./fetch-gbench --v2
./fetch-lmarena
./fetch-livebench
./fetch-seal
./fetch-openevals
./fetch-surge
./fetch-swerebench
./fetch-tbench
./fetch-epoch
./fetch-model-facts
./fetch-chat-templates
./fetch-model-cards
./fetch-hf-discussions
./fetch-github-issues
./fetch-level1techs
./fetch-hackernews
./fetch-hf-catalog
./fetch-hf-catalog --sort createdAt --out data/hf-catalog-new.json
./fetch-reddit --harvest 10 --comments 120 --front 14
```

all collectors use `curl` and Python 3 (plus `jinja2` for `analyze-chat-templates` and `pyyaml` for registry parsing). `fetch-reddit` uses the official OAuth `client_credentials` API when `AIMBOT_REDDIT_CLIENT_ID` and `AIMBOT_REDDIT_SECRET` are set, falling back to HTML scraping otherwise. forum search queries derive automatically from `registry/models.yaml` via `roster.model_queries` plus topical `QUERIES`. Next.js boards without public APIs (Artificial Analysis, LMArena, SWE-rebench) share `rsc-extract` to parse inline RSC flight payloads.

## caching

every collector routes HTTP requests through `research/httpcache` (stored in gitignored `research/.cache`), logging cache status (`304 not modified`, `cache fresh`, or download size) to stderr. failed fetches fall back to stale cached bodies when present. pass `--refresh` to bypass caches.

| collector | cache window | reason |
|---|---|---|
| `fetch-model-facts`, `fetch-chat-templates` | 48h | config and template files (shared cache keys) |
| `fetch-model-cards`, `fetch-quant-sweeps` | 48h | model cards (shared cache keys) |
| `fetch-gguf-sizes` | 48h | quant ladders stabilize shortly after release |
| `fetch-gguf-tensors` | 48h listings, immutable files | file bytes at a revision never change |
| `fetch-llama-support` | 48h | shares GGUF header cache keys with `fetch-chat-templates`; local git lookup |
| `fetch-tbench` | 6h listings, 30d files | new submissions arrive daily; completed job files are static |
| `fetch-tts-arena`, `fetch-voicearena` | 24h | arena ratings shift slowly |
| `fetch-genai-showdown` | 24h | static JSON updated occasionally |
| `fetch-jevbench` | immutable | pinned revision URL |
| `fetch-audiocpp`, `fetch-gufo-support` | 24h | repo source files updated on releases |
| `fetch-openevals` | 24h | static Space JSON feeds updated as new runs finish |
| `fetch-surge` | 24h | static leaderboard HTML updated as new model runs publish |

`fetch-reddit` also caches captured searches and threads in its output JSON for 7 days (always refetching `--front` listings) and uses exponential backoff plus `--delay` to avoid HTTP 429s.

## caveats

- **Artificial Analysis scaling and v4/v5 split**: fractional evals (`0-1`) are scaled to percentages in `docs/models.md`. AA v4 (`aa4.*`) is frozen at v4.3; AA v5 (`aa5.*`) carries newer evals and higher default weight. `deprecated: true` means AA superseded the entry with a newer release, not that the model is unusable.
- **Terminal-Bench metadata**: trial counts vary per submission (`tbench.json` keeps trial counts beside pass rates), and mislabelled upstream submission metadata pools under the declared model name.
- **developer role in `llama-server`**: `llama.cpp` maps `developer` to `system` before rendering unless the template uses `<|channel|>` (gpt-oss), so GGUF-patched `developer` branches are only reached when a server passes `developer` directly.
- **Jinja2 vs `llama.cpp` Jinja**: probes run in Python's `jinja2` (matching `transformers`), which can differ on edge cases from `llama.cpp`'s built-in renderer. `leading_system_max: unlimited` means four consecutive leading system messages survived.
