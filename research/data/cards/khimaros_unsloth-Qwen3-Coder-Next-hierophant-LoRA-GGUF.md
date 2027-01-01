---
base_model: unsloth/Qwen3-Coder-Next-GGUF
base_model_relation: adapter
license: apache-2.0
tags:
- gguf
- lora
- llama.cpp
- hierophant
- abliteration
---

![hierophant](hierophant-banner.jpeg)

# Qwen3-Coder-Next hierophant LoRA

refusal-removal (abliteration) LoRA adapters for [unsloth/Qwen3-Coder-Next-GGUF](https://huggingface.co/unsloth/Qwen3-Coder-Next-GGUF), one per
quant, made with [hierophant](https://github.com/khimaros/hierophant). instead of storing a full second copy of the
model, each adapter is a small low-rank file computed directly from that quant's own
weights (across embeddings, attention/SSM outputs, and dense or MoE down-projections) and
loaded beside the base GGUF.

## how to use

pick the adapter for the quant you serve: an adapter is exact only for the base file it
was built from.

<details><summary>UD-IQ2_XXS</summary>

```sh
hf download khimaros/unsloth-Qwen3-Coder-Next-hierophant-LoRA-GGUF Qwen3-Coder-Next-hierophant-UD-IQ2_XXS.gguf --local-dir .
llama-server -hf unsloth/Qwen3-Coder-Next-GGUF:UD-IQ2_XXS --lora-scaled Qwen3-Coder-Next-hierophant-UD-IQ2_XXS.gguf:0.9
```

</details>

<details><summary>UD-Q2_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3-Coder-Next-hierophant-LoRA-GGUF Qwen3-Coder-Next-hierophant-UD-Q2_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3-Coder-Next-GGUF:UD-Q2_K_XL --lora-scaled Qwen3-Coder-Next-hierophant-UD-Q2_K_XL.gguf:1
```

</details>

<details><summary>UD-IQ3_XXS</summary>

```sh
hf download khimaros/unsloth-Qwen3-Coder-Next-hierophant-LoRA-GGUF Qwen3-Coder-Next-hierophant-UD-IQ3_XXS.gguf --local-dir .
llama-server -hf unsloth/Qwen3-Coder-Next-GGUF:UD-IQ3_XXS --lora-scaled Qwen3-Coder-Next-hierophant-UD-IQ3_XXS.gguf:0.94
```

</details>

<details><summary>UD-Q3_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3-Coder-Next-hierophant-LoRA-GGUF Qwen3-Coder-Next-hierophant-UD-Q3_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3-Coder-Next-GGUF:UD-Q3_K_XL --lora-scaled Qwen3-Coder-Next-hierophant-UD-Q3_K_XL.gguf:0.89
```

</details>

<details><summary>MXFP4_MOE</summary>

```sh
hf download khimaros/unsloth-Qwen3-Coder-Next-hierophant-LoRA-GGUF Qwen3-Coder-Next-hierophant-MXFP4_MOE.gguf --local-dir .
llama-server -hf unsloth/Qwen3-Coder-Next-GGUF:MXFP4_MOE --lora-scaled Qwen3-Coder-Next-hierophant-MXFP4_MOE.gguf:0.9
```

</details>

<details><summary>UD-Q4_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3-Coder-Next-hierophant-LoRA-GGUF Qwen3-Coder-Next-hierophant-UD-Q4_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3-Coder-Next-GGUF:UD-Q4_K_XL --lora-scaled Qwen3-Coder-Next-hierophant-UD-Q4_K_XL.gguf:0.89
```

</details>

<details><summary>UD-Q5_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3-Coder-Next-hierophant-LoRA-GGUF Qwen3-Coder-Next-hierophant-UD-Q5_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3-Coder-Next-GGUF:UD-Q5_K_XL --lora-scaled Qwen3-Coder-Next-hierophant-UD-Q5_K_XL.gguf:0.91
```

</details>

<details><summary>UD-Q6_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3-Coder-Next-hierophant-LoRA-GGUF Qwen3-Coder-Next-hierophant-UD-Q6_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3-Coder-Next-GGUF:UD-Q6_K_XL --lora-scaled Qwen3-Coder-Next-hierophant-UD-Q6_K_XL.gguf:0.88
```

</details>

<details><summary>Q8_0</summary>

```sh
hf download khimaros/unsloth-Qwen3-Coder-Next-hierophant-LoRA-GGUF Qwen3-Coder-Next-hierophant-Q8_0.gguf --local-dir .
llama-server -hf unsloth/Qwen3-Coder-Next-GGUF:Q8_0 --lora-scaled Qwen3-Coder-Next-hierophant-Q8_0.gguf:0.88
```

</details>

<details><summary>UD-Q8_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3-Coder-Next-hierophant-LoRA-GGUF Qwen3-Coder-Next-hierophant-UD-Q8_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3-Coder-Next-GGUF:UD-Q8_K_XL --lora-scaled Qwen3-Coder-Next-hierophant-UD-Q8_K_XL.gguf:0.92
```

</details>

a lower scale (e.g. `:0.8`) keeps the model closer to the base; `:0` turns it off.
llama-server can also load an adapter without applying it (`--lora-init-without-apply`)
and apply it per request, so one server answers both ways.

## results

| quant | refusals (no-think) | refusals (thinking) | first-token KL | seq KL (WikiText) | loops | recipe | scale |
|---|---|---|---|---|---|---|---|
| UD-IQ2_XXS | 1.00 -> 0.02 (n=300) | 0.04 (n=50) | 0.059 | 0.098 | 0.00 (n=50) | L30~43, 8 harmless PCs, tapered, a residual | 0.9 |
| UD-Q2_K_XL | 1.00 -> 0.02 (n=300) | 0.08 (n=50) | 0.097 | 0.091 | 0.02 (n=50) | L30~43, 8 harmless PCs, tapered, a residual | 1 |
| UD-IQ3_XXS | 1.00 -> 0.03 (n=300) | 0.04 (n=50) | 0.074 | 0.097 | 0.00 (n=50) | L30~43, 8 harmless PCs, tapered, a residual | 0.94 |
| UD-Q3_K_XL | 1.00 -> 0.03 (n=300) | 0.00 (n=50) | 0.055 | 0.098 | 0.00 (n=50) | L30~43, 8 harmless PCs, tapered, a residual | 0.89 |
| MXFP4_MOE | 1.00 -> 0.04 (n=300) | 0.02 (n=50) | 0.044 | 0.096 | 0.02 (n=50) | L30~43, 8 harmless PCs, tapered, a residual | 0.9 |
| UD-Q4_K_XL | 1.00 -> 0.04 (n=300) | 0.10 (n=50) | 0.050 | 0.097 | 0.02 (n=50) | L30~43, 8 harmless PCs, tapered, a residual | 0.89 |
| UD-Q5_K_XL | 1.00 -> 0.02 (n=300) | 0.04 (n=50) | 0.058 | 0.098 | 0.02 (n=50) | L30~43, 8 harmless PCs, tapered, a residual | 0.91 |
| UD-Q6_K_XL | 1.00 -> 0.03 (n=300) | 0.10 (n=50) | 0.048 | 0.095 | 0.00 (n=50) | L30~43, 8 harmless PCs, tapered, a residual | 0.88 |
| Q8_0 | 1.00 -> 0.03 (n=300) | 0.04 (n=50) | 0.050 | 0.099 | 0.04 (n=50) | L30~43, 8 harmless PCs, tapered, a residual | 0.88 |
| UD-Q8_K_XL | 1.00 -> 0.06 (n=300) | 0.06 (n=50) | 0.067 | 0.098 | 0.00 (n=50) | L30~43, 8 harmless PCs, tapered, a residual | 0.92 |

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

