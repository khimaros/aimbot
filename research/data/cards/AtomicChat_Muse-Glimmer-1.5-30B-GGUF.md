---
base_model: meta-models/Muse-Glimmer-1.5-30B
base_model_revision: 4bc2b4050e6e7ea0d989131dbe55d7eb5b1a72aa
base_model_relation: quantized
quantized_by: AtomicChat
pipeline_tag: image-text-to-text
library_name: gguf
license: apache-2.0
tags:
- imatrix
- gsq
- rco
- mixed-precision
- gguf
- llama.cpp
- speculative-decoding
- dflash2
- muse
- muse-glimmer
- meta-models
- quantized
- conversational
- atomic-chat
---

# How to Run Muse Glimmer 1.5 30B Locally
<p style="margin-top: 0; margin-bottom: 0;">
  <em>GGUF quantizations of Meta’s original Muse Glimmer 1.5 30B BF16 weights.</em>
</p>
<div style="display: flex; gap: 8px; align-items: center; margin-top: 10px; margin-bottom: 10px;">
  <a href="https://atomic.chat/?utm_source=huggingface&utm_medium=referral&utm_campaign=hf_muse_glimmer_1_5_30b&utm_content=btn_atomic"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_atomic.png" width="162" alt="Atomic Chat"></a>
  <a href="https://discord.gg/8wGSsvmg4V"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_discord.png" width="119" alt="Discord"></a>
  <a href="https://github.com/AtomicBot-ai/Atomic-Chat"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_github.png" width="115" alt="GitHub"></a>
  <a href="https://x.com/atomic_chat_hq"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_x.png" width="108" alt="X"></a>
</div>
<ul style="margin: 0 0 12px 0;">
  <li><a href="https://atomic.chat/?utm_source=huggingface&utm_medium=referral&utm_campaign=hf_muse_glimmer_1_5_30b&utm_content=bullet_app"><strong>Atomic Chat is the best way to run it locally. You can also run it in llama.cpp.</strong></a></li>
  <li><a href="#muse-auto-on-metal-and-cuda"><strong>Muse Auto benchmarks on Apple M4 Max and RTX 3070</strong></a> and <a href="https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/tree/main/muse-assets">optional neural selectors</a>.</li>
  <li>Using Hermes Agent? <a href="https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-Hermes-Agent-LoRA"><strong>Get Muse for Hermes</strong></a> as a standalone 9.21 GB GGUF or a separate LoRA v5. The model card includes Atomic Chat setup instructions and paired coding results.</li>
  <li><a href="https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-Uncensored-GGUF">Uncensored GGUFs</a> have a separate release page.</li>
  <li>Run Muse Glimmer 1.5 30B <a href="https://aimlapi.com/uncensored-ai-api">via Uncensored API</a>.</li>
</ul>
<hr style="margin: 0 0 16px 0;">

## Pick a file

### 🔥 NEW — GSQ-RCO Optimized Quants

Download **one GGUF**. For a file under 8 GB, start with [**GSQ-RCO 7.95 GB**](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-GSQ-RCO-7950M-IQ2_XXS_S.gguf). On our text sample, it picked the same next token as BF16 **81.50%** of the time, up from **76.23%** for IQ2_XXS at nearly the same size in the same H100 test.

- **Under 7.5 GB** — [GSQ-RCO 7.46 GB](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-GSQ-RCO-7460M-IQ2_XXS_XS.gguf) for the highest text agreement in this range. The [compact 2-bit files](#compact-2-bit-ggufs) go down to 7.21 GB.
- **Under 10 GB** — [RCO 9.80 GB](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-RCO-9800M-IQ2_XXS_RL.gguf) had the closest match to BF16 on both samples in this range.
- **Most accurate of these five by next-token agreement** — [RCO 10.65 GB](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-RCO-10650M-IQ3_S_RCO.gguf) matched BF16 on over 90% of predictions in both tests.

| Download | GB on disk | Text top-1 ↑ | Text KL ↓ | Code top-1 ↑ | Code KL ↓ |
| --- | ---: | ---: | ---: | ---: | ---: |
| [GSQ-RCO · IQ2_XXS_XS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-GSQ-RCO-7460M-IQ2_XXS_XS.gguf) | 7.46 | 77.511% | 0.452002 | 79.955% | 0.420337 |
| [GSQ-RCO · IQ2_XXS_S](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-GSQ-RCO-7950M-IQ2_XXS_S.gguf) | 7.95 | 81.500% | 0.313409 | 82.252% | 0.319388 |
| [RCO · IQ2_XXS_RM](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-RCO-8700M-IQ2_XXS_RM.gguf) | 8.70 | 84.983% | 0.193622 | 85.630% | 0.209463 |
| [RCO · IQ2_XXS_RL](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-RCO-9800M-IQ2_XXS_RL.gguf) | 9.80 | 88.795% | 0.115503 | 88.924% | 0.131727 |
| [RCO · IQ3_S_RCO](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-RCO-10650M-IQ3_S_RCO.gguf) | 10.65 | 90.451% | 0.081397 | 90.634% | 0.092646 |

<details>
<summary>Four additional GSQ-RCO and RCO builds for comparison</summary>

These files use the same precision assignments as the matching sizes above. Compare each pair to see the effect of GSQ rounding. The differences are small and vary by sample. For a first download, use the five recommendations above.

| Download | GB on disk | Text top-1 ↑ | Text KL ↓ | Code top-1 ↑ | Code KL ↓ |
| --- | ---: | ---: | ---: | ---: | ---: |
| [RCO · IQ2_XXS_RXS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/comparison/Muse-Glimmer-1.5-30B-RCO-7460M-IQ2_XXS_RXS.gguf) | 7.46 | 77.444% | 0.449702 | 79.741% | 0.417685 |
| [GSQ-RCO · IQ2_XXS_M](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/comparison/Muse-Glimmer-1.5-30B-GSQ-RCO-8700M-IQ2_XXS_M.gguf) | 8.70 | 85.099% | 0.194208 | 85.533% | 0.213148 |
| [GSQ-RCO · IQ2_XXS_L](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/comparison/Muse-Glimmer-1.5-30B-GSQ-RCO-9800M-IQ2_XXS_L.gguf) | 9.80 | 88.661% | 0.120785 | 88.844% | 0.133902 |
| [GSQ-RCO · IQ3_S_GSQ](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/comparison/Muse-Glimmer-1.5-30B-GSQ-RCO-10650M-IQ3_S_GSQ.gguf) | 10.65 | 90.365% | 0.086210 | 90.408% | 0.093855 |

The 10.65 GB GSQ-RCO file uses the suffix `IQ3_S_GSQ` to distinguish it from the standard 12.52 GB `IQ3_S`. The [measurement index](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/blob/main/gsq-results.json) maps all nine filenames to their original build names.

</details>

**How to read the scores.** Top-1 measures how often the model picks the same next token as BF16. Lower KL means the predicted probabilities are closer. The code test measures next-token prediction on source text. It does not evaluate whether generated code passes tests.

**Memory.** Sizes are decimal GB on disk. Allow extra memory for context, runtime buffers and the operating system. We haven’t verified that these files run on an 8 GB device.

### Larger GGUFs

**IQ4_XS** had the highest measured generation speed on one A100 80 GB at **68.3 tokens/s**. Speed varies by device and runtime. For images on CUDA, add the [BF16 vision projector](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/mmproj-Muse-Glimmer-1.5-30B-BF16.gguf) (3.85 GB).

| GGUF | GB on disk | Top-1 agreement | Mean KL divergence | Prompt tok/s | Generation tok/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Q8_0](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q8_0.gguf) | 29.61 | 99.285% | 0.00049 | 1534.9 | 43.2 |
| [Q6_K](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q6_K.gguf) | 22.87 | 98.644% | 0.00180 | 1357.6 | 45.9 |
| [Q5_K_M](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q5_K_M.gguf) | 19.81 | 97.568% | 0.00486 | 1475.6 | 49.3 |
| [Q4_K_M](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q4_K_M.gguf) | 16.94 | 95.448% | 0.01731 | 1528.3 | 53.1 |
| [IQ4_XS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ4_XS.gguf) | 15.22 | 95.668% | 0.01538 | 1603.1 | 68.3 |
| [Q3_K_M](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q3_K_M.gguf) | 13.68 | 91.642% | 0.05796 | 1142.1 | 57.7 |
| [IQ3_S](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ3_S.gguf) | 12.52 | 92.803% | 0.04782 | 1386.2 | 51.1 |

<details>
<summary>Earlier 2-bit and 3-bit downloads for existing setups</summary>

These files retain their original names and checksums. The speed measurements below apply only to these earlier files.

| GGUF | GB on disk | Top-1 agreement | Mean KL divergence | Prompt tok/s | Generation tok/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| [IQ3_XXS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ3_XXS.gguf) | 11.14 | 90.207% | 0.08334 | 1406.6 | 55.4 |
| [Q2_K](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q2_K.gguf) | 10.69 | 86.926% | 0.15318 | 910.7 | 67.3 |
| [IQ2_M](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ2_M.gguf) | 9.85 | 86.559% | 0.16747 | 1012.7 | 54.8 |
| [IQ2_S](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ2_S.gguf) | 9.13 | 83.187% | 0.25243 | 1016.9 | 56.7 |
| [IQ2_XS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ2_XS.gguf) | 8.71 | 81.421% | 0.30189 | 986.1 | 58.1 |
| [IQ2_XXS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ2_XXS.gguf) | 7.96 | 76.197% | 0.47985 | 1449.1 | 61.7 |

</details>

## Compact 2-bit GGUFs

For a file under 7.3 GB, **AD-IQ2_XXXXS** keeps the 52 attention value projections in Q4_K. **AD-IQ2_V2** saves another 63 MB and uses only IQ2_XXS and IQ2_S for all 418 weight matrices. Both are experimental. On our neutral text sample, both matched the original BF16 model’s next token less often than IQ2_XXS.

| GGUF | GB on disk | Top-1 agreement | Mean KL divergence | M4 Pro prompt tok/s | M4 Pro generation tok/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| [AD-IQ2_XXXXS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-AD-IQ2_XXXXS.gguf) | 7.27 | 74.890% | 0.53608 | 108.4 | 13.82 |
| [AD-IQ2_V2](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-AD-IQ2_V2.gguf) | 7.21 | 73.198% | 0.59616 | 108.6 | 13.81 |

We compared both files with the original BF16 model on the same 16 neutral text chunks of 2,048 tokens using an RTX A6000. The speeds in this table are averages of three runs on an Apple M4 Pro with 24 GiB of unified memory using Metal in Atomic Chat (llama.cpp `cda0f9256`, 128 prompt tokens and a separate 64-token generation test).

**Memory on 8 GB devices.** With a 2,048-token context, AD-IQ2_V2 reached 7.29 GiB peak RSS for the Linux CPU server alone. This leaves little room for the operating system and other apps. We haven’t tested these files on an 8 GB machine. For a low-memory text setup, use one slot and skip the vision projector and draft model.

```sh
llama-server -m Muse-Glimmer-1.5-30B-AD-IQ2_XXXXS.gguf --jinja -c 2048 -np 1 -b 128 -ub 128 -fa on --no-repack
```

## Run locally

We tested [llama.cpp `af0cdb0a1e50`](https://github.com/ggml-org/llama.cpp/commit/af0cdb0a1e502a5610e4d44cb2047d27208f8c60). For the 7.95 GB model, run

```sh
llama-server -m Muse-Glimmer-1.5-30B-GSQ-RCO-7950M-IQ2_XXS_S.gguf --jinja -ngl 99 -c 2048 -np 1 -fa on
```

For the 15.22 GB model, run

```sh
llama-server -m Muse-Glimmer-1.5-30B-IQ4_XS.gguf --jinja -ngl 99 -c 8192 -np 1 -fa on
```

## Images

Download **one** projector and add the flags below to the command above.

| Projector | GB on disk | llama-server flags |
| --- | ---: | --- |
| [BF16](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/mmproj-Muse-Glimmer-1.5-30B-BF16.gguf) (recommended on CUDA) | 3.85 | `--mmproj mmproj-Muse-Glimmer-1.5-30B-BF16.gguf --image-max-tokens 4096` |
| [F16](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/mmproj-Muse-Glimmer-1.5-30B-F16.gguf) (CPU) | 3.85 | `--mmproj mmproj-Muse-Glimmer-1.5-30B-F16.gguf --no-mmproj-offload --image-max-tokens 4096` |

With the BF16 projector on an H100, Q4_K_M correctly identified a solid blue image and three colored shapes. The F16 projector on the GPU produced repeated characters on the blue image with both Q4_K_M and the BF16 language model. Both answered correctly when we moved the F16 projector to the CPU with `--no-mmproj-offload`.

We checked text generation on each quant. We haven’t tested video or long contexts.

## Optional DFlash-2 drafter

For speculative decoding, use one of the two Muse Glimmer 1.5 draft models from [ggml-org](https://huggingface.co/ggml-org/Muse-Glimmer-1.5-30B-GGUF/tree/4d7120d7c9272fb8b6a99856c30d1a551dcbc2aa). The speed measurements above used the main model alone.

To let llama.cpp download the model and select a drafter for text generation, run

```sh
llama-server -hf AtomicChat/Muse-Glimmer-1.5-30B-GGUF:Q4_K_M --no-mmproj \
  --spec-type draft-dflash2 --spec-draft-n-max 15 -fa on -np 1 -c 8192
```

For local files, download [Q4_0](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/dflash-Muse-Glimmer-1.5-30B-Q4_0.gguf) (1.57 GB) or [Q8_0](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/dflash-Muse-Glimmer-1.5-30B-Q8_0.gguf) (2.96 GB). Add these flags to the command in [Run locally](#run-locally), replacing the filename if you chose Q8_0.

```sh
-md dflash-Muse-Glimmer-1.5-30B-Q4_0.gguf --spec-type draft-dflash2 --spec-draft-n-max 15
```

## Muse Auto on Metal and CUDA

Muse Auto RC1 uses a small neural network to choose which token sequences to try next. Muse checks the proposed tokens in one pass. [Download the selectors and draft vocabulary](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/tree/main/muse-assets) or see the [setup instructions](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/blob/main/muse-assets/README.md).

| Hardware | Model and acceleration | Measured generation speed |
|---|---|---|
| Apple M4 Max, 48 GB (Metal) | IQ4_XS + DFlash2 Q4_0. The selector picks seven tree nodes to check alongside the first token. A smaller draft vocabulary speeds up proposals. | **101.65 tokens/s** over the first 10 requests after warm-up, **81.06 tokens/s** across all 80 requests |
| NVIDIA RTX 3070, 8 GB (CUDA, Linux) | GSQ-RCO 7460M. The selector ranks continuations from repeated text. No separate drafter is needed. | **54.80 tokens/s** across 12 requests, including two 1,024-token replies |

We measured greedy text generation with `strata-poly --auto`, a 4,096-token context and one request at a time. Rates exclude model loading, prompt processing and the first token of each reply.

On the Mac, we repeated ten prompts for eight rounds, reusing a 128-token prefix. As the GPU clock fell, the last round averaged 62.06 tokens/s. The two runs used different workloads and quantizations, so the rates do not directly compare the GPUs.

The selectors work with Muse Auto RC1. The llama.cpp commands above run without them.

## How we measured

All files use [Meta’s BF16 checkpoint](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B/tree/4bc2b4050e6e7ea0d989131dbe55d7eb5b1a72aa). We generated each file from the same BF16 conversion. IQ presets and Q2_K use our [importance matrix](https://huggingface.co/datasets/AtomicChat/Muse-Glimmer-1.5-30B-GGUF-metrics) collected over 9,577 full chunks of 512 tokens (4,903,424 tokens). Comparing the first half of the calibration set with the full set, 414 of 417 tensors reached a cosine similarity of 0.995 or higher. The lowest was 0.9876. We used llama.cpp defaults without a matrix for Q3_K_M through Q8_0. [Meta’s trained INT4 version](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B-GGUF) is a separate checkpoint.

**GSQ-RCO and RCO.** Our RCO implementation assigns precision to each of 418 weight matrices within a file size limit. GSQ also adjusts rounding for eligible IQ2 and IQ3 weights. We tested all nine mixed-precision files on one H100 PCIe using 16 chunks of 2,048 tokens per [evaluation set](https://huggingface.co/datasets/AtomicChat/calib-corpora/tree/7c6e80da63170ebabb3110800b377309240f79de/eval). All nine passed six short English and Russian generation checks. Speed, vision, DFlash-2 and long contexts remain untested for these nine files. See the [full benchmark results](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/blob/main/measurements/results.json) and [tensor assignments and checks](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/tree/main/measurements).

<details>
<summary>Quantization method</summary>

AtomicChat implemented this variant independently, drawing on [GSQ](https://github.com/IST-DASLab/GSQ) and [RCO](https://github.com/IST-DASLab/RCO).

1. We estimated the effect of each candidate encoding for 418 weight matrices on four 192-token excerpts. We minimized the sum of those KL estimates under each file size limit.
2. For eligible IQ2 and IQ3 decoder matrices, we picked one alternative from 12 neighboring lattice codes. We optimized Gumbel-Softmax logits with Lion for 20 steps, keeping signs and scales fixed.
3. We used 4,608 calibration tokens to estimate activation covariances and another 1,536 to check output error by row. The [refinement log](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/blob/main/measurements/refinement.jsonl) records the changes. The measurement files use the original build names, with the size in MB as the identifier.

</details>

**Larger and earlier GGUFs.** We measured these files with [llama.cpp `af0cdb0a1e50`](https://github.com/ggml-org/llama.cpp/commit/af0cdb0a1e502a5610e4d44cb2047d27208f8c60) and CUDA 12.8 on NVIDIA A100 SXM4 80 GB GPUs, one GPU per test. For text quality, `llama-perplexity` compared each file with BF16 logits on the same 16 chunks of 2,048 tokens from [AtomicChat’s neutral evaluation set](https://huggingface.co/datasets/AtomicChat/calib-corpora/blob/7c6e80da63170ebabb3110800b377309240f79de/eval/neutral/eval_neutral.txt).

The A100 speeds in the larger and earlier GGUF tables are averages of six `llama-bench` samples (two runs of three repetitions) with a 512-token prompt and a separate 128-token generation test, Flash Attention enabled and all layers on GPU. Several jobs shared the host. These short text tests don’t measure long-context or image performance.

```sh
llama-bench -m Muse-Glimmer-1.5-30B-IQ4_XS.gguf -p 512 -n 128 -r 3 -ngl 99 -t 6 -fa on
```

[GSQ-RCO and RCO results](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/blob/main/gsq-results.json) · [Standard results](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/blob/main/results.json) · [SHA-256 checksums](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/blob/main/SHA256SUMS) · [Apache 2.0 license](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/blob/main/LICENSE) · [Meta’s usage policy](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B/blob/main/USAGE_POLICY.md)
