# requirements

non-negotiable product invariants. changes must not regress these without explicit owner approval.

## functional

- **facts vs policy separation**: shared model facts (sizes, tensor mixes, KV geometry, chat-template probes, runtime support, and benchmark captures) live in `registry/` and `research/data/`; host-specific serving policy stays in each host's `models.yaml`.
- **dashboard and CLI parity**: `crates/core` (compiled to `docs/aimbot.wasm` and `target/release/aimbot`) and `scripts/roster.js` must agree value-for-value on hardware fit, KV cache math, quantization retention, scoring, and filter accounting across the roster (`tests/query`).
- **honest quantization and fit selection**: best-quant selection searches all enabled repos and ranks fitting rungs by runtime compatibility tier, retention, lossless compactness, capability completeness, publisher provenance, and registry order. models below 20% benchmark weight coverage show `-` for quality, and `fits` filters exclude non-fitting rungs without letting filtered-out models re-rank visible percentiles.
- **runnable host generation**: `aimbot generate`, `validate`, `groups`, `requirements`, and `argv` emit runnable commands and neutral host manifests for configured engines (`llama.cpp`, `unslothai/llama.cpp`, `gufo`, `crispasr`, `audio.cpp`, `stable-diffusion.cpp`, `vllm`), fail explicitly when a required engine is not enabled, and support scaled LoRA adapters and hardware-aware speculative drafting.
- **safe cache, client, and data updates**: `aimbot prefetch`, `link`, `cleanup`, `clients`, and `data` narrow sidecar downloads to required files, avoid deleting active downloads or referenced shards, write client configs atomically, and verify `SHA256SUMS` plus schema compatibility before replacing cached `data.json` and `runtime.json`.
- **generated report parity**: `docs/models.md` is generated end to end from the built dashboard, `research/models-md.json`, and `research/usecase-assessed.json` so tables and prose stay synced with captures.
- **capture retention and prose provenance**: collectors never discard existing records on failed or empty fetches (preserving retired rows as `delisted`), and all curated prose surfaces remain tracked in `research/prose.json` with grounded figure citations.

## non-functional

- **standalone offline CLI**: the compiled `aimbot` binary embeds `docs/data.json`, `docs/runtime.json`, and example host configs so roster queries and host commands run without a git checkout, Python, or Node.
- **deterministic builds and toolchains**: compilers and runtimes are pinned in `mise.toml` and `uv.lock`; `make precommit` verifies registry validation, derivers, build freshness, Rust fmt/clippy, and all end-to-end test suites.
- **ASCII-only and public-safe**: tracked code, comments, docs, and CLI output use ASCII only and exclude personal names, local home paths, private LAN hostnames, RFC 1918 / Tailscale IPs, and secrets.

## non-goals

- deploying or orchestrating remote hosts (aimbot generates configs and manifests; host provisioning stays outside this repo).
- hosting or executing model inference directly.
- inventing undocumented runtime flags or unmeasured per-repo quantization retention curves.
