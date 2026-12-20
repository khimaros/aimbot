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
- gguf
- llama.cpp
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
  <li><a href="https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-Uncensored-GGUF">Uncensored GGUFs</a> have a separate release page.</li>
  <li>Run Muse Glimmer 1.5 30B Uncensored via AI/ML API. <a href="https://aimlapi.com/lp/muse-glimmer-1-5-30b-uncensored?utm_source=huggingface&amp;utm_medium=referral&amp;utm_campaign=hf_muse_glimmer_1_5_30b&amp;utm_content=bullet_api">Try for free</a>.</li>
</ul>
<hr style="margin: 0 0 16px 0;">

## Pick a file

**IQ4_XS** had the highest measured generation speed on one A100 80 GB at **68.3 tokens/s**. Speed varies by device and runtime. Among the IQ2 files, **IQ2_XXS** led at 61.7 tokens/s (7.96 GB).

For the closest match to BF16 under 10 GB on disk, choose **IQ2_M**. Download one model file. For images on CUDA, add the [BF16 vision projector](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/mmproj-Muse-Glimmer-1.5-30B-BF16.gguf) (3.85 GB).

| GGUF | GB on disk | Top-1 agreement | Mean KL divergence | Prompt tok/s | Generation tok/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Q8_0](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q8_0.gguf) | 29.61 | 99.285% | 0.00049 | 1534.9 | 43.2 |
| [Q6_K](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q6_K.gguf) | 22.87 | 98.644% | 0.00180 | 1357.6 | 45.9 |
| [Q5_K_M](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q5_K_M.gguf) | 19.81 | 97.568% | 0.00486 | 1475.6 | 49.3 |
| [Q4_K_M](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q4_K_M.gguf) | 16.94 | 95.448% | 0.01731 | 1528.3 | 53.1 |
| [IQ4_XS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ4_XS.gguf) | 15.22 | 95.668% | 0.01538 | 1603.1 | 68.3 |
| [Q3_K_M](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q3_K_M.gguf) | 13.68 | 91.642% | 0.05796 | 1142.1 | 57.7 |
| [IQ3_S](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ3_S.gguf) | 12.52 | 92.803% | 0.04782 | 1386.2 | 51.1 |
| [IQ3_XXS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ3_XXS.gguf) | 11.14 | 90.207% | 0.08334 | 1406.6 | 55.4 |
| [Q2_K](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-Q2_K.gguf) | 10.69 | 86.926% | 0.15318 | 910.7 | 67.3 |
| [IQ2_M](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ2_M.gguf) | 9.85 | 86.559% | 0.16747 | 1012.7 | 54.8 |
| [IQ2_S](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ2_S.gguf) | 9.13 | 83.187% | 0.25243 | 1016.9 | 56.7 |
| [IQ2_XS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ2_XS.gguf) | 8.71 | 81.421% | 0.30189 | 986.1 | 58.1 |
| [IQ2_XXS](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/resolve/main/Muse-Glimmer-1.5-30B-IQ2_XXS.gguf) | 7.96 | 76.197% | 0.47985 | 1449.1 | 61.7 |

Top-1 agreement measures how often the quant and BF16 reference pick the same next token. Lower KL divergence means their predicted token probabilities are closer. File sizes use decimal GB. Runtime memory also depends on the context length, cache and compute buffers.

## Run locally

We tested [llama.cpp `af0cdb0a1e50`](https://github.com/ggml-org/llama.cpp/commit/af0cdb0a1e502a5610e4d44cb2047d27208f8c60). From the directory containing your downloads, run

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

## How we measured

All files use [Meta’s BF16 checkpoint](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B/tree/4bc2b4050e6e7ea0d989131dbe55d7eb5b1a72aa). We generated each file from the same BF16 conversion. IQ presets and Q2_K use our [importance matrix](https://huggingface.co/datasets/AtomicChat/Muse-Glimmer-1.5-30B-GGUF-metrics) collected over 9,577 full chunks of 512 tokens (4,903,424 tokens). Comparing the first half of the calibration set with the full set, 414 of 417 tensors reached a cosine similarity of 0.995 or higher. The lowest was 0.9876. We used llama.cpp defaults without a matrix for Q3_K_M through Q8_0. [Meta’s trained INT4 version](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B-GGUF) is a separate checkpoint.

We measured all rows with [llama.cpp `af0cdb0a1e50`](https://github.com/ggml-org/llama.cpp/commit/af0cdb0a1e502a5610e4d44cb2047d27208f8c60) and CUDA 12.8 on NVIDIA A100 SXM4 80 GB GPUs, one GPU per test. For text quality, `llama-perplexity` compared each file with BF16 logits on the same 16 chunks of 2,048 tokens from [AtomicChat’s neutral evaluation set](https://huggingface.co/datasets/AtomicChat/calib-corpora/blob/7c6e80da63170ebabb3110800b377309240f79de/eval/neutral/eval_neutral.txt).

Speed is the mean of six `llama-bench` samples (two runs of three repetitions) with a 512-token prompt and a separate 128-token generation test, Flash Attention enabled and all layers on GPU. Several jobs shared the host. These short text tests don’t measure long-context or image performance.

```sh
llama-bench -m Muse-Glimmer-1.5-30B-IQ4_XS.gguf -p 512 -n 128 -r 3 -ngl 99 -t 6 -fa on
```

[Detailed results](./results.json) · [SHA-256 checksums](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/blob/main/SHA256SUMS) · [Apache 2.0 license](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-GGUF/blob/main/LICENSE) · [Meta’s usage policy](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B/blob/main/USAGE_POLICY.md)
