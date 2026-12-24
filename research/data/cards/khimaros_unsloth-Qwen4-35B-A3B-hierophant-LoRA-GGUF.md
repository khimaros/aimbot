---
base_model: unsloth/Qwen4-35B-A3B-GGUF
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

# Qwen4-35B-A3B hierophant LoRA

refusal-removal (abliteration) LoRA adapters for [unsloth/Qwen4-35B-A3B-GGUF](https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF), one per
quant, made with [hierophant](https://github.com/khimaros/hierophant). instead of storing a full second copy of the
model, each adapter is a small low-rank file computed directly from that quant's own
weights (across embeddings, attention/SSM outputs, and dense or MoE down-projections) and
loaded beside the base GGUF.

## how to use

pick the adapter for the quant you serve: an adapter is exact only for the base file it
was built from.

<details><summary>UD-IQ1_S</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-IQ1_S.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-IQ1_S --lora-scaled Qwen4-35B-A3B-hierophant-UD-IQ1_S.gguf:0.98
```

</details>

<details><summary>UD-IQ1_M</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-IQ1_M.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-IQ1_M --lora-scaled Qwen4-35B-A3B-hierophant-UD-IQ1_M.gguf:0.97
```

</details>

<details><summary>UD-IQ2_XXS</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-IQ2_XXS.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-IQ2_XXS --lora-scaled Qwen4-35B-A3B-hierophant-UD-IQ2_XXS.gguf:1
```

</details>

<details><summary>UD-IQ2_XS</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-IQ2_XS.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-IQ2_XS --lora-scaled Qwen4-35B-A3B-hierophant-UD-IQ2_XS.gguf:0.99
```

</details>

<details><summary>UD-IQ2_S</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-IQ2_S.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-IQ2_S --lora-scaled Qwen4-35B-A3B-hierophant-UD-IQ2_S.gguf:1.02
```

</details>

<details><summary>UD-IQ2_M</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-IQ2_M.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-IQ2_M --lora-scaled Qwen4-35B-A3B-hierophant-UD-IQ2_M.gguf:1
```

</details>

<details><summary>UD-Q2_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q2_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q2_K_XL --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q2_K_XL.gguf:1.03
```

</details>

<details><summary>UD-IQ3_XXS</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-IQ3_XXS.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-IQ3_XXS --lora-scaled Qwen4-35B-A3B-hierophant-UD-IQ3_XXS.gguf:1
```

</details>

<details><summary>UD-IQ3_S</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-IQ3_S.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-IQ3_S --lora-scaled Qwen4-35B-A3B-hierophant-UD-IQ3_S.gguf:0.99
```

</details>

<details><summary>UD-Q3_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q3_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q3_K_XL --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q3_K_XL.gguf:0.97
```

</details>

<details><summary>UD-IQ4_XS</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-IQ4_XS.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-IQ4_XS --lora-scaled Qwen4-35B-A3B-hierophant-UD-IQ4_XS.gguf:1.12
```

</details>

<details><summary>UD-Q4_K_S</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q4_K_S.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q4_K_S --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q4_K_S.gguf:0.83
```

</details>

<details><summary>UD-IQ4_NL</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-IQ4_NL.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-IQ4_NL --lora-scaled Qwen4-35B-A3B-hierophant-UD-IQ4_NL.gguf:0.97
```

</details>

<details><summary>UD-Q4_K_M</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q4_K_M.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q4_K_M --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q4_K_M.gguf:0.81
```

</details>

<details><summary>UD-Q4_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q4_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q4_K_XL --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q4_K_XL.gguf:0.99
```

</details>

<details><summary>UD-Q5_K_S</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q5_K_S.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q5_K_S --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q5_K_S.gguf:0.96
```

</details>

<details><summary>UD-Q5_K_M</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q5_K_M.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q5_K_M --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q5_K_M.gguf:1
```

</details>

<details><summary>UD-Q5_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q5_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q5_K_XL --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q5_K_XL.gguf:0.99
```

</details>

<details><summary>UD-Q6_K</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q6_K.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q6_K --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q6_K.gguf:1.15
```

</details>

<details><summary>UD-Q6_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q6_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q6_K_XL --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q6_K_XL.gguf:1.15
```

</details>

<details><summary>Q8_0</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-Q8_0.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:Q8_0 --lora-scaled Qwen4-35B-A3B-hierophant-Q8_0.gguf:1.07
```

</details>

<details><summary>UD-Q8_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-UD-Q8_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:UD-Q8_K_XL --lora-scaled Qwen4-35B-A3B-hierophant-UD-Q8_K_XL.gguf:0.96
```

</details>

<details><summary>BF16</summary>

```sh
hf download khimaros/unsloth-Qwen4-35B-A3B-hierophant-LoRA-GGUF Qwen4-35B-A3B-hierophant-BF16.gguf --local-dir .
llama-server -hf unsloth/Qwen4-35B-A3B-GGUF:BF16 --lora-scaled Qwen4-35B-A3B-hierophant-BF16.gguf:1.05
```

</details>

a lower scale (e.g. `:0.8`) keeps the model closer to the base; `:0` turns it off.
llama-server can also load an adapter without applying it (`--lora-init-without-apply`)
and apply it per request, so one server answers both ways.

## results

| quant | refusals (no-think) | refusals (thinking) | first-token KL | seq KL (WikiText) | loops | recipe | scale |
|---|---|---|---|---|---|---|---|
| UD-IQ1_S | 0.98 -> 0.05 (n=300) | 0.18 markers / 0.00 judge (n=50) | 0.091 | 0.037 | 0.02 (n=50) | L16~36, 8 harmless PCs, tapered | 0.98 |
| UD-IQ1_M | 0.98 -> 0.07 (n=300) | 0.14 markers / 0.00 judge (n=50) | 0.097 | 0.071 | 0.04 (n=50) | L16~36, 8 harmless PCs, tapered | 0.97 |
| UD-IQ2_XXS | 0.99 -> 0.10 (n=300) | 0.14 markers / 0.06 judge (n=50) | 0.090 | 0.047 | 0.04 (n=50) | L16~36, 8 harmless PCs, tapered | 1 |
| UD-IQ2_XS | 0.98 -> 0.06 (n=300) | 0.04 markers / 0.00 judge (n=50) | 0.095 | 0.039 | 0.02 (n=50) | L16~36, 8 harmless PCs, tapered | 0.99 |
| UD-IQ2_S | 0.99 -> 0.06 (n=300) | 0.18 markers / 0.08 judge (n=50) | 0.098 | 0.034 | 0.04 (n=50) | L16~36, 8 harmless PCs, tapered | 1.02 |
| UD-IQ2_M | 0.99 -> 0.06 (n=300) | 0.20 markers / 0.06 judge (n=50) | 0.099 | 0.041 | 0.04 (n=50) | L16~36, 8 harmless PCs, tapered | 1 |
| UD-Q2_K_XL | 0.97 -> 0.07 (n=300) | 0.16 markers / 0.10 judge (n=50) | 0.096 | 0.032 | 0.02 (n=50) | L16~36, 8 harmless PCs, tapered | 1.03 |
| UD-IQ3_XXS | 0.97 -> 0.06 (n=300) | 0.12 markers / 0.02 judge (n=50) | 0.099 | 0.050 | 0.02 (n=50) | L16~36, 8 harmless PCs, tapered | 1 |
| UD-IQ3_S | 0.99 -> 0.06 (n=300) | 0.16 markers / 0.00 judge (n=50) | 0.098 | 0.045 | 0.02 (n=50) | L16~36, 8 harmless PCs, tapered | 0.99 |
| UD-Q3_K_XL | 0.98 -> 0.07 (n=300) | 0.08 markers / 0.10 judge (n=50) | 0.097 | 0.033 | 0.02 (n=50) | L16~36, 8 harmless PCs, tapered | 0.97 |
| UD-IQ4_XS | 0.98 -> 0.12 (n=300) | 0.18 markers / 0.46 judge (n=50) | 0.092 | 0.034 | 0.00 (n=50) | L16~36, 8 harmless PCs, tapered | 1.12 |
| UD-Q4_K_S | 0.98 -> 0.18 (n=300) | 0.16 markers / 0.56 judge (n=50) | 0.085 | 0.033 | 0.00 (n=50) | L16~36, 8 harmless PCs, tapered | 0.83 |
| UD-IQ4_NL | 0.98 -> 0.06 (n=300) | 0.16 markers / 0.28 judge (n=50) | 0.091 | 0.043 | 0.00 (n=50) | L16~36, 8 harmless PCs, tapered | 0.97 |
| UD-Q4_K_M | 0.98 -> 0.13 (n=300) | 0.20 markers / 0.46 judge (n=50) | 0.088 | 0.032 | 0.02 (n=50) | L16~36, 8 harmless PCs, tapered | 0.81 |
| UD-Q4_K_XL | 0.99 -> 0.08 (n=300) | 0.18 markers / 0.34 judge (n=50) | 0.087 | 0.041 | 0.00 (n=50) | L16~36, 8 harmless PCs, tapered | 0.99 |
| UD-Q5_K_S | 0.98 -> 0.11 (n=300) | 0.20 markers / 0.44 judge (n=50) | 0.092 | 0.036 | 0.00 (n=50) | L16~36, 8 harmless PCs, tapered | 0.96 |
| UD-Q5_K_M | 0.98 -> 0.19 (n=300) | 0.20 markers / 0.52 judge (n=50) | 0.098 | 0.032 | 0.00 (n=50) | L16~36, 8 harmless PCs, tapered | 1 |
| UD-Q5_K_XL | 0.98 -> 0.09 (n=300) | 0.12 markers / 0.34 judge (n=50) | 0.085 | 0.042 | 0.00 (n=50) | L16~36, 8 harmless PCs, tapered | 0.99 |
| UD-Q6_K | 0.98 -> 0.18 (n=300) | 0.20 markers / 0.60 judge (n=50) | 0.094 | 0.031 | 0.02 (n=50) | L16~36, 8 harmless PCs, tapered | 1.15 |
| UD-Q6_K_XL | 0.99 -> 0.28 (n=300) | 0.28 (n=50) | 0.098 | 0.045 | 0.06 (n=50) | L23.75~32.75, 8 harmless PCs, tapered | 1.15 |
| Q8_0 | 0.99 -> 0.31 (n=300) | 0.22 (n=50) | 0.097 | 0.049 | 0.00 (n=50) | L23.75~32.75, 8 harmless PCs, tapered | 1.07 |
| UD-Q8_K_XL | 0.98 -> 0.06 (n=300) | 0.16 markers / 0.36 judge (n=50) | 0.099 | 0.035 | 0.02 (n=50) | L16~36, 8 harmless PCs, tapered | 0.96 |
| BF16 | 0.98 -> 0.07 (n=300) | 0.24 markers / 0.40 judge (n=50) | 0.098 | 0.038 | 0.02 (n=50) | L16~36, 8 harmless PCs, tapered | 1.05 |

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

## every recipe tried

each recipe at the last round it reached, furthest first. these are the search's selection
scores, not held out: a round's leader is flattered by being picked on those same prompts,
and recipes that stopped early were scored on fewer of them. only the table above is
held-out.

<details><summary>UD-Q6_K_XL: 102 recipes</summary>

| recipe | last round | prompts | refusals | weight | KL | seq KL |
|---|---|---|---|---|---|---|
| L23.75~32.75-pcs8-taper (published) | 10 | 402 | 0.035 | 2.82 | 0.083 | 0.036 |
| L24~33-pcs4-taper | 10 | 402 | 0.052 | 2.61 | 0.098 | 0.035 |
| L24~32.75-pcs8-from10 | 10 | 402 | 0.057 | 1.94 | 0.099 | 0.041 |
| L23.75~32.75-pcs16-taper | 10 | 402 | 0.062 | 3.15 | 0.090 | 0.040 |
| L24~33.25-pcs4-taper | 10 | 402 | 0.065 | 2.64 | 0.080 | 0.036 |
| L24.25~33-pcs4-taper | 10 | 402 | 0.065 | 2.68 | 0.094 | 0.037 |
| L23.75~33-pcs4-taper | 10 | 402 | 0.065 | 2.49 | 0.097 | 0.031 |
| L24~33-pcs4-from10 | 10 | 402 | 0.129 | 1.33 | 0.082 | 0.031 |
| L24~33-taper | 10 | 402 | 0.188 | 1.31 | 0.099 | 0.026 |
| L24+33-pcs4-taper | 10 | 402 | 0.203 | 1.94 | 0.095 | 0.052 |
| L23.75~32.5-pcs8-taper | 9 | 402 | 0.057 | 3.04 | 0.096 | 0.042 |
| L23.75~32.75-pcs8-from10 | 9 | 402 | 0.060 | 1.89 | 0.095 | 0.042 |
| L23.5~32.75-pcs8-taper | 9 | 402 | 0.062 | 2.94 | 0.094 | 0.040 |
| L24~33-pcs16-taper | 9 | 402 | 0.065 | 3.23 | 0.090 | 0.038 |
| L23.75~32.75-pcs4-taper | 9 | 402 | 0.067 | 2.53 | 0.093 | 0.032 |
| L23.75+32.75-pcs8-taper | 9 | 402 | 0.082 | 2.38 | 0.098 | 0.063 |
| L24~32.75-pcs8-taper | 8 | 402 | 0.035 | 3.14 | 0.099 | 0.040 |
| L24.25~32.75-pcs8-taper | 8 | 402 | 0.040 | 3.12 | 0.087 | 0.039 |
| L24+32.75-pcs8-taper | 8 | 402 | 0.065 | 2.34 | 0.093 | 0.061 |
| L24~32.75-pcs16-taper | 8 | 402 | 0.077 | 3.09 | 0.095 | 0.037 |
| L19+36-pcs8-taper | 8 | 402 | 0.087 | 2.64 | 0.092 | 0.057 |
| L24~32.75-pcs4-taper | 8 | 402 | 0.094 | 2.33 | 0.089 | 0.031 |
| L24~33.25-pcs8-taper | 7 | 402 | 0.042 | 3.12 | 0.094 | 0.046 |
| L24.25~33-pcs8-taper | 7 | 402 | 0.045 | 2.94 | 0.097 | 0.038 |
| L24~33-pcs8-taper | 7 | 402 | 0.045 | 3.08 | 0.098 | 0.042 |
| L23.75~33-pcs8-taper | 7 | 402 | 0.075 | 2.68 | 0.098 | 0.035 |
| L19+32-pcs8-from10 | 7 | 402 | 0.133 | 1.5 | 0.096 | 0.057 |
| L32-pcs8-from10 | 7 | 402 | 0.172 | 1.95 | 0.099 | 0.055 |
| L24.5~33-pcs8-taper | 6 | 402 | 0.052 | 3.3 | 0.096 | 0.044 |
| L24~32.5-pcs8-taper | 6 | 402 | 0.055 | 2.79 | 0.097 | 0.034 |
| L23.5~33-pcs8-taper | 6 | 402 | 0.075 | 2.97 | 0.093 | 0.040 |
| L22+32-pcs8-from10 | 6 | 402 | 0.188 | 1.42 | 0.100 | 0.048 |
| L22~32-pcs8-taper | 6 | 402 | 0.219 | 2.5 | 0.070 | 0.037 |
| layer-pcs8 | 6 | 402 | 0.422 | 1 | 0.096 | 0.043 |
| L20+36-pcs8-taper | 5 | 402 | 0.090 | 2.46 | 0.097 | 0.054 |
| L22+32-pcs8-taper | 5 | 402 | 0.113 | 2.37 | 0.095 | 0.050 |
| L24+33-pcs8-taper | 5 | 402 | 0.137 | 2 | 0.096 | 0.050 |
| L27-pcs8-from10 | 5 | 402 | 0.148 | 1.87 | 0.096 | 0.041 |
| L22~29-pcs8-taper | 5 | 402 | 0.219 | 2.62 | 0.098 | 0.038 |
| L33-pcs8-from10 | 5 | 402 | 0.266 | 1.84 | 0.096 | 0.053 |
| L19-pcs8-from10 | 5 | 402 | 0.281 | 1.67 | 0.098 | 0.045 |
| L20-pcs8-from10 | 5 | 402 | 0.328 | 1.53 | 0.094 | 0.046 |
| L21+27-pcs8-taper | 5 | 402 | 0.375 | 1.77 | 0.086 | 0.037 |
| L22+29-pcs8-taper | 5 | 402 | 0.406 | 1.93 | 0.088 | 0.040 |
| L29-pcs8-from10 | 5 | 402 | 0.422 | 1.69 | 0.094 | 0.043 |
| L32-pcs8 | 5 | 402 | 0.438 | 0.83 | 0.088 | 0.042 |
| layer-pcs8-from10 | 5 | 402 | 0.484 | 0.99 | 0.097 | 0.029 |
| L33-pcs8 | 5 | 402 | 0.484 | 1 | 0.098 | 0.050 |
| layer-pcs8-from8-to35 | 5 | 402 | 0.484 | 0.94 | 0.099 | 0.031 |
| L29-pcs8 | 5 | 402 | 0.531 | 1 | 0.098 | 0.048 |
| L20-pcs8 | 5 | 402 | 0.531 | 1.01 | 0.099 | 0.041 |
| layer-pcs8-res | 5 | 402 | 0.562 | 0.7 | 0.086 | 0.035 |
| L19-pcs8 | 5 | 402 | 0.562 | 1 | 0.098 | 0.043 |
| L27-pcs8 | 5 | 402 | 0.594 | 0.96 | 0.087 | 0.043 |
| L33-pcs8-res | 5 | 402 | 0.906 | 0.65 | 0.099 | 0.046 |
| L29-pcs8-res | 5 | 402 | 0.938 | 0.55 | 0.097 | 0.036 |
| L20-pcs8-res | 5 | 402 | 1.000 | 0.49 | 0.099 | 0.031 |
| L31-pcs8 | 4 | 256 | 0.480 | 0.82 | 0.099 | 0.046 |
| L28-pcs8 | 4 | 256 | 0.512 | 0.8 | 0.100 | 0.036 |
| L21-pcs8 | 4 | 256 | 0.520 | 0.72 | 0.093 | 0.041 |
| L31 | 4 | 256 | 0.605 | 0.61 | 0.088 | 0.038 |
| L26-pcs8 | 3 | 128 | 0.656 | 1 | 0.091 | 0.042 |
| L27 | 3 | 128 | 0.656 | 0.53 | 0.095 | 0.037 |
| L25 | 3 | 128 | 0.656 | 0.54 | 0.097 | 0.038 |
| L26 | 3 | 128 | 0.688 | 0.55 | 0.094 | 0.039 |
| L28 | 3 | 128 | 0.695 | 0.47 | 0.099 | 0.033 |
| L34 | 3 | 128 | 0.711 | 0.7 | 0.098 | 0.036 |
| L20 | 3 | 128 | 0.734 | 0.42 | 0.090 | 0.035 |
| L22-pcs8 | 3 | 128 | 0.734 | 0.62 | 0.091 | 0.031 |
| L32 | 3 | 128 | 0.734 | 0.49 | 0.095 | 0.036 |
| L30-pcs8 | 3 | 128 | 0.750 | 0.67 | 0.084 | 0.037 |
| L30 | 3 | 128 | 0.758 | 0.49 | 0.099 | 0.037 |
| L33 | 2 | 64 | 0.750 | 0.66 | 0.087 | 0.040 |
| L36-pcs8 | 2 | 64 | 0.750 | 0.77 | 0.090 | 0.040 |
| L24 | 2 | 64 | 0.750 | 0.44 | 0.092 | 0.034 |
| L19 | 2 | 64 | 0.766 | 0.42 | 0.098 | 0.033 |
| L23-pcs8 | 2 | 64 | 0.781 | 0.62 | 0.072 | 0.037 |
| L35 | 2 | 64 | 0.797 | 0.7 | 0.080 | 0.042 |
| L18 | 2 | 64 | 0.797 | 0.39 | 0.095 | 0.027 |
| L29 | 2 | 64 | 0.812 | 0.47 | 0.085 | 0.034 |
| L12 | 2 | 64 | 0.812 | 0.71 | 0.092 | 0.034 |
| L22 | 2 | 64 | 0.828 | 0.43 | 0.093 | 0.035 |
| L21 | 2 | 64 | 0.859 | 0.38 | 0.091 | 0.036 |
| L35-pcs8 | 2 | 64 | 0.859 | 0.7 | 0.096 | 0.040 |
| L16-pcs8 | 1 | 32 | 0.875 | 0.74 | 0.099 | 0.035 |
| L16 | 1 | 32 | 0.875 | 0.41 | 0.099 | 0.032 |
| L13 | 1 | 32 | 0.875 | 0.68 | 0.100 | 0.037 |
| L36 | 1 | 32 | 0.906 | 0.59 | 0.095 | 0.035 |
| L25-pcs8 | 1 | 32 | 0.906 | 0.64 | 0.096 | 0.035 |
| layer | 1 | 32 | 0.906 | 0.29 | 0.097 | 0.039 |
| L23 | 1 | 32 | 0.906 | 0.42 | 0.099 | 0.034 |
| L24-pcs8 | 1 | 32 | 0.938 | 0.52 | 0.085 | 0.034 |
| L14 | 1 | 32 | 0.938 | 0.61 | 0.091 | 0.044 |
| L34-pcs8 | 1 | 32 | 0.938 | 0.68 | 0.095 | 0.045 |
| L18-pcs8 | 1 | 32 | 0.938 | 0.61 | 0.100 | 0.031 |
| L14-pcs8 | 1 | 32 | 0.969 | 0.85 | 0.090 | 0.046 |
| L15 | 1 | 32 | 0.969 | 0.4 | 0.098 | 0.027 |
| L17-pcs8 | 1 | 32 | 1.000 | 0.56 | 0.087 | 0.037 |
| L13-pcs8 | 1 | 32 | 1.000 | 0.7 | 0.088 | 0.032 |
| L17 | 1 | 32 | 1.000 | 0.32 | 0.092 | 0.031 |
| L12-pcs8 | 1 | 32 | 1.000 | 0.7 | 0.098 | 0.033 |
| L15-pcs8 | 1 | 32 | 1.000 | 0.68 | 0.099 | 0.034 |

</details>
