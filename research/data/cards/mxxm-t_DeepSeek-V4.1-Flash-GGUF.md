---
license: mit
base_model:
  - deepseek-ai/DeepSeek-V4.1-Flash-1214
base_model_relation: quantized
library_name: gguf
pipeline_tag: image-text-to-text
tags:
  - gguf
  - deepseek
  - deepseek-v4
  - moe
  - vision
  - multimodal
  - mxfp4
  - dspark
  - speculative-decoding
  - llmx
  - llama.cpp
  - mx-llama.cpp
---

# DeepSeek-V4.1-Flash-1214 (GGUF)

| | |
|---|---|
| **Model version** | **DeepSeek-V4.1-Flash-1214**, released by DeepSeek on 2026-12-14 |
| Source checkpoint | [deepseek-ai/DeepSeek-V4.1-Flash-1214](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214), commit `8108c1f4` (the later commit `1589ebaa` changes only its README) |
| Earlier versions | DeepSeek-V4.1-Flash-1017 on the [`1017`](https://huggingface.co/mxxm-t/DeepSeek-V4.1-Flash-1214-GGUF/tree/1017) branch, the first V4.1 release on the [`v4.1-flash-previous`](https://huggingface.co/mxxm-t/DeepSeek-V4.1-Flash-1214-GGUF/tree/v4.1-flash-previous) branch |

This repository was called `DeepSeek-V4.1-Flash-1017-GGUF`, and before that `DeepSeek-V4.1-Flash-GGUF`; the old names redirect here.
The 1214 files carry `general.version = 1214` in their headers and the version in their names.

[deepseek-ai/DeepSeek-V4.1-Flash-1214](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214) converted to GGUF, with its DSpark draft stages as a separate file and its vision encoder as an `mmproj` file.
The files run on **[llmx](https://github.com/mxxm-t/llmx)**.
Their tensor names, types and shapes are the same as the 1017 files', so a runtime that loads the 1017 files, such as **[mx-llama.cpp](https://github.com/mxxm-t/mx-llama.cpp)**, reads the same layout; the 1214 files have not been run on mx-llama.cpp yet.
DeepSeek's original model card follows below.

## Files

| file | size | notes |
|---|---|---|
| `DeepSeek-V4.1-Flash-1214-MXFP4-00001-of-00012.gguf` .. `-00012-of-00012.gguf` | 375.8 GiB in all | main model: routed experts MXFP4, the 40 image routing-bias tensors (`blk.N.exp_probs_b_vl.bias`) |
| `DeepSeek-V4.1-Flash-1214-MXFP4-E8-00001-of-00012.gguf` .. `-00012-of-00012.gguf` | 473.1 GiB in all | the same main model with the two Engram tables as Q8_0 (Two variants, below) |
| `DeepSeek-V4.1-Flash-1214-DSpark-MXFP4.gguf` | 7.43 GiB | DSpark draft stages, not a standalone model |
| `mmproj-DeepSeek-V4.1-Flash-1214-F16.gguf` | 0.90 GiB | vision encoder and projector, F16 |
| `mmproj-DeepSeek-V4.1-Flash-1214-F32.gguf` | 1.81 GiB | the same in F32 |

The DSpark file holds the checkpoint's three `mtp.*` stages (128 routed experts each, 3 active) and the DSpark heads, converted from the 1214 checkpoint's own weights; it taps target layers 37, 38 and 39.
It leaves out the three stages' image routing biases, since the draft stages run on text only (DeepSeek's `model.py` gives them no image mask).
The `mmproj` holds the 32-layer vision encoder, the 3x3 patch merger, the projector and the image start, end and newline embeddings; the image routing biases are in the main files, because the language model's router uses them on image tokens.

### Engram tables

The two Engram tables are stored as **MXFP4**, as in the 1017 files:

| tensor | shard | type | shape |
|---|---|---|---|
| `blk.1.engram_embed.weight` | `00009` (48.6 GiB) | MXFP4 | 256 x 384006168 |
| `blk.14.engram_embed.weight` | `00011` (48.6 GiB) | MXFP4 | 256 x 384016682 |

The checkpoint stores them as FP8 E4M3 with an E8M0 scale per 32 values, so these two tables are the one place where the file is not the checkpoint's values or the Q8_0 form of them: on 256 sampled rows of each table the MXFP4 values differ from the checkpoint's by 12.0% (layer 1) and 11.9% (layer 14) RMS relative (measured).
The E8 files store the same two tables as Q8_0 (Two variants, below).
The other Engram tensors (`engram_k`, `engram_q` BF16, `engram_wkv` Q8_0) are in shards `00010` and `00012`.
The two tables are read at random during prompt processing; put shards `00009` and `00011` on the fastest storage you have.

## Two variants

The `-MXFP4-` and `-MXFP4-E8-` files differ only in the two Engram tables, which fill shards `00009` and `00011`.
The other ten shards are the same bytes under the other name, and the routed experts are the checkpoint's FP4 bit for bit in both.

| variant | Engram tables | difference from the checkpoint's FP8 values (RMS) | size |
|---|---|---:|---:|
| `-MXFP4-` | MXFP4 | 12.0% | 403.5 GB (375.8 GiB) |
| `-MXFP4-E8-` | Q8_0, as every other FP8 tensor in the file | 0.55% | 508.0 GB (473.1 GiB) |

What the tables do to the output, measured with DeepSeek's own `model.py` (1214, activation rounding off) on the 344-token tool-call prompt: each row runs it on the GGUF's weights with the Engram tables shown, against the same code on the checkpoint's own weights.

| Engram tables | top-1 agreement (of 344) | misses where the checkpoint's top-2 margin exceeds 0.1 | mean KL divergence from the checkpoint |
|---|---:|---:|---:|
| MXFP4 (the `-MXFP4-` files) | 320 | 22 | 0.064 |
| Q8_0 (the `-MXFP4-E8-` files) | 329 | 13 | 0.037 |
| the checkpoint's FP8 values (the limit for any table format, the rest of the file unchanged) | 329 | 11 | 0.024 |

The Q8_0 tables reach the limit's top-1 agreement and close about two thirds of the KL divergence gap between the MXFP4 tables and the limit (0.064 to 0.037, against 0.024).
They cost 104.5 GB more, and wherever the tables are held, in memory, on a device or read from the file, they take 194.6 GiB instead of 97.3 GiB.
Choose E8 for output closest to DeepSeek's weights if you have the room; choose MXFP4 for the smaller download.

## Running it with llmx

`llmx pull` takes a quant, and `:MXFP4` matches both the main model and the DSpark file, so name each file with `--file`:

```
llmx pull mxxm-t/DeepSeek-V4.1-Flash-1214-GGUF:MXFP4 --file DeepSeek-V4.1-Flash-1214-MXFP4-00001-of-00012.gguf --parallel 16
llmx pull mxxm-t/DeepSeek-V4.1-Flash-1214-GGUF:E8 --file DeepSeek-V4.1-Flash-1214-MXFP4-E8-00001-of-00012.gguf --parallel 16
llmx pull mxxm-t/DeepSeek-V4.1-Flash-1214-GGUF:MXFP4 --file DeepSeek-V4.1-Flash-1214-DSpark-MXFP4.gguf --parallel 16
llmx pull mxxm-t/DeepSeek-V4.1-Flash-1214-GGUF:F16 --file mmproj-DeepSeek-V4.1-Flash-1214-F16.gguf
llmx pull mxxm-t/DeepSeek-V4.1-Flash-1214-GGUF:F32 --file mmproj-DeepSeek-V4.1-Flash-1214-F32.gguf
```

The first line fetches the `-MXFP4-` files and the second the `-MXFP4-E8-` files (Two variants, above); take one of the two.
Naming the first shard downloads all twelve.
If you already have the `-MXFP4-` files, the E8 set needs only its shards `00009` and `00011` (`hf download mxxm-t/DeepSeek-V4.1-Flash-1214-GGUF DeepSeek-V4.1-Flash-1214-MXFP4-E8-00009-of-00012.gguf DeepSeek-V4.1-Flash-1214-MXFP4-E8-00011-of-00012.gguf`); link the other ten under their E8 names.
Each command prints the local path of the file it fetched.
A run over ten ROCm cards, reading the Engram tables from the file and drafting with DSpark:

```
llmx generate DeepSeek-V4.1-Flash-1214-MXFP4-00001-of-00012.gguf --file prompt.txt -n 256 \
  --device rocm:0,rocm:1,rocm:2,rocm:3,rocm:4,rocm:5,rocm:6,rocm:7,rocm:8,rocm:9 \
  --dtype int8 --lookup-storage file \
  --drafter DeepSeek-V4.1-Flash-1214-DSpark-MXFP4.gguf
```

Add `--chat --mmproj mmproj-DeepSeek-V4.1-Flash-1214-F16.gguf --image photo.jpg` for an image (the image is read into a chat prompt: Chat template, below), `--tensor-width 2` to run the cards as tensor pairs, and use `llmx serve` with the same flags and `--api-key-file` for an OpenAI-compatible server.

Speed on the 1214 files has not been measured yet; the architecture and tensor shapes are the 1017 files'.

**Chat template.** The files carry DeepSeek's own 1214 `chat_template.jinja`, byte for byte (17077 bytes).
llmx main at `72669f0f1` or later renders it: chat, DSML tool calls (several in one reply, whole and streamed), and control-token text in user and tool content read as plain text, as DeepSeek's `encoding.py` does.
llmx 0.3.0 loads the files but refuses this template under `--chat` (`the global 'dict' is not supported`); with 0.3.0, give a template it renders with `--chat-template-file`, or build llmx from main.
Raw prompts and token ids do not use the template.

**DFly2.** A second drafter, DFly2 ([AngelSlim/DS-V4.1-Flash-DFly2-B6](https://huggingface.co/AngelSlim/DS-V4.1-Flash-DFly2-B6)), is in [mxxm-t/DeepSeek-V4.1-Flash-DFly2-GGUF](https://huggingface.co/mxxm-t/DeepSeek-V4.1-Flash-DFly2-GGUF).
It was trained on the first V4.1-Flash release; the 1214 model's configuration is the same, but DFly2 has not been run against the 1214 files yet.

## Quantization

Routed experts are repacked from the checkpoint's own FP4 to MXFP4, a format change rather than a requantization.
FP8 block-scaled tensors are dequantized and stored Q8_0.
The Engram tables are MXFP4, or Q8_0 in the E8 files, quantized from the checkpoint's FP8 values (Two variants, above).
Norms, hyper-connection coefficients, the router bias and the image router bias stay F32; the router, markov and confidence weights stay BF16.
No weights were retrained, fine-tuned or otherwise altered.

## Checks

All figures below were measured on these files.

- **Layout.** Every tensor's name, type and shape equals the 1017 files': 1046 tensors in the main files, 78 in the DSpark file, 298 in each `mmproj`. The metadata differs only in the name, the version and the chat template.
- **Experts.** The routed experts are the checkpoint's FP4 values bit for bit (layer 0, experts 0, 1, 191 and 383, all three matrices).
- **FP8 to Q8_0.** The Q8_0 tensors differ from the checkpoint's FP8 values by 0.54% to 0.62% RMS (every FP8 tensor of layers 0, 20 and 39).
- **llmx against DeepSeek's code, op by op.** DeepSeek's own `model.py` (1214) was run on the GGUF's decoded weights with its activation rounding off, and every op of every block was run again on llmx's own inputs (llmx 0.3.0, CPU, `--dtype f32`) on a 344-token tool-call prompt. Each op's output equals llmx's to f32 rounding: median relative error 1e-11 to 6.5e-6 per op, at most 1.6e-3 at a few positions where an FP8 or FP4 code flips. The expert picks are equal everywhere except at 3 exact ties, and the output head gives the same top-1 token at 344 of 344 positions on the same final state (largest logit difference 2.7e-5).
- **Next-token agreement over whole prompts.** Run end to end, small differences in summation order are amplified by the model's own FP8 window, FP4 index keys and top-6 routing, so the two engines part at a few positions: DeepSeek's code against itself, with every embedding value moved by one f32 ulp, parts from itself in the same way, from the same layer (layer 2) on. Top-1 agreement at every position of four prompts:

| comparison | raw (6) | chat (14) | control text (27) | tool call (344) |
|---|---:|---:|---:|---:|
| llmx f32 against `model.py` on the GGUF's weights | 6 | 13, and 1 tie within 0.1 | 27 | 330, and 4 ties within 0.1; 10 misses, the reference's top-2 margin 0.125 to 1.139 |
| `model.py` on the checkpoint's weights against `model.py` on the GGUF's weights (the conversion's effect) | 6 | 13 | 25 | 320; largest logit difference 9.62 |
| llmx f32 against `model.py` on the checkpoint's weights at DeepSeek's own precision (FP8 activations) | 6 | 12 | 26 | 318 (92.4%); every miss is in llmx's top 6 |

  The conversion to Q8_0 and MXFP4 moves the logits about twice as much as llmx's arithmetic does.
- **E8 files.** Shards `00001` to `00008`, `00010` and `00012` have the same sha256 as the `-MXFP4-` shards of the same number; shards `00009` and `00011` differ from theirs only in the two tables' type (MXFP4 to Q8_0), every other header field equal. On 4098 sampled rows of each table the Q8_0 values differ from the checkpoint's FP8 values by 0.55% RMS. The tables were written with the ggml reference Q8_0 rounding (`x * (1/d)`), which on FP8 values differs by one code in about 29% of blocks from an `x / d` encoder such as `llmx quantize`; both are valid Q8_0 and decode the same way. llmx 0.3.0 and llmx main (`72669f0f1`) load the E8 set (CPU, `--dtype f32`). Against `model.py` on the checkpoint's own weights, llmx on the E8 files agrees at top-1 on 6 of 6, 13 of 14, 27 of 27 and 325 of 344 positions (raw, chat, control text, tool call), where llmx on the `-MXFP4-` files agrees on 6, 12, 25 and 321.

  <details><summary>sha256 of the E8 shards</summary>

  ```
  c1b14a1b0149f791ba1dc39777ca552a942acd5f4d8c1b2b9f4d92e6fb67b263  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00001-of-00012.gguf
  19c91fd38862d8673dd761a21974fad23ac30bdace54ee20497863c30c159828  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00002-of-00012.gguf
  30bcff6a1d2355526b3995c45f7338449324865c6d91c56d3cf408b8020b1247  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00003-of-00012.gguf
  e0c3b3da7b94fe43579bf4427ddad4cc4fc46435ff282dc0bb3540b61e91c83e  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00004-of-00012.gguf
  e35776da68da6fcf46184afbf040792efda1773043a1423e6e2489ee46141191  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00005-of-00012.gguf
  301dfdb6c4f84f98f310a030516088fcd0a478930546eb5c3efefa5b89d76ddb  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00006-of-00012.gguf
  70a1277f6a998700204fa6a054ffaeeb1fed4cb893035c0b430e5ca958f5ba82  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00007-of-00012.gguf
  dcac5df3b1750eb9f27b4bb69a589eef1de6dd08e74c786aa733a14e6225c324  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00008-of-00012.gguf
  4f08a0e3867e07a4a1f153123fc0298bc937ccbfefed6d7b6a28dfeccc284a55  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00009-of-00012.gguf
  2009561307ffb9c0790d2652e60e8c37cbbf07c1949fc090f860970f5604e0f0  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00010-of-00012.gguf
  f2fa9a088ade0cd20fd3bd33da529e2da3dd8fd3236d88d470bf5afbf52b3b21  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00011-of-00012.gguf
  2de6e32eca2790f0891e742607b2aab37e3783347a6d0515c777796ea8388ee0  DeepSeek-V4.1-Flash-1214-MXFP4-E8-00012-of-00012.gguf
  ```

  </details>


## License

MIT, inherited from the base model. A copy is included in this repository as `LICENSE`, as its terms require. Copyright (c) 2023 DeepSeek.

---

## Original model card

Reproduced from [deepseek-ai/DeepSeek-V4.1-Flash-1214](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214) at commit `1589ebaa`, unchanged except that its relative links now point to that repository.

# DeepSeek-V4.1-Flash-1214

<!-- markdownlint-disable first-line-h1 -->
<!-- markdownlint-disable html -->
<!-- markdownlint-disable no-duplicate-header -->

<div align="center">
  <img src="https://github.com/deepseek-ai/DeepSeek-V2/blob/main/figures/logo.svg?raw=true" width="60%" alt="DeepSeek-V4.1" />
</div>
<hr>
<div align="center" style="line-height: 1;">
  <a href="https://www.deepseek.com/" target="_blank" style="margin: 2px;">
    <img alt="Homepage" src="https://github.com/deepseek-ai/DeepSeek-V2/blob/main/figures/badge.svg?raw=true" style="display: inline-block; vertical-align: middle;"/>
  </a>
  <a href="https://chat.deepseek.com/" target="_blank" style="margin: 2px;">
    <img alt="Chat" src="https://img.shields.io/badge/🤖%20Chat-DeepSeek%20V4.1-536af5?color=536af5&logoColor=white" style="display: inline-block; vertical-align: middle;"/>
  </a>
</div>
<div align="center" style="line-height: 1;">
  <a href="https://huggingface.co/deepseek-ai" target="_blank" style="margin: 2px;">
    <img alt="Hugging Face" src="https://img.shields.io/badge/%F0%9F%A4%97%20Hugging%20Face-DeepSeek%20AI-ffc107?color=ffc107&logoColor=white" style="display: inline-block; vertical-align: middle;"/>
  </a>
  <a href="https://twitter.com/deepseek_ai" target="_blank" style="margin: 2px;">
    <img alt="Twitter Follow" src="https://img.shields.io/badge/Twitter-deepseek_ai-white?logo=x&logoColor=white" style="display: inline-block; vertical-align: middle;"/>
  </a>
</div>
<div align="center" style="line-height: 1;">
  <a href="https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214/blob/main/LICENSE" style="margin: 2px;">
    <img alt="License" src="https://img.shields.io/badge/License-MIT-f5de53?&color=f5de53" style="display: inline-block; vertical-align: middle;"/>
  </a>
</div>

## Introduction

**DeepSeek-V4.1-Flash-1214** is an upgraded release building on [**DeepSeek-V4.1-Flash**](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash) and [**DeepSeek-V4.1-Flash-1017**](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1017), systematically addressing key limitations from earlier versions. Across our benchmarks, DeepSeek-V4.1-Flash-1214 achieves overall performance on par with open-source models several times its size, though it still trails leading proprietary models.

<div align="center">

| Benchmark | DS-V4.1-Flash-1214 | DS-V4.1-Flash-1017 | Minimax M4 | Kimi K3.1 Pro | GPT 6.2 Sol | Claude Opus 5.5 |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| Terminal-Bench 4.1 | 61.1 | 39.2 | 56.6 | 68.2 | 61.5 | 66.4 |
| Terminal-Bench Science 0.1 | 46.5 | 11.3 | 42.9 | 38.1 | 67.1 | 63.3 |
| SWE-sweep | 13.1 | 4.9 | 3.9 | 2.9 | 11.6 | 10.1 |
| OSWorld V2.1 | 83.3<sup>*</sup> | 74.9<sup>*</sup> | 80.0 | 79.6 | 75.5<sup>*</sup> | 87.2<sup>*</sup> |
| THU-ResearchMath | 65.7 | 42.7 | 44.3 | 53.9 | 86.2 | 81.3 |

</div>

_Coding-agent benchmarks for DeepSeek-V4.1-Flash-1214 are evaluated using the Claude Code harness. On OSWorld V2.1, scores marked with <sup>*</sup> are evaluated on the official offline subset (82 tasks without internet access) to prevent models from retrieving answers online; unmarked scores are cited from their respective official reports. THU-ResearchMath is a private benchmark from Tsinghua University comprising 65 research-level mathematics problems._

Compared with DeepSeek-V4.1-Flash-1017, DeepSeek-V4.1-Flash-1214 keeps total output length comparable while using parallel tool calling to substantially reduce tool-call round trips and wait time, dramatically shortening end-to-end task completion time.

<div align="center">
  <img src="https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214/resolve/main/assets/dsv41_pareto.png" width="90%" alt="Performance vs. wall-clock time Pareto frontier on DeepSWE v1.1 and Terminal-Bench 4.1" />
</div>

*Substantial improvement in the performance–wall-clock time Pareto frontier on coding (DeepSWE v1.1) and long-horizon (Terminal-Bench 4.1) tasks.*

## Prompt Encoding

The [`encoding`](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214/blob/main/encoding/README.md) folder contains a self-contained Python reference implementation (`encoding.py`) with test cases for multi-turn conversations, tool calling, thinking mode, numeric reasoning effort, mid-conversation system messages, and interleaved image content. We also include a Jinja-format chat template ([`chat_template.jinja`](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214/blob/main/chat_template.jinja)) for reference only; in case of any discrepancy, the `encoding` implementation is authoritative.

For production use, we additionally release [deepseek-recipe](https://github.com/deepseek-ai/deepseek-recipe), a set of Rust libraries with Python bindings that provides the same prompt format as a maintained, protocol-aware toolkit. It converts Messages, Chat Completions, and Responses API requests into the Conversation format, encodes them into DeepSeek V4 and V4.1 prompts or token IDs, and parses model output back into complete or streamed responses — covering thinking, tool calls, images, and generation settings. Model inference, tool execution, and HTTP transport are left to the caller.

## Minimal Inference

Please refer to the [`inference`](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214/blob/main/inference/README.md) folder for instructions on weight conversion and running inference locally.

**Recommended sampling parameters:**

| Parameter | Value |
| :--- | :--- |
| `temperature` | 1.0 |
| `top_p` | 1.0 |
| `context_window` | 1M tokens |
| `max_tokens` | ≥ 256K |

## License

This repository and the model weights are licensed under the [MIT License](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214/blob/main/LICENSE).

## Citation

```bibtex
@misc{deepseekai2026deepseekv41flash,
      title={DeepSeek-V4.1-Flash: Pushing the Limits of KV Cache Compression},
      author={DeepSeek-AI},
      year={2026},
}
```

## Contact

If you have any questions, please raise an issue or contact us at [service@deepseek.com](mailto:service@deepseek.com).
