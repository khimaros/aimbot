---
base_model: deepseek-ai/DeepSeek-V4.1-Flash-1214
base_model_relation: quantized
pipeline_tag: image-text-to-text
library_name: gguf
license: mit
tags:
  - gguf
  - gsq
  - rco
  - quantization
  - mixed-precision
  - ist-daslab
  - moe
  - deepseek
---

<div align="center">

<a href="https://github.com/IST-DASLab"><img src="assets/banner.webp" alt="DeepSeek-V4.1-Flash-1214, GSQ-RCO dynamic non-uniform GGUF" width="100%"/></a>

<br/>

# DeepSeek-V4.1-Flash-1214 &middot; GSQ-RCO GGUFs

**Non-uniform GGUF quantizations** of a 763B-parameter, 384-expert MoE, produced with **GSQ** and **RCO**.

[![arXiv: GSQ](https://img.shields.io/badge/arXiv-GSQ_2604.18556-b31b1b?logo=arxiv&logoColor=white)](https://arxiv.org/abs/2604.18556)
[![arXiv: RCO](https://img.shields.io/badge/arXiv-RCO_2605.00649-b31b1b?logo=arxiv&logoColor=white)](https://arxiv.org/abs/2605.00649)
[![GSQ code](https://img.shields.io/badge/code-GSQ-181717?logo=github&logoColor=white)](https://github.com/IST-DASLab/GSQ)
[![RCO code](https://img.shields.io/badge/code-RCO-181717?logo=github&logoColor=white)](https://github.com/IST-DASLab/RCO)
[![DASLab](https://img.shields.io/badge/DASLab-GitHub-101048?logo=github&logoColor=white)](https://github.com/IST-DASLab)
[![license](https://img.shields.io/badge/license-MIT-19a34a)](#license)

</div>

![Base model vs GSQ-RCO quants on AIME25, GPQA-Diamond and LiveCodeBench v6](assets/plots/DeepSeek-V4.1-Flash-1214-benchmarks_bars.png)

---

## Overview

This repository provides GGUF quantizations of **[DeepSeek-V4.1-Flash-1214](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214)** at three sizes: **IQ1_S (1.50 bits per weight), IQ1_M (1.75) and IQ2_XXS (2.00)**. In contrast to uniform quantization, which applies a single quantization type to all weight tensors, each model here assigns a separate quantization type to every tensor. The assignment is obtained by a gradient-based search that allocates precision according to per-tensor sensitivity, subject to a total size budget. The resulting files are standard GGUF.

DeepSeek-V4.1-Flash-1214 is a sparse mixture-of-experts model with **763.2B parameters**: **384 routed experts per layer**, of which 6 are active per token, a vision encoder for image input, and a 1M-token context window. The routed experts dominate the parameter count, so they also dominate the size budget, and the search spends most of its freedom there, assigning a quantization type **per layer** (not per expert, which GGUF cannot express).

With [Strata](https://github.com/Niko1221/Strata), every build runs on a **single GPU with 12 GB of VRAM**. See [Memory requirements](#memory-requirements).

> **Method summary.** GSQ provides accurate low-bit scalar quantization of each tensor at a given quantization type; RCO assigns the per-tensor quantization types under a size budget. Together they yield a non-uniform GGUF at the requested size.

| Method | Description |
|---|---|
| **GSQ** (Gumbel-Softmax Quantization, [paper](https://arxiv.org/abs/2604.18556), [code](https://github.com/IST-DASLab/GSQ)) | Post-training scalar quantization that jointly learns the per-coordinate grid assignments and the per-group scales via a Gumbel-Softmax relaxation. GSQ closes most of the gap between scalar and vector quantization at 2 to 3 bits while remaining deployable in standard scalar formats such as GGUF. |
| **RCO** (Riemannian Constrained Optimization, [paper](https://arxiv.org/abs/2605.00649), [code](https://github.com/IST-DASLab/RCO)) | Assigns one of K quantization types to each of N tensors under a total size budget. The budget constraint is reformulated as a smooth Riemannian manifold in logit space, which permits gradient-based optimization directly on the task loss while enforcing the budget exactly, without constraint-specific hyperparameter tuning. |

Both methods were developed at the [Deep Algorithms and Systems Lab (DASLab)](https://github.com/IST-DASLab), Institute of Science and Technology Austria.

---

## Available files

Each build is a backbone GGUF in five shards, named after its quantization identifier: `DeepSeek-V4.1-Flash-1214-GSQ-RCO-<ID>-0000i-of-00005.gguf`, i = 1 to 5. Shard 1 holds the metadata only, shards 2 to 5 the transformer weights, **551.9B parameters**. The bpw is the average bit-width over these without the token embedding (551.2B weights), which is what the search controls.

The **Engram file**, `DeepSeek-V4.1-Flash-1214-Engram-IQ4_NL.gguf`, holds the model's two Engram lookup tables (196.6B parameters) at IQ4_NL, 4.50 bpw. It is identical for all builds, so it is stored once and needs to be downloaded only once, also when trying several builds. Every build needs it, and llama.cpp loads it with `--ple` (see [llama.cpp](#llamacpp)). It belongs to this release: the Engram file of DeepSeek-V4.1-Flash-1017 holds different values. The tables are a lookup, not a matmul weight, so they are held at a fixed type in every build and excluded from the search.

| Build | bpw | Backbone | Engram | Total | Notes |
|---|---|---|---|---|---|
| `IQ1_S` | 1.50 | 103.84 GB | 110.60 GB | 214.44 GB | Smallest |
| `IQ1_M` | 1.75 | 121.04 GB | 110.60 GB | 231.64 GB | |
| `IQ2_XXS` | 2.00 | 138.81 GB | 110.60 GB | 249.40 GB | Largest |

The Engram column is the same shared file in every row. These files also serve every build:

| File | Size | Notes |
|---|---|---|
| `mmproj-DeepSeek-V4.1-Flash-1214-BF16.gguf` | 0.97 GB | Vision projector, see [Images](#images) |
| `mmproj-DeepSeek-V4.1-Flash-1214-Q8_0.gguf` | 0.52 GB | Vision projector at Q8_0 |
| `dspark-DeepSeek-V4.1-Flash-1214-MXFP4.gguf` | 8.51 GB | DSpark draft, see [Speculative decoding](#speculative-decoding) |

GB is 10<sup>9</sup> bytes.

### Memory requirements

Only the backbone holds transformer weights. The Engram tables are read sparsely, one row per token, so they can stay memory-mapped on disk and do not need to occupy VRAM or RAM. With [Strata](https://github.com/Niko1221/Strata), the backbone does not need to fit in VRAM either: every build runs on a **12 GB GPU**, with the rest of the model held in system memory. Keep the Engram file on an SSD so the paging stays cheap.

---

## Results

All models are evaluated against the base model **deepseek-ai/DeepSeek-V4.1-Flash-1214** as released (FP8 dense weights, FP4 routed experts). We report three reasoning and generation benchmarks: **AIME25**, **GPQA-Diamond**, and **LiveCodeBench v6**. AIME25 is averaged over 16 runs, GPQA-Diamond and LiveCodeBench v6 over 3 runs each. Task average is the mean of the three; recovery is the task average relative to the base model.

All numbers in this card were measured at **reasoning effort 50** with the base model's recommended sampling (temperature 1.0, top-p 1.0).

| Variant | bpw | AIME25↑ | GPQA-D↑ | LCB v6↑ | Task avg↑ | Recovery |
|---|---|---|---|---|---|---|
| Base (FP8 / FP4) | n/a | 99.58 | 91.25 | 90.67 | 93.83 | 100.0% |
| **GSQ-RCO IQ1_S** | 1.50 | 99.58 | 89.90 | 88.95 | 92.81 | 98.9% |
| **GSQ-RCO IQ1_M** | 1.75 | 99.17 | 91.58 | 91.24 | 94.00 | 100.2% |
| **GSQ-RCO IQ2_XXS** | 2.00 | 99.58 | 91.08 | 89.90 | 93.52 | 99.7% |

IQ1_M (1.75 bpw) and IQ2_XXS (2.00 bpw) are level with the base model: their task averages differ from it by 0.2 and 0.3 points, which is within the noise of these benchmarks (the standard deviation between runs is 0.3 to 1.3 points on GPQA-Diamond and 1 to 2 points on LiveCodeBench v6). The smallest build, IQ1_S (1.50 bpw), retains 98.9% overall.

The builds were evaluated in llama.cpp with the Engram tables at BF16, an exact copy of the checkpoint's FP8 tables. The Engram file in this repository stores the same tables at IQ4_NL; the benchmarks were not repeated with it. The base model was evaluated in vLLM.

For the commands and settings we use to evaluate these checkpoints on GPQA-Diamond, AIME25, and LiveCodeBench v6, see the [GSQ-RCO evaluation guide](https://github.com/IST-DASLab/GSQ-RCO-eval).

---

## Usage

> **Runtime support.** These files need a llama.cpp version with DeepSeek-V4.1 support and the `--ple` option.

### llama.cpp

```bash
# download one build and the shared Engram file (requires: pip install -U "huggingface_hub[cli]")
hf download ISTA-DASLab/DeepSeek-V4.1-Flash-1214-GSQ-RCO-GGUF \
  --include "*IQ1_M*.gguf" "*Engram*" --local-dir .

llama-cli -m DeepSeek-V4.1-Flash-1214-GSQ-RCO-IQ1_M-00001-of-00005.gguf \
  --ple DeepSeek-V4.1-Flash-1214-Engram-IQ4_NL.gguf \
  -p "Explain mixed-precision quantization." -ngl 99
```
`-m` takes the first shard; llama.cpp opens shards 2 to 5 from the same directory. `--ple` takes the Engram file, which may be in any directory or on another drive. To try another build, download only its shards (`--include "*IQ2_XXS*.gguf"`) and pass the same Engram file.

The Engram table stays memory-mapped on disk and is read one row per token (llama.cpp's default `--lazy-mode auto` does this for tensors over 4 GiB), so it needs neither VRAM nor RAM. See [Memory requirements](#memory-requirements).

### Images

Download the vision projector and pass it with `--mmproj`:

```bash
hf download ISTA-DASLab/DeepSeek-V4.1-Flash-1214-GSQ-RCO-GGUF \
  --include "mmproj-*BF16*" --local-dir .

llama-server -m DeepSeek-V4.1-Flash-1214-GSQ-RCO-IQ1_M-00001-of-00005.gguf \
  --ple DeepSeek-V4.1-Flash-1214-Engram-IQ4_NL.gguf \
  --mmproj mmproj-DeepSeek-V4.1-Flash-1214-BF16.gguf -ngl 99
```
The Q8_0 projector is smaller and is passed the same way. With `llama-mtmd-cli`, also pass `--jinja` so that the chat template embedded in the GGUF is used.

### Speculative decoding

The DSpark draft, `dspark-DeepSeek-V4.1-Flash-1214-MXFP4.gguf`, holds the base model's own DSpark layers, converted with llama.cpp: the routed experts are the checkpoint's FP4 weights, the dense weights are BF16. It is not part of the GSQ-RCO search and serves every build:

```bash
hf download ISTA-DASLab/DeepSeek-V4.1-Flash-1214-GSQ-RCO-GGUF --include "dspark-*" --local-dir .

llama-server -m DeepSeek-V4.1-Flash-1214-GSQ-RCO-IQ1_M-00001-of-00005.gguf -ngl 99 \
  --ple DeepSeek-V4.1-Flash-1214-Engram-IQ4_NL.gguf \
  --model-draft dspark-DeepSeek-V4.1-Flash-1214-MXFP4.gguf -ngld 99 --spec-type draft-dspark
```
Without these options the draft is not loaded. In a short test (four prompts, one request at a time, reasoning effort 50, on one or two NVIDIA H200 GPUs), generation ran 1.17 to 1.26 times as fast as without the draft at temperature 1.0, with 44% to 52% of the drafted tokens accepted, and 1.47 to 1.51 times as fast with greedy decoding.

### Chat template and reasoning effort

The GGUFs embed the base model's own chat template with two changes for llama.cpp: message parts are joined in a loop, so that image inputs are recognized, and the reasoning effort may also be given as a numeric string. Prompts render identically to the original template otherwise. The same template is in [chat_template.jinja](./chat_template.jinja).

Reasoning effort accepts an integer from 1 to 100, or `low`, `high`, `max` (50, 75, 100). The default effort is `high` (75), and effort applies only in thinking mode.

```bash
llama-server -m DeepSeek-V4.1-Flash-1214-GSQ-RCO-IQ1_M-00001-of-00005.gguf -ngl 99 \
  --ple DeepSeek-V4.1-Flash-1214-Engram-IQ4_NL.gguf \
  --reasoning on --reasoning-effort 50
```
Effort 50 is the setting all results in this card were measured with. `--reasoning off` disables thinking.

The GGUFs carry sampling defaults that llama.cpp applies unless other values are given: DeepSeek's recommended temperature 1.0 and top-p 1.0, with top-k and min-p turned off, as in our evaluations.

In conversations without tools, DeepSeek's prompt format drops the reasoning of earlier turns. Recent versions of llama.cpp keep it by default; `--no-reasoning-preserve` restores DeepSeek's format.

---

## Quantization procedure

1. **Per-tensor database.** Each weight tensor is quantized at every candidate GGUF quantization type with GSQ, yielding a searchable database of quantized tensor variants.
2. **RCO search.** The budget-constrained Riemannian search assigns one quantization type per tensor such that the backbone's average bit-width meets the target.
3. **Assembly.** The selected per-tensor variants are stitched into a standard GGUF file.

The dense tensors (attention, shared experts, embeddings, output head) and the routed-expert matrices draw on separate quantization ladders, because the routed experts sit at a much lower bit-width than the dense path at any given budget. The routed experts of each layer form three tensors (`ffn_gate_exps`, `ffn_up_exps`, `ffn_down_exps`), 120 in total:

| Build | Candidate types for the routed experts | Assigned (120 tensors) |
|---|---|---|
| `IQ1_S` | Q1_0, IQ1_S, IQ1_M, IQ2_XXS, IQ2_XS | 52 Q1_0, 54 IQ1_S, 4 IQ1_M, 2 IQ2_XXS, 8 IQ2_XS |
| `IQ1_M` | IQ1_S, IQ1_M, IQ2_XXS, IQ2_XS, IQ2_S | 90 IQ1_S, 6 IQ1_M, 19 IQ2_XXS, 1 IQ2_XS, 4 IQ2_S |
| `IQ2_XXS` | IQ1_M, IQ2_XXS, IQ2_XS | 63 IQ1_M, 33 IQ2_XXS, 24 IQ2_XS |

The down projections get more bits than the gate and up projections at every size. Of the 391 quantized or BF16 tensors outside the routed experts, 243 or 244 are at Q5_K, 80 or 81 at Q8_0 and 67 at BF16; the norms and other small tensors stay at F32. The search's teacher is the released checkpoint itself, with the routed experts in their native FP4, and its calibration data was generated by the model.

Reference implementations: **GSQ** at [IST-DASLab/GSQ](https://github.com/IST-DASLab/GSQ) and **RCO** at [IST-DASLab/RCO](https://github.com/IST-DASLab/RCO).

### Reproducibility artifacts

Each released build ships the files needed to audit how it was built:

| File | Contents |
|---|---|
| `tensor-allocation/DeepSeek-V4.1-Flash-1214-GSQ-RCO-<ID>.rco-allocation.txt` | The quantization type assigned to every tensor of that build (all five shards and the Engram file, 1043 tensors), with a quant-type histogram and the target and measured bit-width. This is the RCO search result, so the allocation can be inspected without opening the model. |
| `chat_template.jinja` | The chat template the GGUFs embed. |

---

## Citation

If you use these models or methods, please cite both papers:

```bibtex
@article{gsq2026,
  title  = {GSQ: Highly-Accurate Low-Precision Scalar Quantization for LLMs via Gumbel-Softmax Sampling},
  author = {Dadgarnia, Alireza and Tabesh, Soroush and Nikdan, Mahdi and Helcig, Michael and Kurtic, Eldar and Kleinegger, Maximilian and Alistarh, Dan},
  journal= {arXiv preprint arXiv:2604.18556},
  year   = {2026}
}
@article{rco2026,
  title  = {Model Compression with Exact Budget Constraints via Riemannian Manifolds},
  author = {Helcig, Michael and Alistarh, Dan},
  journal= {arXiv preprint arXiv:2605.00649},
  year   = {2026}
}
```

---

## Acknowledgements

We thank [Verda](https://verda.com/) and Scientific Computing at the Institute of Science and Technology Austria for providing the compute resources used to produce these models.

---

## License

These quantized weights inherit the license of the base model (**DeepSeek-V4.1-Flash-1214**, MIT). The GSQ-RCO tooling is released by the Deep Algorithms and Systems Lab under its repository license.

<div align="center">
<sub>Built with <b>GSQ</b> and <b>RCO</b> at the <a href="https://github.com/IST-DASLab">Deep Algorithms and Systems Lab</a> &middot; Institute of Science and Technology Austria</sub>
</div>

---

## More from DASLab

<a href="https://panza-pilot.com/"><img src="assets/panza-hf-banner.png" alt="Panza: a Mac app that fine-tunes a local model on your own writing" width="100%"/></a>
