# <img src="docs/media/icon.svg" alt="" width="40"> aimbot

a single-source model registry, interactive dashboard, and Rust CLI for choosing and serving local open-weights models.

![aimbot dark OLED model comparison dashboard](docs/media/hero.webp)

status: active | tags: ai, cli, web

picking a local model means cross-referencing scattered benchmark tables, GGUF tensor mixes, KV cache geometry, chat-template quirks, and `llama.cpp` build requirements. aimbot captures those facts once in a verified registry and runs the same Rust fit, retention, and command-generation engine in the browser dashboard and standalone CLI.

## features

- **hardware-aware GGUF fitting**: computes real memory budgets from `config.json` attention geometry, GGUF tensor tables, parallel slots, speculative drafters, and model/runtime offload capabilities (`lookup`, `experts`, `experts-nvme`, `layers`, `components`).
- **quant-adjusted multi-board ranking**: blends third-party leaderboards, community sentiment, and 4-tier quantization retention curves (measured sweeps, KLD curves, native lossless, parametric fallback) across text, vision, speech, image, video, and decision modalities.
- **runnable server commands and host configs**: generates `llama-swap.yaml`, neutral host manifests, build/PR requirement reports, and exact `llama-server`, `crispasr`, `stable-diffusion.cpp`, `audio.cpp`, `gufo`, or `vllm` invocations.
- **cache, client, and data management**: locates, prefetches, symlinks, and prunes Hugging Face cache snapshots, syncs `pi` / `opencode` / `goose` / `qwen` / `llm` client configs, and refreshes `data.json` + `runtime.json` from releases without rebuilding the binary.

## quick start

browse the live dashboard at [khimaros.github.io/aimbot](https://khimaros.github.io/aimbot/), or install the standalone CLI with [reap](https://github.com/khimaros/reap):

```sh
reap install github.com/khimaros/aimbot
aimbot --version
aimbot --limit 10
aimbot --ram 24 --reserve 2 --ctx 32768
```

manual tarballs (`aimbot-vX.Y.Z-<target>.tar.gz`) and `SHA256SUMS` are published on [GitHub Releases](https://github.com/khimaros/aimbot/releases).

## usage

query the embedded roster with the same filters and presets as the dashboard:

```sh
aimbot --list                                                     # available columns, filters, presets
aimbot --hardware desktop-4090-64 --ctx 32768 --fit hybrid --best-perf --sort perf
aimbot --grep qwen --columns short,quant,size,perf,score --json
aimbot --modality a2t --columns short,kind,langs
aimbot --weights coding --slots 4 --limit 10
```

manage a host's serving config, local Hugging Face cache, client configs, and cached registry data:

```sh
aimbot generate --config host.yaml --out llama-swap.yaml --manifest host-manifest.json
aimbot validate --config host.yaml
aimbot requirements --config host.yaml --json
aimbot argv Qwen/Qwen3.8-Flash-Next --quant UD-IQ4_XS --profile tool-use
aimbot prefetch --config host.yaml --yes
aimbot link --config host.yaml --prune
aimbot cleanup --config host.yaml --dry-run
aimbot clients                                                    # reads ~/.config/aimbot/clients.yaml
aimbot data update                                                # refresh data.json + runtime.json
aimbot data status
```

## architecture

```text
registry/*.yaml + research/data/*
  -> scripts/build-viewer + crates/wasm (aimbot-core)
  -> docs/{index.html,data.json,runtime.json,aimbot.wasm}
  -> GitHub Pages WebUI  +  standalone `aimbot` Rust CLI
  -> llama-swap.yaml, host manifests, client configs, HF cache links
```

`aimbot` separates shared **facts** (in `registry/` and `research/data/`) from host-specific **policy** (in each machine's `models.yaml`). `crates/core` implements fit, KV cache, retention, scoring, and argv derivation once, compiling to `docs/aimbot.wasm` for the dashboard and embedding into the native `aimbot` binary (parity-tested against `scripts/roster.js`).

caveats: benchmark coverage varies by modality (models under 20% weight coverage show `-` for quality), throughput numbers are roofline estimates over a standard interactive turn rather than live host benchmarks, and generated server commands assume the selected runtime (`llama.cpp`, `crispasr`, `stable-diffusion.cpp`, etc.) is installed locally.

## development

toolchains are pinned in [mise.toml](mise.toml):

```sh
mise install
make                      # build target/release/aimbot and aimbot-wasm
make lint                 # registry checks, deriver checks, cargo fmt + clippy
make test                 # unit, e2e, collector, query, data, media, workflow suites
make test-e2e             # rebuild docs/ and run all test suites
make precommit            # full pre-commit gate
make media                # regenerate docs/media/hero.webp
make bump                 # file-only version bump (LEVEL=minor|patch|major)
make release              # local dist/ tarball + data payloads + SHA256SUMS
make clean-intermediates  # drop heavy build intermediates, keep release binaries
```

see [REQUIREMENTS.md](REQUIREMENTS.md), [DESIGN.md](DESIGN.md), [CONTRIBUTING.md](CONTRIBUTING.md), [ROADMAP.md](ROADMAP.md), [docs/models.md](docs/models.md), and [research/README.md](research/README.md).
