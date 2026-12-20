---
license: other
license_name: netease-youdao-model-use-license-agreement
license_link: LICENSE
base_model:
- netease-youdao/Confucius4-R2T2
language:
- multilingual
- en
- zh
- de
- fr
- es
- it
- ru
- ja
- ko
pipeline_tag: automatic-speech-recognition
tags:
- asr
- speech-recognition
- streaming
- real-time
- gguf
- ggml
- imatrix
- quantized
- confucius4
- r2t2
- qwen3-asr
- audio.cpp
- transcribe.cpp
- llama.cpp
---

# Confucius4-R2T2-1.7B — Speech-Imatrix Quantized GGUF

Quantized **GGUF** releases of [**netease-youdao/Confucius4-R2T2**](https://huggingface.co/netease-youdao/Confucius4-R2T2) (**1.7B**, commit `185ce639`), calibrated with a **93-clip leak-free multilingual speech importance matrix** across 10+ languages.

Every quantization tier is provided in **two lossless-equivalent formats** (identical quantized weight blocks):
1. **Single-file streaming GGUF (top level)** — `audiocpp` format with all 10 tokenizer/config sidecars embedded, ready for **native real-time streaming (80–2,000 ms chunks)** in **`transcribe.cpp`** and **[`audio.cpp`](https://github.com/0xShug0/audio.cpp)**.
2. **Split `llama.cpp` pair (`llama.cpp/` subfolder)** — standard `qwen3vl` LM + `clip` `mmproj` files with the exact same speech-imatrix quantized blocks, ready for **offline transcription** in stock **`llama-mtmd-cli`** and **`llama-server`** (`--jinja`).

> **Repository Renamed & Upgraded (December 2026):**
> This repository was previously published as **`Nairod785/Confucius4-R2T2-Q4_K_M-GGUF`** (~39,000 downloads; Hugging Face automatically redirects the old URL here).
> - **What changed on `main`:** Replaced the static September 2026 `r2t2-q4_k_m.gguf` (`1,186.9 MB`, `5.24%` 6-lang WER) with our December 2026 **speech-imatrix `r2t2-1.7b-q4_k_m.gguf`** (`1,318.2 MB`, **`4.37%`** 6-lang WER: **−0.87 pp overall and −2.31 pp on Russian**, within `+0.13 pp` of F16) plus a compact **`r2t2-1.7b-q3_k_m.gguf`** (`1,194.4 MB`, **`4.52%`**: **−0.72 pp** better than the September file at about the same size), matching `llama.cpp/` split pairs, the precomputed `.timx` importance matrix, recipes, scripts, and complete benchmark logs.
> - **CUDA fix (December 16, 2026):** both files now store the tied token embedding as **`Q5_1`**. The first December upload used K-quant embeddings, which abort `audio.cpp` on CUDA (its ggml `GET_ROWS` kernel has no K-quant path). The `Q5_1` versions fix that and are equal or slightly better in accuracy. If you downloaded on December 15–16 before this revision, please re-download.
> - **Zero-breakage compatibility for pinned installs:** Tools that pinned the September commit (`b1ea19256fb77a8d8ab7b091dc75378e15952605`, file `r2t2-q4_k_m.gguf`) continue working via git history and the automatic HF redirect.
> - **Looking for the smaller 0.6B model (`561–681 MB`)?** See our companion repository: [**`Nairod785/Confucius4-R2T2-0.6B-GGUF`**](https://huggingface.co/Nairod785/Confucius4-R2T2-0.6B-GGUF).

> **Derivative Work Disclaimer (NetEase Youdao Model Use License Agreement §4.1(a)):**
> Any modifications made to the original model in this Derivative Work are not endorsed, warranted, or guaranteed by the original right-holder of the original model, and the original right-holder disclaims all liability related to this Derivative Work.

---

## Uploaded Files & Choosing a Quant

### 1. Single-File Streaming GGUFs (`transcribe.cpp` / `audio.cpp`)

| File | Size | vs F16 (4.09 GB) | Full 6-Lang FLEURS (N=4,733) | `eval600` (N=600) | Engine Support | Recommendation |
|---|---:|---:|---:|---:|---|---|
| **`r2t2-1.7b-q4_k_m.gguf`** | **1,318.2 MB** | **−67.8%** (−46.8% vs Q8_0) | **4.37%** (+0.13 pp vs F16) | **4.06%** (−0.18 pp vs F16) | `transcribe.cpp` + `audio.cpp` (CPU & CUDA) | **Recommended Flagship**: near-lossless F16/Q8_0 accuracy at about half the size of Q8_0 |
| **`r2t2-1.7b-q3_k_m.gguf`** | **1,194.4 MB** | **−70.8%** (−51.8% vs Q8_0) | **4.52%** (+0.28 pp vs F16) | **4.41%** (+0.17 pp vs F16) | `transcribe.cpp` + `audio.cpp` (CPU & CUDA)¹ | **Compact Tier (−124 MB)**: `Q3_K` gate/up, protected `L2`/`L24–27` outliers, `v_proj=Q6_K`, `F16` audio bridge |

¹ `audio.cpp` accepts the `Q3_K`/`Q5_1`/`IQ4_XS` weight types once [audio.cpp PR #1727](https://github.com/0xShug0/audio.cpp/pull/1727) is merged. Both files keep the token embedding in `Q5_1`, which the CUDA `GET_ROWS` kernel supports.

### 2. `llama.cpp` Split Pairs (Offline Mode, `llama.cpp/` Subfolder)

Exact lossless raw-block splits of the two models above — identical quantized tensors, verified on both CPU (`-ngl 0`) and CUDA (`-ngl 99`) with stock `llama-mtmd-cli`:

| Tier | LM File | Audio Projector (`--mmproj`) | Combined Size |
|---|---|---|---:|
| **Flagship `Q4_K_M`** | `llama.cpp/Confucius4-R2T2-1.7B-Q4_K_M.gguf` (1,123.4 MB) | `llama.cpp/mmproj-Confucius4-R2T2-1.7B-Q4_K_M.gguf` (191.8 MB) | **1,315.2 MB** |
| **Compact `Q3_K_M`** | `llama.cpp/Confucius4-R2T2-1.7B-Q3_K_M.gguf` (983.7 MB) | `llama.cpp/mmproj-Confucius4-R2T2-1.7B-Q3_K_M.gguf` (207.7 MB) | **1,191.4 MB** |

> **1.7B vs 0.6B Sizing Guide:**
> If you have **≥ 1.2 GB** available, **prefer `1.7B Q3_K_M` (`1,194.4 MB`, `4.52%` full FLEURS) or `1.7B Q4_K_M` (`1,318.2 MB`, `4.37%`) over `0.6B F16` (`1,580.9 MB`, `7.02%`) or `0.6B Q8_0` (`997.4 MB`, `7.01%`)**: quantized 1.7B cuts WER by **> 2.4 pp** (~35% fewer errors). Choose [**`Confucius4-R2T2-0.6B-GGUF`**](https://huggingface.co/Nairod785/Confucius4-R2T2-0.6B-GGUF) when you need a **561–681 MB** footprint.

---

## Measured Accuracy (Auto-Detect Mode, Zero Language Hints, Greedy)

### 1. Full 6-Language FLEURS (4,733 Utterances)

Evaluated across every utterance of FLEURS `en` (647), `de` (862), `fr` (676), `es` (908), `it` (865), and `ru` (775) — see [`BENCHMARKS.md`](BENCHMARKS.md) for 95% bootstrap confidence intervals and raw JSON logs:

| Model | Size (MB) | EN (647) | DE (862) | FR (676) | ES (908) | IT (865) | RU (775) | **6-Lang Macro** | **Δ vs F16** | Empty / Loop |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| BF16/F16 Reference | 4,092.1 | 3.35% | 4.30% | 4.83% | 3.43% | 2.77% | 6.78% | **4.24%** | 0.00 pp | 0 / 0 |
| Q8_0 Reference | 2,477.5 | 3.29% | 4.21% | 4.80% | 3.43% | 2.84% | 7.03% | **4.27%** | +0.03 pp | 0 / 0 |
| **`r2t2-1.7b-q4_k_m.gguf` (Uploaded Flagship)** | **1,318.2** | **3.40%** | **4.54%** | **4.98%** | **3.47%** | **3.03%** | **6.79%** | **4.37%** | **+0.13 pp** | **0 / 0** |
| **`r2t2-1.7b-q3_k_m.gguf` (Uploaded Compact)** | **1,194.4** | **3.54%** | **4.62%** | **5.20%** | **3.51%** | **3.27%** | **6.99%** | **4.52%** | **+0.28 pp** | **0 / 0** |
| *Previous Sept 2026 `r2t2-q4_k_m.gguf` (no imatrix)* | *1,186.9* | *3.50%* | *5.57%* | *5.85%* | *3.80%* | *3.62%* | *9.10%* | *5.24%* | *+1.00 pp* | *0 / 0* |

### 2. Controlled Head-to-Head Comparison vs Community GGUFs (`eval600`: 100 × 6 Languages)

Every community repo's exact tensor-by-tensor dtype recipe (decoded directly from their Hugging Face GGUF headers) was replicated onto the same lossless BF16 source and scored on the same 600-utterance 6-language FLEURS set to eliminate engine/prompt confounders:

| Quantization Recipe / Source | Size (MB) | `eval600` Macro | EN | DE | FR | ES | IT | RU | Empty / Loop | Notes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| **Ours: `r2t2-1.7b-q4_k_m.gguf` (speech imatrix)** | **1,318.2** | **4.06%** | 2.47% | 4.97% | 5.03% | 3.08% | 2.62% | 6.21% | 0 / 0 | **Most accurate, smaller than every community 4-bit build** |
| Q8_0 Reference | 2,477.5 | 4.11% | 2.66% | 4.04% | 5.43% | 3.24% | 2.81% | 6.47% | 0 / 0 | 1.9× larger |
| F16 Reference | 4,092.1 | 4.24% | 2.75% | 4.00% | 5.54% | 3.52% | 2.93% | 6.68% | 0 / 0 | 3.1× larger |
| `cstr` (CrispASR 2026-12-08, static) | 1,441.8 *(1,607 HF)* | 4.27% | 3.03% | 4.47% | 5.29% | 2.97% | 2.93% | 6.94% | 0 / 0 | +124–289 MB larger & +0.21 pp worse |
| `mradermacher` (`Q4_K_M` + `mmproj-Q8_0`, static) | 1,466.1 | 4.42% | 3.03% | 4.38% | 5.65% | 3.28% | 2.85% | 7.30% | 0 / 0 | +148 MB larger & +0.36 pp worse |
| **Ours: `r2t2-1.7b-q3_k_m.gguf` (speech imatrix)** | **1,194.4** | **4.41%** | 3.08% | 5.31% | 5.65% | 3.52% | 2.85% | 6.06% | 0 / 0 | **Beats `FIT17` (−0.35 pp) at −137 MB smaller** |
| `FIT17` (`Q4_K_M` + `mmproj-Q4_K_M`, static) | 1,331.4 | 4.76% | 3.22% | 4.55% | 5.76% | 3.24% | 3.35% | 8.44% | **0 / 1** | 14/28 `down_proj` misses key RU layers |
| Legacy Sept `r2t2-q4_k_m.gguf` (no imatrix) | 1,186.9 | 5.41% | 3.03% | 5.81% | 7.04% | 3.24% | 4.01% | 9.32% | 0 / 0 | Superseded |

### 3. Engine Compatibility & Throughput

Verified on December 16, 2026 with the exact uploaded files: **`transcribe.cpp`** on CUDA (offline + native 320 ms streaming, EN/DE/ZH/FR, 16/16), **`audio.cpp`** on CUDA (offline + streaming, 16/16) and CPU, and **`llama.cpp`** `llama-mtmd-cli` with the `llama.cpp/` pairs on CUDA and CPU (EN/DE/FR/ZH, 8/8 per backend).

> **Hardware Disclaimer:** The speed and real-time multiplier (**RTFx**) figures below were measured on our local test machine (**NVIDIA GeForce RTX 4070 Laptop GPU 8 GiB VRAM** and **Intel Core i9-13900H CPU**, Windows 11; interleaved 4 reps dropping the first, CUDA on 64.07 s of multilingual audio, CPU on 45.95 s). **Real-time multipliers depend directly on your own GPU/CPU hardware, memory bandwidth, and backend**: expect higher numbers on desktop GPUs and lower ones on older or low-power CPUs. The **relative speedup vs F16** is the most portable indicator across machines.

| Model | Size (MB) | CUDA RTFx *(RTX 4070, vs F16)* | CPU RTFx *(i9-13900H, vs F16)* |
|---|---:|---:|---:|
| F16 Reference | 4,092.1 | 19.4× (+0%) | 0.3× (+0%) |
| **`r2t2-1.7b-q4_k_m.gguf`** | 1,318.2 | 42.3× (+117%) | 0.4× (+32%) |
| **`r2t2-1.7b-q3_k_m.gguf`** | 1,194.3 | 47.0× (+141%) | 0.7× (+100%) |

---

## Quick Start

### Option A: `transcribe.cpp` / `audio.cpp` (Single File, Native Real-Time Streaming)

```bash
# Verify file integrity
sha256sum -c SHA256SUMS.txt

# Offline transcription (transcribe.cpp)
transcribe-cli -m r2t2-1.7b-q4_k_m.gguf audio.wav

# Native real-time streaming (320 ms chunks; supports 80–2000 ms)
transcribe-cli -m r2t2-1.7b-q4_k_m.gguf --stream-chunk-ms 320 audio.wav
```

Both files also run in **`audio.cpp`** on CPU and CUDA once [PR #1727](https://github.com/0xShug0/audio.cpp/pull/1727) (which allows `q3_k`/`q5_1`/`iq4_xs` weights) is merged:

```bash
audiocpp_cli --task asr --family confucius4_r2t2 --model r2t2-1.7b-q4_k_m.gguf --backend cuda --audio audio.wav
# or install the pinned package: python3 tools/model_manager_v2.py install confucius4_r2t2_q4_k_m
```

### Option B: `llama.cpp` (`llama-mtmd-cli` / `llama-server`, Offline Mode)

Download the matching pair from `llama.cpp/` (e.g. `Confucius4-R2T2-1.7B-Q4_K_M.gguf` + `mmproj-Confucius4-R2T2-1.7B-Q4_K_M.gguf`):

```bash
# 1. Recommended: append 0.5 s of trailing silence so clips ending mid-sentence
#    flush cleanly instead of stopping on R2T2's tentative '|' boundary token
ffmpeg -y -i audio.wav -af apad=pad_dur=0.5 -ar 16000 -ac 1 audio_padded.wav

# 2. GPU transcription with llama-mtmd-cli (--jinja is REQUIRED!)
llama-mtmd-cli \
  -m llama.cpp/Confucius4-R2T2-1.7B-Q4_K_M.gguf \
  --mmproj llama.cpp/mmproj-Confucius4-R2T2-1.7B-Q4_K_M.gguf \
  --audio audio_padded.wav \
  -p " " --jinja --temp 0 -c 4096 -n 512 -ngl 99

# 3. CPU-only transcription (add --no-mmproj-offload with -ngl 0)
llama-mtmd-cli \
  -m llama.cpp/Confucius4-R2T2-1.7B-Q4_K_M.gguf \
  --mmproj llama.cpp/mmproj-Confucius4-R2T2-1.7B-Q4_K_M.gguf \
  --audio audio_padded.wav \
  -p " " --jinja --temp 0 -c 4096 -n 512 -ngl 0 --no-mmproj-offload

# 4. OpenAI-compatible multimodal server (llama-server)
llama-server \
  -m llama.cpp/Confucius4-R2T2-1.7B-Q4_K_M.gguf \
  --mmproj llama.cpp/mmproj-Confucius4-R2T2-1.7B-Q4_K_M.gguf \
  --jinja -c 4096 -ngl 99 --port 8080
```

> **Important `llama.cpp` notes:**
> - Always pass **`--jinja`** and **`-p " "`** (an empty/space user prompt): the embedded chat template emits Confucius4-R2T2's required empty `<|im_start|>system\n<|im_end|>` header automatically.
> - Output has the format `language English<asr_text>Your transcript here.` (strip the `<asr_text>` prefix for plain text).
> - `llama.cpp` runs **offline transcription only**; for **native 80–2,000 ms real-time streaming** without tail-silence padding, use the top-level single-file GGUFs in `transcribe.cpp` or `audio.cpp`.

---

## Repository Contents & Full Documentation

| Path | Description |
|---|---|
| `r2t2-1.7b-q4_k_m.gguf`, `r2t2-1.7b-q3_k_m.gguf` | Single-file streaming GGUFs for `transcribe.cpp` / `audio.cpp` |
| [`llama.cpp/`](llama.cpp/) | Lossless raw-block `LM + mmproj` split pairs for stock `llama.cpp` |
| [`QUANTIZATION.md`](QUANTIZATION.md) | Complete technical study: Sept 2026 audit, `L2.mlp.down_proj` super-outlier discovery (`peak_abs=14,976`), 93-clip speech imatrix impact, competitor analysis, and "What Worked & What Failed" |
| [`BENCHMARKS.md`](BENCHMARKS.md) | Machine-generated benchmark compendium: full 4,733-clip FLEURS with 95% CIs, competitor `eval600` showdown, top activation outliers, streaming/CPU-CUDA parity, speed tables, and the full Wave 1–3 ablation archive |
| [`REPRODUCTION.md`](REPRODUCTION.md) | Step-by-step recipe guide to remake every uploaded quant + `llama.cpp` split (Fast CPU Path & Full From-Scratch Path) |
| [`QUANTIZATION_ARMS.md`](QUANTIZATION_ARMS.md) | General methodology for per-tensor recipes, speech imatrix calibration, and tiered evaluation |
| [`FAMILY_NOTES.md`](FAMILY_NOTES.md) | Confucius4-R2T2 1.7B & 0.6B architecture census, BF16 PyTorch vs C++ parity, and streaming vs offline `llama.cpp` notes |
| [`imatrix/`](imatrix/) | Precomputed `r2t2-1.7b.timx` (`2.9 MB`) + per-tensor activation statistics JSON |
| [`recipes/`](recipes/) | Exact `transcribe-quantize` recipes for `r2t2-1.7b-q4_k_m.gguf` and `r2t2-1.7b-q3_k_m.gguf` |
| [`scripts/`](scripts/) | Self-contained copies of `collect_r2t2_imatrix.py`, `export_r2t2_llamacpp.py`, `eval_r2t2_arms.py`, and `dtype-table.js` |
| [`benchmarks/`](benchmarks/) | Raw JSON logs for every full 6-lang FLEURS, `eval600`, parity, streaming, speed, and ablation run |
| [`SHA256SUMS.txt`](SHA256SUMS.txt) | SHA-256 digests for all uploaded GGUFs (single-file + `llama.cpp/`) and the imatrix |
| [`LICENSE`](LICENSE), [`LICENSE_zh`](LICENSE_zh), [`NOTICE`](NOTICE) | NetEase Youdao Model Use License Agreement (EN & ZH) and required §4.1(a) attribution notice |

---

## Credits & License

- **Original Model**: [NetEase Youdao — Confucius4-R2T2](https://huggingface.co/netease-youdao/Confucius4-R2T2) (built on `Qwen/Qwen3-ASR-1.7B`).
- **Inspiration & Ecosystem**: [`davidxifeng/Confucius4-R2T2-gguf`](https://huggingface.co/davidxifeng/Confucius4-R2T2-gguf) and [`audio.cpp`](https://github.com/0xShug0/audio.cpp), plus community quantization insights benchmarked against [`cstr/confucius4-r2t2-GGUF`](https://huggingface.co/cstr/confucius4-r2t2-GGUF), [`FIT17/Confucius4-R2T2-GGUF`](https://huggingface.co/FIT17/Confucius4-R2T2-GGUF), [`mradermacher/Confucius4-R2T2-GGUF`](https://huggingface.co/mradermacher/Confucius4-R2T2-GGUF), and [Artefact2's GGUF analysis](https://gist.github.com/Artefact2/b5f810600771265fc1e39442288e8ec9).
- **License**: Distributed under the **NetEase Youdao Model Use License Agreement** — see [`LICENSE`](LICENSE), [`LICENSE_zh`](LICENSE_zh), and [`NOTICE`](NOTICE).
