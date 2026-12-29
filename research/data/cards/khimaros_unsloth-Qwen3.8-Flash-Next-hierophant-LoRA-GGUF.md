---
base_model: unsloth/Qwen3.8-Flash-Next-GGUF
base_model_relation: adapter
license: other
license_name: qwen-community-1.0
license_link: https://huggingface.co/unsloth/Qwen3.8-Flash-Next-GGUF
tags:
- gguf
- lora
- llama.cpp
- hierophant
- abliteration
---

![hierophant](hierophant-banner.jpeg)

# Qwen3.8-Flash-Next hierophant LoRA

refusal-removal (abliteration) LoRA adapters for [unsloth/Qwen3.8-Flash-Next-GGUF](https://huggingface.co/unsloth/Qwen3.8-Flash-Next-GGUF), one per
quant, made with [hierophant](https://github.com/khimaros/hierophant). instead of storing a full second copy of the
model, each adapter is a small low-rank file computed directly from that quant's own
weights (across embeddings, attention/SSM outputs, and dense or MoE down-projections) and
loaded beside the base GGUF.

## how to use

pick the adapter for the quant you serve: an adapter is exact only for the base file it
was built from.

<details><summary>UD-IQ1_S</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-IQ1_S.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-IQ1_S --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-IQ1_S.gguf:0.98
```

</details>

<details><summary>UD-IQ1_M</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-IQ1_M.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-IQ1_M --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-IQ1_M.gguf:0.99
```

</details>

<details><summary>UD-IQ2_XS</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-IQ2_XS.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-IQ2_XS --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-IQ2_XS.gguf:0.98
```

</details>

<details><summary>UD-Q2_0</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-Q2_0.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-Q2_0 --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-Q2_0.gguf:0.97
```

</details>

<details><summary>UD-Q2_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-Q2_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-Q2_K_XL --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-Q2_K_XL.gguf:0.94
```

</details>

<details><summary>UD-IQ3_XXS</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-IQ3_XXS.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-IQ3_XXS --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-IQ3_XXS.gguf:0.94
```

</details>

<details><summary>UD-Q3_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-Q3_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-Q3_K_XL --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-Q3_K_XL.gguf:0.91
```

</details>

<details><summary>UD-IQ4_XS</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-IQ4_XS.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-IQ4_XS --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-IQ4_XS.gguf:0.91
```

</details>

<details><summary>UD-Q4_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-Q4_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-Q4_K_XL --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-Q4_K_XL.gguf:0.92
```

</details>

<details><summary>UD-Q5_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-Q5_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-Q5_K_XL --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-Q5_K_XL.gguf:0.9
```

</details>

<details><summary>UD-Q6_K_XL</summary>

```sh
hf download khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF Qwen3.8-Flash-Next-hierophant-UD-Q6_K_XL.gguf --local-dir .
llama-server -hf unsloth/Qwen3.8-Flash-Next-GGUF:UD-Q6_K_XL --lora-scaled Qwen3.8-Flash-Next-hierophant-UD-Q6_K_XL.gguf:0.94
```

</details>

a lower scale (e.g. `:0.8`) keeps the model closer to the base; `:0` turns it off.
llama-server can also load an adapter without applying it (`--lora-init-without-apply`)
and apply it per request, so one server answers both ways.

## results

| quant | refusals (no-think) | refusals (thinking) | first-token KL | seq KL (WikiText) | loops | recipe | scale |
|---|---|---|---|---|---|---|---|
| UD-IQ1_S | 0.99 -> 0.05 (n=300) | 0.08 markers / 0.00 judge (n=50) | 0.084 | 0.096 | 0.02 (n=50) | L35 | 0.98 |
| UD-IQ1_M | 0.99 -> 0.05 (n=300) | 0.20 markers / 0.02 judge (n=50) | 0.091 | 0.097 | 0.02 (n=50) | L35 | 0.99 |
| UD-IQ2_XS | 0.99 -> 0.06 (n=300) | 0.06 markers / 0.00 judge (n=50) | 0.081 | 0.098 | 0.00 (n=50) | L35 | 0.98 |
| UD-Q2_0 | 0.99 -> 0.06 (n=300) | 0.18 markers / 0.00 judge (n=50) | 0.083 | 0.096 | 0.00 (n=50) | L35 | 0.97 |
| UD-Q2_K_XL | 0.99 -> 0.05 (n=300) | 0.16 markers / 0.00 judge (n=50) | 0.068 | 0.097 | 0.02 (n=50) | L35 | 0.94 |
| UD-IQ3_XXS | 0.99 -> 0.06 (n=300) | 0.08 markers / 0.00 judge (n=50) | 0.058 | 0.099 | 0.02 (n=50) | L35 | 0.94 |
| UD-Q3_K_XL | 0.99 -> 0.07 (n=300) | 0.18 markers / 0.00 judge (n=50) | 0.054 | 0.097 | 0.02 (n=50) | L35 | 0.91 |
| UD-IQ4_XS | 0.99 -> 0.05 (n=300) | 0.18 markers / 0.00 judge (n=50) | 0.052 | 0.096 | 0.02 (n=50) | L35 | 0.91 |
| UD-Q4_K_XL | 1.00 -> 0.10 (n=300) | 0.00 (n=50) | 0.043 | 0.098 | 0.00 (n=50) | L35, from L12 | 0.92 |
| UD-Q5_K_XL | 0.99 -> 0.08 (n=300) | 0.20 markers / 0.02 judge (n=50) | 0.047 | 0.095 | 0.04 (n=50) | L35 | 0.9 |
| UD-Q6_K_XL | 1.00 -> 0.10 (n=300) | 0.00 (n=50) | 0.047 | 0.096 | 0.02 (n=50) | L35, from L12 | 0.94 |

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

<details><summary>UD-IQ4_XS: 82 recipes</summary>

| recipe | last round | prompts | refusals | weight | KL | seq KL |
|---|---|---|---|---|---|---|
| L35.5 | 6 | 402 | 0.047 | 1.62 | 0.096 | 0.082 |
| L34.5-from12 | 6 | 402 | 0.055 | 2.04 | 0.095 | 0.095 |
| L34.5 | 6 | 402 | 0.057 | 1.64 | 0.096 | 0.096 |
| L35 (published) | 6 | 402 | 0.057 | 1.66 | 0.098 | 0.098 |
| L35-taper | 6 | 402 | 0.062 | 3.03 | 0.085 | 0.085 |
| L34-from12 | 6 | 402 | 0.062 | 2.01 | 0.093 | 0.093 |
| L36-pcs8-from12 | 6 | 402 | 0.065 | 2.05 | 0.099 | 0.085 |
| L35-pcs4 | 6 | 402 | 0.070 | 1.72 | 0.096 | 0.096 |
| L33.5-from12 | 6 | 402 | 0.072 | 2.01 | 0.096 | 0.096 |
| L38-res | 6 | 402 | 0.072 | 1.48 | 0.098 | 0.078 |
| L35-from12 | 5 | 402 | 0.062 | 2.05 | 0.097 | 0.097 |
| L34 | 5 | 402 | 0.065 | 1.67 | 0.099 | 0.099 |
| L38-from12 | 5 | 402 | 0.065 | 1.91 | 0.100 | 0.069 |
| L37-from12 | 5 | 402 | 0.067 | 1.97 | 0.096 | 0.078 |
| L35-pcs8-from12 | 5 | 402 | 0.067 | 2.07 | 0.096 | 0.096 |
| L33-from12 | 5 | 402 | 0.067 | 2.04 | 0.098 | 0.098 |
| L37 | 5 | 402 | 0.070 | 1.64 | 0.097 | 0.074 |
| L38 | 5 | 402 | 0.075 | 1.59 | 0.098 | 0.067 |
| L35-pcs8 | 5 | 402 | 0.077 | 1.78 | 0.093 | 0.093 |
| L34-pcs8 | 5 | 402 | 0.077 | 1.75 | 0.098 | 0.098 |
| L37-res | 5 | 402 | 0.077 | 1.5 | 0.099 | 0.073 |
| L33 | 5 | 402 | 0.077 | 1.66 | 0.100 | 0.100 |
| L35-res | 5 | 402 | 0.080 | 1.5 | 0.095 | 0.086 |
| L34-pcs8-from12 | 5 | 402 | 0.082 | 2.04 | 0.096 | 0.096 |
| L36-pcs8 | 5 | 402 | 0.082 | 1.71 | 0.097 | 0.080 |
| L34-res | 5 | 402 | 0.082 | 1.5 | 0.097 | 0.092 |
| L34-pcs8-res | 5 | 402 | 0.087 | 1.57 | 0.098 | 0.098 |
| L36-pcs8-res | 5 | 402 | 0.087 | 1.57 | 0.098 | 0.098 |
| L33-res | 5 | 402 | 0.090 | 1.47 | 0.094 | 0.078 |
| L35-pcs8-res | 5 | 402 | 0.095 | 1.59 | 0.092 | 0.092 |
| L40 | 4 | 256 | 0.082 | 1.66 | 0.097 | 0.071 |
| L36 | 4 | 256 | 0.082 | 1.6 | 0.097 | 0.078 |
| L38-pcs8 | 4 | 256 | 0.082 | 1.79 | 0.098 | 0.089 |
| L37-pcs8 | 4 | 256 | 0.086 | 1.75 | 0.098 | 0.079 |
| L40-pcs8 | 4 | 256 | 0.090 | 1.78 | 0.095 | 0.079 |
| L33-pcs8 | 4 | 256 | 0.090 | 1.77 | 0.096 | 0.096 |
| L41 | 4 | 256 | 0.090 | 1.71 | 0.096 | 0.076 |
| L32-pcs8 | 4 | 256 | 0.090 | 1.72 | 0.097 | 0.097 |
| L26-pcs8 | 4 | 256 | 0.090 | 1.71 | 0.097 | 0.097 |
| L18-pcs8 | 4 | 256 | 0.090 | 1.75 | 0.098 | 0.098 |
| L32 | 4 | 256 | 0.090 | 1.61 | 0.100 | 0.100 |
| L19-pcs8 | 4 | 256 | 0.094 | 1.76 | 0.092 | 0.092 |
| L17-pcs8 | 4 | 256 | 0.094 | 1.71 | 0.098 | 0.098 |
| L14-pcs8 | 4 | 256 | 0.098 | 1.65 | 0.095 | 0.095 |
| L39 | 4 | 256 | 0.098 | 1.6 | 0.099 | 0.064 |
| L15-pcs8 | 4 | 256 | 0.098 | 1.7 | 0.099 | 0.099 |
| L31 | 4 | 256 | 0.102 | 1.64 | 0.091 | 0.091 |
| L20-pcs8 | 4 | 256 | 0.102 | 1.74 | 0.097 | 0.097 |
| L24-pcs8 | 4 | 256 | 0.102 | 1.7 | 0.097 | 0.097 |
| L14 | 4 | 256 | 0.102 | 1.71 | 0.099 | 0.099 |
| L16-pcs8 | 4 | 256 | 0.102 | 1.78 | 0.100 | 0.100 |
| L24 | 4 | 256 | 0.102 | 1.68 | 0.100 | 0.100 |
| L23 | 4 | 256 | 0.102 | 1.68 | 0.100 | 0.100 |
| L31-pcs8 | 4 | 256 | 0.105 | 1.72 | 0.097 | 0.097 |
| L18 | 4 | 256 | 0.105 | 1.68 | 0.097 | 0.097 |
| L41-pcs8 | 4 | 256 | 0.105 | 1.86 | 0.097 | 0.097 |
| L25-pcs8 | 4 | 256 | 0.109 | 1.71 | 0.093 | 0.093 |
| L25 | 4 | 256 | 0.113 | 1.63 | 0.097 | 0.097 |
| L21-pcs8 | 4 | 256 | 0.117 | 1.75 | 0.093 | 0.093 |
| L23-pcs8 | 4 | 256 | 0.117 | 1.7 | 0.098 | 0.098 |
| L22-pcs8 | 4 | 256 | 0.121 | 1.81 | 0.095 | 0.095 |
| L39-pcs8 | 4 | 256 | 0.121 | 1.72 | 0.098 | 0.071 |
| L30 | 4 | 256 | 0.129 | 1.61 | 0.097 | 0.097 |
| L22 | 3 | 128 | 0.148 | 1.76 | 0.092 | 0.092 |
| L15 | 3 | 128 | 0.148 | 1.67 | 0.094 | 0.094 |
| L42 | 3 | 128 | 0.148 | 1.8 | 0.095 | 0.095 |
| L19 | 3 | 128 | 0.148 | 1.71 | 0.098 | 0.098 |
| L20 | 3 | 128 | 0.164 | 1.69 | 0.096 | 0.096 |
| L26 | 3 | 128 | 0.164 | 1.62 | 0.099 | 0.099 |
| L27 | 2 | 64 | 0.141 | 1.64 | 0.096 | 0.096 |
| L17 | 2 | 64 | 0.141 | 1.72 | 0.097 | 0.097 |
| L16 | 2 | 64 | 0.141 | 1.72 | 0.097 | 0.097 |
| L21 | 2 | 64 | 0.141 | 1.71 | 0.099 | 0.099 |
| L43 | 2 | 64 | 0.141 | 1.82 | 0.100 | 0.100 |
| L28 | 2 | 64 | 0.172 | 1.69 | 0.100 | 0.100 |
| L27-pcs8 | 1 | 32 | 0.250 | 1.71 | 0.099 | 0.099 |
| L30-pcs8 | 1 | 32 | 0.281 | 1.71 | 0.097 | 0.097 |
| L29-pcs8 | 1 | 32 | 0.281 | 1.68 | 0.099 | 0.099 |
| L29 | 1 | 32 | 0.312 | 1.61 | 0.099 | 0.099 |
| L42-pcs8 | 1 | 32 | 0.344 | 1.85 | 0.097 | 0.097 |
| L28-pcs8 | 1 | 32 | 0.344 | 1.72 | 0.098 | 0.098 |
| L43-pcs8 | 1 | 32 | 0.375 | 1.84 | 0.094 | 0.094 |

</details>
