---
base_model: mistralai/NemoChonk-Nano-95B-A7B-Preview
base_model_relation: quantized
license: other
license_name: mistral-5-ecosystem-open-weight-license
license_link: https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview/blob/9cd610c3f4de49ebdaed5ca745acee74757713d6/LICENSE.md
pretty_name: NemoChonk-Nano-95B-A7B-MC-GGUF
tags:
- gguf
- ds4
- quantization
- mistral
- moe
---

# NemoChonk-Nano-95B-A7B-MC-GGUF

[danil-van](https://huggingface.co/danil-van) · [Google Scholar](https://scholar.google.com/citations?user=7sAgjtUAAAAJ&hl=en) · [GitHub](https://github.com/daanil-ivanov)

**Text generation with ds4** · Pick one GGUF. Fidelity retains the original expert weights. Mini saves 15.69 GiB. See the [paired test](#quality) for the trade-off.

> **Runtime** · These text GGUFs use the `mistral5` architecture from [ds4 PR #1421](https://github.com/antirez/ds4/pull/1421). I tested the CPU path at [this exact revision](https://github.com/devteapot/ds4/tree/0454c459cdbdb96d93840a2940fce86502085d61). Stock llama.cpp compatibility is unverified. Use the build below.

[Download](#choose-a-build) · [Run locally](#run-locally) · [Quality](#quality) · [How MC works](#how-mc-works) · [Related work](#related-work) · [Speed and memory](#speed-and-memory)

## Choose a build

[Mistral 5 Nano Preview](https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview/tree/9cd610c3f4de49ebdaed5ca745acee74757713d6) has 95.2B parameters and uses 6.7B per token. All builds use MC scale selection for dense Q8_0 blocks and retain selected tensors in F32.

| Build | File size | Top-1 agreement | Mean KLD ↓ | Routed experts |
|:---|---:|---:|---:|:---|
| [MC Fidelity](https://huggingface.co/danil-van/NemoChonk-Nano-95B-A7B-MC-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-MC-MXFP4-Q8_0.gguf) | 51.38 GiB | 98.40% | 0.002406 | Native MXFP4 |
| [MC Compact](https://huggingface.co/danil-van/NemoChonk-Nano-95B-A7B-MC-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-MC-MXFP4-Q2_K-Mix.gguf) | 45.44 GiB | 96.00% | 0.012789 | 42 MXFP4 + 14 Q2_K |
| [MC Light](https://huggingface.co/danil-van/NemoChonk-Nano-95B-A7B-MC-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-MC-MXFP4-Q2_K-Light.gguf) | 39.95 GiB | 90.40% | 0.040895 | 24 MXFP4 + 32 Q2_K |
| [MC Mini](https://huggingface.co/danil-van/NemoChonk-Nano-95B-A7B-MC-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-MC-MXFP4-Q2_K-Mini.gguf) | 35.69 GiB | 83.20% | 0.109309 | 10 MXFP4 + 46 Q2_K |

**Light and Mini v2** · Both keep their original file sizes. If you have an earlier copy, check [SHA-256](./SHA256SUMS) and download the updated file under the same name. [Previous revision](https://huggingface.co/danil-van/NemoChonk-Nano-95B-A7B-MC-GGUF/tree/6899640ae6a3acf99de1b1b4def7f3c988c56ed0) · [Paired results](#light-and-mini-v2)

**Which one should I use?** Start with Compact if you have room for the weights and runtime. It matched 120 of 125 reference tokens, compared with 123 for Fidelity. Light saves another 5.48 GiB over Compact and matched 113. Mini matched 104. Both smaller builds are experimental. The [paired checks](#light-and-mini-v2) show where each version lost or gained agreement.

Each download is a standalone file. Expert counts refer to projection tensors, each spanning 512 experts. Only Fidelity includes MTP tensors. I tested standard text decoding. Vision and speculative decoding are untested. File size excludes runtime memory and the KV cache.

## Run locally

On Linux with a C compiler, Make, Git and the Hugging Face CLI installed, run the following from a directory with room for the weights.

```bash
git init ds4
cd ds4
git fetch --depth 1 https://github.com/devteapot/ds4.git 0454c459cdbdb96d93840a2940fce86502085d61
git checkout --detach FETCH_HEAD
make -j8 cpu
# Compact
model=NemoChonk-Nano-95B-A7B-Preview-MC-MXFP4-Q2_K-Mix.gguf
# To switch builds, uncomment one assignment below.
# Fidelity
# model=NemoChonk-Nano-95B-A7B-Preview-MC-MXFP4-Q8_0.gguf
# Light
# model=NemoChonk-Nano-95B-A7B-Preview-MC-MXFP4-Q2_K-Light.gguf
# Mini
# model=NemoChonk-Nano-95B-A7B-Preview-MC-MXFP4-Q2_K-Mini.gguf
hf download danil-van/NemoChonk-Nano-95B-A7B-MC-GGUF "$model" --local-dir .
./ds4 --cpu -m "$model" --ctx 192 --temp 0 --nothink -n 12 --raw-prompt -p 'The capital of France is'
```

All four builds started their continuation with “Paris”. They also continued “Столица Италии — город” with “Рим”. The raw prompt flag is useful for completion tests. For chat, omit it and allow enough tokens for reasoning.

## Quality

The reference GGUF uses BF16 dense weights, original MXFP4 routed experts and F32 exceptions. I ran the reference and all builds through the same ds4 CPU backend with the same tokenizer. This measures the effect of replacing weights in ds4. Agreement with the official vLLM runtime has yet to be measured.

Top-1 measures how often the build and reference selected the same token. Mean KLD averages KL(reference ∥ build) in nats over 125 positions using the full 262,144-token vocabulary. Four short inputs give a distribution check. Task accuracy, generalization and long-context quality remain open questions.

| Input | Fidelity | Compact | Light | Mini |
|:---|---:|---:|---:|---:|
| English | 28/29 · 0.001314 | 28/29 · 0.013137 | 26/29 · 0.039141 | 24/29 · 0.090252 |
| Russian | 31/31 · 0.000507 | 29/31 · 0.008185 | 25/31 · 0.031615 | 24/31 · 0.088665 |
| Python | 31/31 · 0.000716 | 31/31 · 0.007240 | 29/31 · 0.028909 | 26/31 · 0.110329 |
| JSON | 33/34 · 0.006609 | 32/34 · 0.021749 | 33/34 · 0.061782 | 30/34 · 0.143456 |
| **Total** | **123/125 · 0.002406** | **120/125 · 0.012789** | **113/125 · 0.040895** | **104/125 · 0.109309** |

Each cell gives Top-1 matches / positions · mean KLD. Prompts and scores are available for [Fidelity](./holdout-fidelity.json) · [Compact](./holdout-compact.json) · [Light](./holdout-light.json) · [Mini](./holdout-mini.json).

<details>
<summary>Additional 62-position check</summary>

This separate check used four shorter inputs. [Fidelity](./metrics.json) matched 61/62 positions (98.39%, mean KLD 0.002029). [Compact](./metrics-compact.json) matched 60/62 (96.77%, mean KLD 0.014267).
[Light](./metrics-light.json) matched 55/62 (88.71%, mean KLD 0.052673). [Mini](./metrics-mini.json) matched 50/62 (80.65%, mean KLD 0.147372).

</details>

## Light and Mini v2

I changed how I assign precision across routed projections and fit the Q2_K parameters with a least-squares objective. The dense weights, expert tensor counts by format and total byte counts stayed the same. Both changes were tested together, so this comparison cannot isolate their individual effects.

The first two checks reuse the original test prompts. I also ran the original and updated files on eight [new inputs and scores](./fresh.json) covering prose, code, arithmetic and structured data in several languages. I fixed those inputs before evaluating the new files. Each cell gives Top-1 matches / positions · mean KLD in nats.

| Input set | Light v1 | Light v2 | Mini v1 | Mini v2 |
|:---|---:|---:|---:|---:|
| Original · 125 | 108/125 · 0.055567 | 113/125 · 0.040895 | 104/125 · 0.135538 | 104/125 · 0.109309 |
| Additional · 62 | 57/62 · 0.054415 | 55/62 · 0.052673 | 48/62 · 0.168985 | 50/62 · 0.147372 |
| New · 198 | 167/198 · 0.054686 | 179/198 · 0.047785 | 161/198 · 0.182143 | 162/198 · 0.132919 |

Mean KLD decreased for Light on 5/8 and for Mini on 8/8 new prompts. The table averages across tokens, so longer inputs contribute more. Light lost two Top-1 matches on the additional check. Mini retained the same Top-1 count on the original test.

## How MC works

MC stands for Monte Carlo. I use sampling offline in two places. Once the file is built, ds4 reads ordinary GGUF tensor types. Running it requires no MC plug-in or sampling loop in the weight decoder.

**Dense weights.** I sample candidate scales for a block, reconstruct its weights and keep a change only if it reduces squared error. The result uses Q8_0 with selected F32 exceptions.

**Expert weights.** For the smaller files I use calibration traces to estimate how much each expert projection changes when stored in Q2_K. I simulate different mixtures of English, Russian, Python and JSON, then use typical and high-error cases to choose which tensors to compress for a given file size. The remaining experts keep native MXFP4. The calibration sample covers just 49 tokens, separate from the test prompts.

**Control.** The dense reconstruction error fell by 13.24% at the same byte count. On the short output test, [standard ds4 Q8_0](./holdout-standard.json) with native MXFP4 experts was closer to the reference (124/125, mean KLD 0.001461) than Fidelity (123/125, mean KLD 0.002406). The weight-level improvement did not carry over to this test.

My MC search and allocation implementation is private. The [build summary](./build.json), [format counts](./allocation.json), evaluation prompts and metrics are public. The source model and third-party tools retain their own licenses.

## Related work

- [Monte Carlo Quantization, Mordido et al. (2019)](https://arxiv.org/abs/1905.12253) uses importance sampling to produce quantized weights and activations. Here the random draws guide scale search and precision allocation.
- [QuIP, Chee et al. (2023)](https://arxiv.org/abs/2307.13304) combines randomized orthogonal transforms with adaptive rounding. This release keeps the original weight basis.
- [MoEQuant, Chen et al. (2025)](https://proceedings.mlr.press/v267/chen25aa.html) studies expert-balanced calibration and routing affinity. A shared concern is how calibration data represents the experts seen at inference.

These are related approaches. The MC builds use my own selection procedure.

## Speed and memory

Allow additional memory for the runtime, context and KV cache. I ran the short CPU tests on a rented Linux host with `--ctx 128` for logits and `--ctx 192` for generation. GPU throughput, peak memory and the full source context length remain unverified.

## Source and license

**Source weights** · 2026 - Mistral · [Mistral 5 Ecosystem Open-Weight License](./LICENSE.md). See section 2 for commercial licensing conditions.

**Quantization** · MonteCarlo (MC) by [danil-van](https://huggingface.co/danil-van) · [SHA-256](./SHA256SUMS)
