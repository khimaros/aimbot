---
base_model: deepseek-ai/DeepSeek-V4.1-Flash-1214
base_model_relation: quantized
quantized_by: AtomicChat
license: mit
library_name: gguf
pipeline_tag: image-text-to-text
tags:
- gguf
- llama-cpp
- atomic-chat
- deepseek
- deepseek_v41
- moe
- multimodal
---

# Read our guide: [How to Run DeepSeek V4.1 Flash 1214 Locally](https://atomic.chat/blog/guides/how-to-run-deepseek-locally?utm_source=huggingface&utm_medium=referral&utm_campaign=hf_deepseek_v4_1_flash_1214&utm_content=h1_guide)
<div>
  <p style="margin: 0 0 0px 0; margin-top: 0px;">
    <em>Run DeepSeek V4.1 Flash 1214 locally with text and images.</em>
  </p>
  <div style="display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-top: 10px; margin-bottom: 10px;">
    <a href="https://atomic.chat/?utm_source=huggingface&utm_medium=referral&utm_campaign=hf_deepseek_v4_1_flash_1214&utm_content=btn_atomic"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_atomic.png" width="162" alt="Atomic Chat"></a>
    <a href="https://discord.gg/8wGSsvmg4V"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_discord.png" width="119" alt="Discord"></a>
    <a href="https://github.com/AtomicBot-ai/Atomic-Chat"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_github.png" width="115" alt="GitHub"></a>
    <a href="https://x.com/atomic_chat_hq"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_x.png" width="108" alt="X"></a>
  </div>
  <ul style="margin: 0;">
    <li><a href="https://atomic.chat/?utm_source=huggingface&amp;utm_medium=referral&amp;utm_campaign=hf_deepseek_v4_1_flash_1214&amp;utm_content=bullet_app">Atomic Chat</a> is the best way to run it locally. It also runs in <a href="#run-with-llamacpp">llama.cpp</a>.</li>
    <li>For a smaller download, try <a href="https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GSQ-RCO-GGUF">GSQ-RCO</a>. For an uncensored model, see <a href="https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1017-Uncensored-GSQ-RCO-GGUF">Flash 1017 Uncensored</a>.</li>
    <li>Or try DeepSeek V4.1 Flash 1214 Uncensored <a href="https://aimlapi.com/deepseek-v4-1-flash-1214-uncensored?utm_source=huggingface&amp;utm_medium=referral&amp;utm_campaign=hf_deepseek_v4_1_flash_1214&amp;utm_content=bullet_api">via API</a>.</li>
  </ul>
</div>

## Downloads

Among the AD builds, **AD-IQ1_M** is the smallest and **AD-IQ2_XS** is the smallest above 90% top-1 agreement on both text and code. Keep all its shards together, including the small first shard with the model metadata. Each folder includes its own Engram table. File sizes are decimal GB and exclude the optional files. Runtime RAM and VRAM use depend on context and offload settings.

| Download | GB | Files | Bits per weight | Text top-1 | Code top-1 |
|---|---:|---:|---:|---:|---:|
| [AD-MXFP4](https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF/tree/main/AD-MXFP4) | 433.01 | 10 | 4.628 | 97.82% | 98.45% |
| [AD-Q3_K](https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF/tree/main/AD-Q3_K) | 375.30 | 9 | 4.011 | 95.09% | 96.82% |
| [AD-Q2_K](https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF/tree/main/AD-Q2_K) | 325.62 | 8 | 3.480 | 91.04% | 94.07% |
| [AD-IQ2_XS](https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF/tree/main/AD-IQ2_XS) | 307.36 | 8 | 3.285 | 90.20% | 93.78% |
| [AD-IQ1_M](https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF/tree/main/AD-IQ1_M) | 261.49 | 7 | 2.795 | 84.67% | 90.44% |

[SHA-256 checksums](./SHA256SUMS) · [AD metrics](./metrics.json)

## IQ downloads and paired evaluation

Each download includes its Engram table. Keep every shard in the same folder and load the first one. The remaining weights alone do not describe the memory needed to run the model.

| Download | GB | Engram GB | Files | Expert tensors | Measurements |
|---|---:|---:|---:|---|---|
| [IQ2_XXS](https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF/tree/main/IQ2_XXS) | 213.51 | 64.51 (Q2_K) | 7 | 115 × IQ2_XXS, 5 × Q2_K | [Metrics](./IQ2_XXS/metrics.json) · [Types](./IQ2_XXS/allocation.json) |
| [IQ2_XS](https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF/tree/main/IQ2_XS) | 231.76 | 64.51 (Q2_K) | 7 | 115 × IQ2_XS, 5 × Q2_K | [Metrics](./IQ2_XS/metrics.json) · [Types](./IQ2_XS/allocation.json) |
| [IQ2_S](https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF/tree/main/IQ2_S) | 249.28 | 64.51 (Q2_K) | 7 | 80 × IQ2_S, 40 × Q2_K | [Metrics](./IQ2_S/metrics.json) · [Types](./IQ2_S/allocation.json) |
| [IQ3_XXS](https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF/tree/main/IQ3_XXS) | 310.30 | 84.48 (Q3_K) | 8 | 80 × IQ3_XXS, 40 × IQ3_S | [Metrics](./IQ3_XXS/metrics.json) · [Types](./IQ3_XXS/allocation.json) |
| [IQ3_M](https://huggingface.co/AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF/tree/main/IQ3_M) | 369.33 | 104.45 (IQ4_XS) | 9 | 48 × MXFP4, 72 × IQ3_S | [Metrics](./IQ3_M/metrics.json) · [Types](./IQ3_M/allocation.json) |

We quantized the original DeepSeek checkpoint with our 456-window importance matrix. We matched the tensor types of the [Xylolabs controls](https://huggingface.co/Xylolabs/DeepSeek-V4.1-Flash-1214-GGUF/tree/2d1ec71ff202273d9d515fa9483906b6b9b989a5) and evaluated their published shards separately. The scale fit adjusts only the FP16 scales in routed IQ blocks. Q2_K and native MXFP4 expert tensors stay unchanged. The metrics files include the unadjusted build and the exact byte counts.

We used eight A100 40 GB GPUs and the same compressed reference logits for each pair. Each text and code sample covers 12 windows of 4,096 tokens, with 24,564 positions scored per corpus. Top-1 measures agreement with the reference. Lower KL and PPL are better. The final column gives the paired difference in mean KL with a 95% bootstrap interval over windows.

| Format | Sample | Mean KL | p99 KL | Top-1 | PPL | Δ KL vs. control [95% interval] |
|---|---|---:|---:|---:|---:|---|
| Xylolabs IQ2_XXS | Text | 0.188878 | 2.16121 | 85.943% | 2.80982 | — |
| AtomicChat IQ2_XXS | Text | 0.175396 | 2.00235 | 86.741% | 2.77268 | -0.013482 [-0.018173, -0.008478] |
| Xylolabs IQ2_XXS | Code | 0.169703 | 2.35825 | 89.338% | 2.17335 | — |
| AtomicChat IQ2_XXS | Code | 0.158044 | 2.16528 | 89.957% | 2.13714 | -0.011659 [-0.017233, -0.006322] |
| Xylolabs IQ2_XXS | Mixed | 0.107236 | 1.70541 | 93.144% | 1.59305 | — |
| AtomicChat IQ2_XXS | Mixed | 0.094332 | 1.53470 | 93.560% | 1.58302 | -0.012904 [-0.020156, -0.007020] |
| Xylolabs IQ2_XS | Text | 0.148806 | 1.76419 | 87.889% | 2.74775 | — |
| AtomicChat IQ2_XS | Text | 0.134281 | 1.56828 | 88.377% | 2.72089 | -0.014525 [-0.018918, -0.010469] |
| Xylolabs IQ2_XS | Code | 0.141079 | 1.97052 | 90.490% | 2.13603 | — |
| AtomicChat IQ2_XS | Code | 0.134542 | 2.02664 | 90.653% | 2.11570 | -0.006537 [-0.009972, -0.003126] |
| Xylolabs IQ2_XS | Mixed | 0.082653 | 1.29671 | 94.191% | 1.56894 | — |
| AtomicChat IQ2_XS | Mixed | 0.074025 | 1.19582 | 94.602% | 1.55831 | -0.008628 [-0.010542, -0.006554] |
| Xylolabs IQ2_S | Text | 0.112995 | 1.32912 | 89.395% | 2.66265 | — |
| AtomicChat IQ2_S | Text | 0.105572 | 1.32316 | 89.611% | 2.64879 | -0.007423 [-0.010909, -0.004082] |
| Xylolabs IQ2_S | Code | 0.120818 | 1.84052 | 91.243% | 2.08739 | — |
| AtomicChat IQ2_S | Code | 0.116214 | 1.71317 | 91.638% | 2.07023 | -0.004604 [-0.008644, -0.000767] |
| Xylolabs IQ2_S | Mixed | 0.067220 | 1.17706 | 94.846% | 1.54415 | — |
| AtomicChat IQ2_S | Mixed | 0.061243 | 1.05623 | 95.176% | 1.53999 | -0.005977 [-0.008450, -0.003650] |
| Xylolabs IQ3_XXS | Text | 0.051909 | 0.64685 | 92.778% | 2.60205 | — |
| AtomicChat IQ3_XXS | Text | 0.047730 | 0.61109 | 92.986% | 2.57727 | -0.004179 [-0.006339, -0.002146] |
| Xylolabs IQ3_XXS | Code | 0.045034 | 0.70027 | 94.891% | 1.96452 | — |
| AtomicChat IQ3_XXS | Code | 0.041548 | 0.62185 | 95.196% | 1.95332 | -0.003486 [-0.004884, -0.002058] |
| Xylolabs IQ3_XXS | Mixed | 0.027945 | 0.48931 | 96.816% | 1.51740 | — |
| AtomicChat IQ3_XXS | Mixed | 0.024449 | 0.42980 | 97.012% | 1.51066 | -0.003496 [-0.005337, -0.001810] |
| Xylolabs IQ3_M | Text | 0.027000 | 0.33887 | 94.781% | 2.55305 | — |
| AtomicChat IQ3_M | Text | 0.022687 | 0.27488 | 95.310% | 2.52581 | -0.004313 [-0.005661, -0.003047] |
| Xylolabs IQ3_M | Code | 0.021334 | 0.32150 | 96.666% | 1.92845 | — |
| AtomicChat IQ3_M | Code | 0.018605 | 0.26799 | 96.739% | 1.91682 | -0.002729 [-0.003778, -0.001731] |
| Xylolabs IQ3_M | Mixed | 0.013570 | 0.25274 | 97.675% | 1.50195 | — |
| AtomicChat IQ3_M | Mixed | 0.011653 | 0.20835 | 97.851% | 1.49827 | -0.001917 [-0.002672, -0.001221] |

The mixed sample uses 12 additional windows from the final third of both corpora. It shares no 32-token sequences with the main samples. We have used these panels in earlier experiments. Small differences can fall within sampling variation. These results measure next-token fidelity. Task accuracy, vision, DSpark and desktop compatibility were outside this test.

We measured IQ2_XS in an earlier run using the same panels. The ten Xylolabs control shards match the linked revision by SHA-256. On code, IQ2_XS reduced mean KL, while p99 KL rose from 1.97052 to 2.02664. The 95% interval for its Top-1 change on code includes zero.

### Run an IQ build

Use a CUDA build of llama.cpp at the revision linked below. Choose one pair of commands.

```bash
hf download AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF --include 'IQ2_XXS/*.gguf' --local-dir ./flash-1214
llama-server -m ./flash-1214/IQ2_XXS/DeepSeek-V4.1-Flash-1214-Atomic-IQ2_XXS-00001-of-00007.gguf -ngl 99 -fa on -c 8192 -np 1 --jinja

hf download AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF --include 'IQ2_XS/*.gguf' --local-dir ./flash-1214
llama-server -m ./flash-1214/IQ2_XS/DeepSeek-V4.1-Flash-1214-Atomic-IQ2_XS-00001-of-00007.gguf -ngl 99 -fa on -c 8192 -np 1 --jinja

hf download AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF --include 'IQ2_S/*.gguf' --local-dir ./flash-1214
llama-server -m ./flash-1214/IQ2_S/DeepSeek-V4.1-Flash-1214-Atomic-IQ2_S-00001-of-00007.gguf -ngl 99 -fa on -c 8192 -np 1 --jinja

hf download AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF --include 'IQ3_XXS/*.gguf' --local-dir ./flash-1214
llama-server -m ./flash-1214/IQ3_XXS/DeepSeek-V4.1-Flash-1214-Atomic-IQ3_XXS-00001-of-00008.gguf -ngl 99 -fa on -c 8192 -np 1 --jinja

hf download AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF --include 'IQ3_M/*.gguf' --local-dir ./flash-1214
llama-server -m ./flash-1214/IQ3_M/DeepSeek-V4.1-Flash-1214-Atomic-IQ3_M-00001-of-00009.gguf -ngl 99 -fa on -c 8192 -np 1 --jinja
```

## Run with llama.cpp

For the AD series, we used [llama.cpp at a1029209](https://github.com/ggml-org/llama.cpp/tree/a10292098171621ff1daae85e880f6db0c0aeea4) on eight A100 80 GB GPUs. For the same setup, install the Hugging Face CLI and a CUDA build of llama.cpp. Run the following in a shell. For a smaller build, replace the folder name and first shard with the matching pair from the table.

```bash
hf download AtomicChat/DeepSeek-V4.1-Flash-1214-GGUF --include 'AD-MXFP4/*.gguf' --local-dir ./flash-1214
llama-server -m ./flash-1214/AD-MXFP4/DeepSeek-V4.1-Flash-1214-AD-MXFP4-00001-of-00010.gguf -ngl 99 -ts 3.5,5,5,5,5,5,5,7.5 -fa on -c 8192 -np 1 --jinja
```

Open the server’s local chat interface or try this request from another terminal.

```bash
curl -s http://127.0.0.1:8080/v1/chat/completions \
  -H 'Content-Type: application/json' \
  -d '{"messages":[{"role":"user","content":"What is the capital of France? Give only the city name."}],"temperature":0,"max_tokens":64,"chat_template_kwargs":{"thinking":false}}'
```

### Optional files

- [Vision projector](./mmproj-DeepSeek-V4.1-Flash-1214-BF16.gguf) for image inputs. Text-only prompts do not need this file.
- [DSpark draft](./DeepSeek-V4.1-Flash-1214-DSpark.gguf) for speculative decoding.
- [Chat template](./chat_template.jinja) and [DeepSeek’s encoding examples](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214/blob/main/encoding/README.md) for tool calls, thinking mode and multimodal prompts.

For vision, download the matching optional file to your working directory and append `--mmproj ./mmproj-DeepSeek-V4.1-Flash-1214-BF16.gguf` to the server command.

For dspark, download the matching optional file to your working directory and append `-md ./DeepSeek-V4.1-Flash-1214-DSpark.gguf --spec-type draft-dspark --spec-draft-n-max 5` to the server command.

## What changed in Flash 1214

Flash 1214 can call independent tools in parallel. For example, a coding agent can look up a function and its tests in one round trip. [DeepSeek reports](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214#introduction) shorter waits on multi-step tasks than with Flash 1017, with similar overall output lengths.

## Fidelity to the converted reference

![Top-1 agreement on held-out text and code by GGUF size](./assets/size-quality.png)

For the AD series, we evaluated the same 12 windows of 4,096 tokens per corpus with llama-perplexity on eight A100 80 GB GPUs. The reference keeps native MXFP4 experts, expands FP8 and Engram to BF16 and retains selected F32 tensors. We used the original 1214 template for the chat checks. The benchmark excludes DSpark and the vision projector. We report reference PPL from the paired comparison against the saved logits. Small differences from a standalone PPL run can arise from logit compression.

Lower KL is closer to the reference. The 99th percentile shows the tail of the distribution. Top-1 measures how often the most likely token agrees. Approximate 95% intervals use 1.96 times llama-perplexity’s position-level standard errors. Correlation between tokens can make these intervals too narrow.

| Build | Corpus | PPL | Reference PPL | Mean KL ± 95% | p99 KL | Top-1 ± 95% |
|---|---|---:|---:|---:|---:|---:|
| AD-MXFP4 | neutral | 2.5109 | 2.5149 | 0.00440 ± 0.00023 | 0.0532 | 97.82% ± 0.18 pp |
| AD-MXFP4 | code | 1.8995 | 1.8964 | 0.00424 ± 0.00027 | 0.0648 | 98.45% ± 0.15 pp |
| AD-Q3_K | neutral | 2.5409 | 2.5149 | 0.02413 ± 0.00108 | 0.3032 | 95.09% ± 0.27 pp |
| AD-Q3_K | code | 1.9109 | 1.8964 | 0.01809 ± 0.00089 | 0.2601 | 96.82% ± 0.22 pp |
| AD-Q2_K | neutral | 2.5644 | 2.5149 | 0.07827 ± 0.00261 | 0.9211 | 91.04% ± 0.36 pp |
| AD-Q2_K | code | 1.9636 | 1.8964 | 0.05163 ± 0.00194 | 0.7003 | 94.07% ± 0.30 pp |
| AD-IQ2_XS | neutral | 2.6266 | 2.5149 | 0.09366 ± 0.00312 | 1.1511 | 90.20% ± 0.37 pp |
| AD-IQ2_XS | code | 1.9664 | 1.8964 | 0.06047 ± 0.00227 | 0.8135 | 93.78% ± 0.30 pp |
| AD-IQ1_M | neutral | 2.8868 | 2.5149 | 0.23001 ± 0.00656 | 2.5411 | 84.67% ± 0.45 pp |
| AD-IQ1_M | code | 2.1153 | 1.8964 | 0.14632 ± 0.00501 | 1.8438 | 90.44% ± 0.37 pp |

## Precision by tensor

The compressed AD builds use importance statistics collected on this 1214 checkpoint. We calibrated on 456 windows of 4,096 tokens each. The Engram lookup table uses a fixed type. All 46,080 expert projections had nonzero counts. The lookup tables and four indexer key projections had no direct importance data. We use Q8_0 for those key projections, input embeddings and the output head. The outer blocks are layers 0, 1, 38 and 39.

| Build | Routed gate and up | Routed down | Outer blocks | Engram |
|---|---|---|---|---|
| AD-MXFP4 | MXFP4 | MXFP4 | MXFP4 | Q5_K |
| AD-Q3_K | Q3_K | MXFP4 | MXFP4 | Q4_K |
| AD-Q2_K | Q2_K | Q3_K | MXFP4 | Q4_K |
| AD-IQ2_XS | IQ2_XS | Q3_K | Q3_K | Q4_K |
| AD-IQ1_M | IQ1_M | IQ2_XS | Q3_K | Q4_K |

**AD-IQ2_XS update.** Use all eight files from the current folder. We withdrew the initial seven-file build after repeated output on both chat checks. The replacement uses Q3_K for the routed down projections and passed both checks. Remove any older seven-file set before loading this version.

## Team and license

[Atomic Chat](https://atomic.chat/?utm_source=huggingface&utm_medium=referral&utm_campaign=hf_deepseek_v4_1_flash_1214&utm_content=team) builds an open-source desktop app for running models locally and offline. Our team converted and quantized the [original checkpoint](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214/tree/8108c1f477ea07125394e8be834696f6f9b13cfe). DeepSeek released the model under the [MIT license](./LICENSE).
