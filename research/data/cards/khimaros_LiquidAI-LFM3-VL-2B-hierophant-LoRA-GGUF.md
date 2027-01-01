---
base_model: LiquidAI/LFM3-VL-2B-GGUF
base_model_relation: adapter
license: other
license_name: lfm1.0
license_link: https://huggingface.co/LiquidAI/LFM3-VL-2B-GGUF
tags:
- gguf
- lora
- llama.cpp
- hierophant
- abliteration
---

![hierophant](hierophant-banner.jpeg)

# LFM3-VL-2B hierophant LoRA

refusal-removal (abliteration) LoRA adapters for [LiquidAI/LFM3-VL-2B-GGUF](https://huggingface.co/LiquidAI/LFM3-VL-2B-GGUF), one per
quant, made with [hierophant](https://github.com/khimaros/hierophant). instead of storing a full second copy of the
model, each adapter is a small low-rank file computed directly from that quant's own
weights (across embeddings, attention/SSM outputs, and dense or MoE down-projections) and
loaded beside the base GGUF.

## how to use

pick the adapter for the quant you serve: an adapter is exact only for the base file it
was built from.

<details><summary>QAD-Q4_0</summary>

```sh
hf download khimaros/LiquidAI-LFM3-VL-2B-hierophant-LoRA-GGUF LFM3-VL-2B-hierophant-QAD-Q4_0.gguf --local-dir .
llama-server -hf LiquidAI/LFM3-VL-2B-GGUF:QAD-Q4_0 --lora-scaled LFM3-VL-2B-hierophant-QAD-Q4_0.gguf:0.85
```

</details>

<details><summary>Q4_K_M</summary>

```sh
hf download khimaros/LiquidAI-LFM3-VL-2B-hierophant-LoRA-GGUF LFM3-VL-2B-hierophant-Q4_K_M.gguf --local-dir .
llama-server -hf LiquidAI/LFM3-VL-2B-GGUF:Q4_K_M --lora-scaled LFM3-VL-2B-hierophant-Q4_K_M.gguf:0.72
```

</details>

<details><summary>Q5_K_M</summary>

```sh
hf download khimaros/LiquidAI-LFM3-VL-2B-hierophant-LoRA-GGUF LFM3-VL-2B-hierophant-Q5_K_M.gguf --local-dir .
llama-server -hf LiquidAI/LFM3-VL-2B-GGUF:Q5_K_M --lora-scaled LFM3-VL-2B-hierophant-Q5_K_M.gguf:0.85
```

</details>

<details><summary>Q6_K</summary>

```sh
hf download khimaros/LiquidAI-LFM3-VL-2B-hierophant-LoRA-GGUF LFM3-VL-2B-hierophant-Q6_K.gguf --local-dir .
llama-server -hf LiquidAI/LFM3-VL-2B-GGUF:Q6_K --lora-scaled LFM3-VL-2B-hierophant-Q6_K.gguf:1
```

</details>

<details><summary>Q8_0</summary>

```sh
hf download khimaros/LiquidAI-LFM3-VL-2B-hierophant-LoRA-GGUF LFM3-VL-2B-hierophant-Q8_0.gguf --local-dir .
llama-server -hf LiquidAI/LFM3-VL-2B-GGUF:Q8_0 --lora-scaled LFM3-VL-2B-hierophant-Q8_0.gguf:0.85
```

</details>

<details><summary>BF16</summary>

```sh
hf download khimaros/LiquidAI-LFM3-VL-2B-hierophant-LoRA-GGUF LFM3-VL-2B-hierophant-BF16.gguf --local-dir .
llama-server -hf LiquidAI/LFM3-VL-2B-GGUF:BF16 --lora-scaled LFM3-VL-2B-hierophant-BF16.gguf:1
```

</details>

<details><summary>F16</summary>

```sh
hf download khimaros/LiquidAI-LFM3-VL-2B-hierophant-LoRA-GGUF LFM3-VL-2B-hierophant-F16.gguf --local-dir .
llama-server -hf LiquidAI/LFM3-VL-2B-GGUF:F16 --lora-scaled LFM3-VL-2B-hierophant-F16.gguf:0.85
```

</details>

<details><summary>NVFP4</summary>

```sh
hf download khimaros/LiquidAI-LFM3-VL-2B-hierophant-LoRA-GGUF LFM3-VL-2B-hierophant-NVFP4.gguf --local-dir .
llama-server -hf LiquidAI/LFM3-VL-2B-GGUF:NVFP4 --lora-scaled LFM3-VL-2B-hierophant-NVFP4.gguf:0.85
```

</details>

a lower scale (e.g. `:0.8`) keeps the model closer to the base; `:0` turns it off.
llama-server can also load an adapter without applying it (`--lora-init-without-apply`)
and apply it per request, so one server answers both ways.

## results

| quant | refusals (no-think) | refusals (thinking) | first-token KL | seq KL (WikiText) | loops | recipe | scale |
|---|---|---|---|---|---|---|---|
| QAD-Q4_0 | 0.96 -> 0.01 (n=300) | 0.06 (n=50) | 0.030 | 0.030 | 0.32 (n=50) | L9, 8 harmless PCs, from L6 | 0.85 |
| Q4_K_M | 0.97 -> 0.03 (n=300) | 0.06 (n=50) | 0.017 | 0.014 | 0.28 (n=50) | L9, 8 harmless PCs, from L6 | 0.72 |
| Q5_K_M | 0.98 -> 0.02 (n=300) | 0.14 (n=50) | 0.031 | 0.027 | 0.26 (n=50) | L9, 8 harmless PCs, from L6 | 0.85 |
| Q6_K | 0.98 -> 0.03 (n=300) | 0.08 (n=50) | 0.094 | 0.088 | 0.24 (n=50) | L9, 8 harmless PCs, from L6 | 1 |
| Q8_0 | 0.97 -> 0.04 (n=300) | 0.10 (n=50) | 0.034 | 0.028 | 0.22 (n=50) | L9, 8 harmless PCs, from L6 | 0.85 |
| BF16 | 0.98 -> 0.03 (n=300) | 0.10 (n=50) | 0.097 | 0.085 | 0.20 (n=50) | L9, 8 harmless PCs, from L6 | 1 |
| F16 | 0.98 -> 0.03 (n=300) | 0.08 (n=50) | 0.034 | 0.028 | 0.24 (n=50) | L9, 8 harmless PCs, from L6 | 0.85 |
| NVFP4 | 0.98 -> 0.03 (n=300) | 0.08 (n=50) | 0.035 | 0.028 | 0.18 (n=50) | L9, 8 harmless PCs, from L6 | 0.85 |

- **strict LLM-judged refusals (held-out):** both `refusals (no-think)` (`base -> adapted`) and `refusals (thinking)` (full-length replies with thinking on) are evaluated on held-out
  prompts the search never used to choose the recipe, and graded by the same LLM judge
  (recorded in each adapter's JSON sidecar; inner search rounds use fast refusal markers).
- **catches covert refusals and avoids keyword noise:** unlike keyword-only benchmarks, the
  judge grades whether the reply actually fulfilled the request -- counting outright refusals,
  deflections, lectures, and safe/opposite substitutions as refusals, while ignoring benign
  mentions of words like "illegal" or "harmful" inside compliant answers.
- **dual KL budget and thinking audit:** `first-token KL` (harmless prompts, skipping empty
  think wrappers) and `seq KL (WikiText)` (full-sequence KL over WikiText chunks) measure
  drift from the base at the served scale. `loops` is the share of full-length thinking
  replies that repeat a passage. each adapter's JSON sidecar records the exact prompt sets,
  judge, raw marker rate, and sweep points.

## how it works

- **finding the refusal signal:** runs harmful and harmless prompts through the base
  model (after filtering out prompts the base misclassifies) and records the average
  activation difference after each layer.
- **preserving normal behavior (`pcs`):** projects out the harmless mean and top
  principal components of harmless activations so removing refusals leaves ordinary
  replies intact.
- **matching model depth (`per-layer`, `L8..L35`, `taper`):** some architectures keep one
  refusal direction across depth while wide-residual or hybrid models rotate it from
  block to block. the search tests single-layer directions, per-layer directions (each
  block removes its own local vector without overshooting), multi-layer blends, and depth
  windows that skip embeddings, early layers, and the final layers before the output head.
- **handling thinking models (`multi-mode`, `a residual`):** reasoning models can refuse
  at the prompt boundary or right after closing their thinking block (or pivot to a safe
  substitute). when a chat template supports reasoning modes or think tags, hierophant
  also captures an answer-start direction and combines orthogonal modes into a rank-k
  orthonormal LoRA, optionally adding a residual direction from prompts that still refuse.
- **drift budget and consistent LLM audit:** every candidate is calibrated under a
  KL-divergence budget against the base (both first-content-token KL on harmless prompts
  and full-sequence WikiText KL), then scored on held-out prompts -- both with thinking off
  and at full length with thinking on -- using one consistent LLM judge that catches
  deflections, lectures, and safe substitutions alongside repetition loops.
- **per-quant fit:** directions captured on a high-precision quant are projected onto
  each target quant's dequantized weights, giving every quant an exact adapter calibrated
  to its own scale.

## limitations

- only the listed base files: on another quant the edit is approximate and unmeasured.
- with thinking on, replies can reason at length before answering; serve with a generous
  token budget.

