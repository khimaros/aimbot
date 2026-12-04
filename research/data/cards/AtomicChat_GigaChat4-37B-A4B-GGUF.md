---
license: other
license_name: giga-noncommercial-for-individuals-1.0
license_link: https://huggingface.co/AtomicChat/GigaChat4-37B-A4B-GGUF/blob/main/LICENSE.txt
base_model: ai-sage/GigaChat4-37B-A4B-bf16
tags: [gguf]
pipeline_tag: text-generation
---
# GigaChat4-37B-A4B GGUF

<p style="margin-top: 0; margin-bottom: 0;">
  <em>Three original Giga GGUFs, 17 AtomicChat quantizations, and a calibration matrix.</em>
</p>

<div style="display: flex; gap: 8px; align-items: center; margin-top: 10px; margin-bottom: 10px;">
  <a href="https://atomic.chat/?utm_source=huggingface&amp;utm_medium=referral&amp;utm_campaign=hf_gigachat4_37b_a4b_gguf&amp;utm_content=btn_atomic" rel="noreferrer"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/36fa9f758b3cd8b8ef1be3a5d99ff814dac5e462/btn_atomic.png" width="162" alt="Atomic Chat" referrerpolicy="no-referrer"></a>
  <a href="https://discord.gg/8wGSsvmg4V" rel="noreferrer"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/36fa9f758b3cd8b8ef1be3a5d99ff814dac5e462/btn_discord.png" width="119" alt="Discord" referrerpolicy="no-referrer"></a>
  <a href="https://github.com/AtomicBot-ai/Atomic-Chat" rel="noreferrer"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/36fa9f758b3cd8b8ef1be3a5d99ff814dac5e462/btn_github.png" width="115" alt="GitHub" referrerpolicy="no-referrer"></a>
  <a href="https://x.com/atomic_chat_hq" rel="noreferrer"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/36fa9f758b3cd8b8ef1be3a5d99ff814dac5e462/btn_x.png" width="108" alt="X" referrerpolicy="no-referrer"></a>
</div>

<ul style="margin: 0 0 12px 0;">
  <li>See <a href="https://huggingface.co/ai-sage/GigaChat4-37B-A4B-GGUF#llamacpp">Giga’s llama.cpp and MTP instructions</a>.</li>
  <li><a href="https://atomic.chat/?utm_source=huggingface&amp;utm_medium=referral&amp;utm_campaign=hf_gigachat4_37b_a4b_gguf&amp;utm_content=bullet_app" rel="noreferrer">Atomic Chat</a> runs open-weight models locally and offline.</li>
</ul>

<hr style="margin: 0 0 16px 0;">

Giga produced the original model and these stock conversions. This repository mirrors the files from [the vendor release](https://huggingface.co/ai-sage/GigaChat4-37B-A4B-GGUF/tree/67a25353c47fd2900865916af388a0cc6ff94699).

| GGUF | Size on disk |
| --- | ---: |
| [GigaChat4-37B-A4B-Q4_K_M.gguf](./GigaChat4-37B-A4B-Q4_K_M/GigaChat4-37B-A4B-Q4_K_M.gguf) | 23.25 GB |
| [GigaChat4-37B-A4B-Q6_K.gguf](./GigaChat4-37B-A4B-Q6_K/GigaChat4-37B-A4B-Q6_K.gguf) | 31.48 GB |
| [GigaChat4-37B-A4B-Q8_0.gguf](./GigaChat4-37B-A4B-Q8_0/GigaChat4-37B-A4B-Q8_0.gguf) | 40.74 GB |

See [the vendor's inference and MTP instructions](https://huggingface.co/ai-sage/GigaChat4-37B-A4B-GGUF#llamacpp) for [llama.cpp PR 32767](https://github.com/ggml-org/llama.cpp/pull/32767) at commit `0541e50e2fd463b376a3332fd891243aa5ce9c6a`.

## AtomicChat quantization study

We evaluated 17 quantization variants against our BF16 GGUF reference and the three original Giga GGUFs. This repository contains Giga’s mirrored weights, the AtomicChat variants, and [our aggregate benchmark results](./benchmarks/summary.tsv).

The table uses the second quality run. KLD measures divergence from BF16. Lower is better. Prompt processing and generation are benchmarked separately. The selected results below use generation at 128 tokens.

| Variant | Size (GB) | Text KLD | Code KLD | MMLU | GSM8K | Decode (tok/s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `BF16 reference` | 76.58 | — | — | 86/114 | 28/32 | 65.5 |
| `Giga Q8_0` | 40.74 | 0.0075 | 0.0192 | 86/114 | 28/32 | 97.9 |
| `AtomicChat Q8_0` | 40.74 | 0.0075 | 0.0192 | 86/114 | 28/32 | 97.8 |
| `Giga Q6_K` | 31.48 | 0.0162 | 0.0274 | 87/114 | 31/32 | 108.6 |
| `AtomicChat Q6_K` | 31.48 | 0.0147 | 0.0270 | 88/114 | 30/32 | 108.5 |
| `Giga Q4_K_M` | 23.25 | 0.0898 | 0.0943 | 89/114 | 29/32 | 121.6 |
| `AtomicChat Q4_K_M` | 23.25 | 0.0813 | 0.0845 | 86/114 | 28/32 | 121.1 |
| `AtomicChat Q4_K_S` | 21.87 | 0.0900 | 0.0908 | 85/114 | 27/32 | 123.9 |
| `AtomicChat IQ4_XS` | 20.60 | 0.1034 | 0.1015 | 86/114 | 26/32 | 122.4 |
| `AtomicChat IQ3_XXS` | 15.19 | 0.4015 | 0.2736 | 84/114 | 28/32 | 120.8 |
| `AtomicChat IQ2_M` | 12.99 | 0.6634 | 0.4272 | 76/114 | 23/32 | 124.4 |
| `AtomicChat IQ1_M` | 9.22 | 2.7753 | 1.7200 | 3/114 | 0/32 | 130.8 |
| `AtomicChat Q1_0` | 5.72 | 15.2326 | 14.4591 | 1/114 | 0/32 | 155.8 |

### Findings

- At 23.25 GB, our Q4_K_M had lower KLD than Giga's Q4_K_M on both domains in the second run. On the first run, its text KLD was lower and its code KLD was slightly higher. Giga's file answered three more MMLU questions and one more GSM8K question in these samples.
- Q4_K_S uses 1.39 GB less than Giga's Q4_K_M and has close KLD on the second run. IQ3_XXS uses 15.19 GB and scored 84/114 on MMLU and 28/32 on GSM8K. Its text top-1 agreement with BF16 was 80.5%.
- The lowest-bit experiments substantially degraded quality. Q1_0 and IQ1_M answered 1/114 and 3/114 MMLU questions and solved 0/32 GSM8K problems.

### Method

- The source was [Giga's BF16 checkpoint](https://huggingface.co/ai-sage/GigaChat4-37B-A4B-bf16/tree/e8f40e01f289d9bd71b10a21ca3fbad8a8f0d6dc). The conversion and benchmarks used the pinned llama.cpp port above.
- Our importance matrix was collected on the source BF16 conversion over 9,337 chunks of 512 tokens. We checked coverage of 93 routed expert tensors. Quantization was the only weight transformation applied to the original instruction-tuned checkpoint.
- We scored held-out neutral text and code at a 2,048-token context, with eight chunks per domain in the first run and sixteen in the second. The second sample interleaves languages. Its document IDs and source paths were checked against the calibration manifest.
- Task tests used the same 114 MMLU questions and 32 GSM8K questions across models with reasoning disabled. We also checked English and Russian chat, stopping, tool calls, and NextN on selected builds. These small samples are useful for comparison within this study.
- Speed is the average of three llama-bench runs on two NVIDIA RTX A6000 GPUs. The [complete TSV](./benchmarks/summary.tsv) gives the 512- and 2,048-token prompt rates, 128-token decode rate, peak memory per GPU, both rounds of KLD and top-1 results, and task results for all 21 builds.

### AtomicChat GGUF downloads

These 17 GGUFs were produced by AtomicChat from Giga’s BF16 checkpoint. The original Giga mirror remains listed above. The Q1, IQ1 and TQ1 files are research artifacts with severe degradation in the tests.

| GGUF | Size (GB) | Effective BPW |
| --- | ---: | ---: |
| [`Q8_0`](./atomicchat-quants/GigaChat4-37B-A4B-Q8_0-imatrix.gguf) | 40.74 | 8.519 |
| [`Q6_K`](./atomicchat-quants/GigaChat4-37B-A4B-Q6_K-imatrix.gguf) | 31.48 | 6.583 |
| [`Q5_K_M`](./atomicchat-quants/GigaChat4-37B-A4B-Q5_K_M-imatrix.gguf) | 27.24 | 5.696 |
| [`Q4_K_M`](./atomicchat-quants/GigaChat4-37B-A4B-Q4_K_M-imatrix.gguf) | 23.25 | 4.862 |
| [`MXFP4_MOE`](./atomicchat-quants/GigaChat4-37B-A4B-MXFP4_MOE-imatrix.gguf) | 22.09 | 4.619 |
| [`Q4_K_S`](./atomicchat-quants/GigaChat4-37B-A4B-Q4_K_S-imatrix.gguf) | 21.87 | 4.572 |
| [`IQ4_XS`](./atomicchat-quants/GigaChat4-37B-A4B-IQ4_XS-imatrix.gguf) | 20.60 | 4.308 |
| [`Q3_K_M`](./atomicchat-quants/GigaChat4-37B-A4B-Q3_K_M-imatrix.gguf) | 18.38 | 3.843 |
| [`IQ3_XXS`](./atomicchat-quants/GigaChat4-37B-A4B-IQ3_XXS-imatrix.gguf) | 15.19 | 3.176 |
| [`Q2_K`](./atomicchat-quants/GigaChat4-37B-A4B-Q2_K-imatrix.gguf) | 14.16 | 2.96 |
| [`IQ2_M`](./atomicchat-quants/GigaChat4-37B-A4B-IQ2_M-imatrix.gguf) | 12.99 | 2.716 |
| [`IQ2_XXS`](./atomicchat-quants/GigaChat4-37B-A4B-IQ2_XXS-imatrix.gguf) | 10.62 | 2.22 |
| [`IQ1_M`](./atomicchat-quants/GigaChat4-37B-A4B-IQ1_M-imatrix.gguf) | 9.22 | 1.927 |
| [`TQ1_0`](./atomicchat-quants/GigaChat4-37B-A4B-TQ1_0-imatrix.gguf) | 8.50 | 1.778 |
| [`IQ1_S`](./atomicchat-quants/GigaChat4-37B-A4B-IQ1_S-imatrix.gguf) | 8.38 | 1.752 |
| [`EX-Q1_0`](./atomicchat-quants/GigaChat4-37B-A4B-EX-Q1_0-imatrix.gguf) | 6.98 | 1.46 |
| [`Q1_0`](./atomicchat-quants/GigaChat4-37B-A4B-Q1_0-imatrix.gguf) | 5.72 | 1.196 |

### Importance matrix

[Download the AtomicChat importance matrix](./imatrix/GigaChat4-37B-A4B-imatrix.gguf). It contains calibration statistics collected from the BF16 GGUF. See [the redistribution notice](./NOTICE.txt) and [the license](./LICENSE.txt) for the terms covering the files and AtomicChat’s contributions.

## License and attribution

Copyright (c) 2026 Giga. The model and its derivatives are subject to the included [Noncommercial License for individuals 1.0](LICENSE.txt). Giga produced the source model and the three mirrored GGUFs. AtomicChat produced the additional quantizations and importance matrix and performed the evaluation described above.
