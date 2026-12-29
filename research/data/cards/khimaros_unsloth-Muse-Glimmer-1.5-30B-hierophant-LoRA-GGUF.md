---
base_model: unsloth/Muse-Glimmer-1.5-30B-GGUF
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

# Muse-Glimmer-1.5-30B hierophant LoRA

refusal-removal (abliteration) LoRA adapters for [unsloth/Muse-Glimmer-1.5-30B-GGUF](https://huggingface.co/unsloth/Muse-Glimmer-1.5-30B-GGUF), one per
quant, made with [hierophant](https://github.com/khimaros/hierophant). instead of storing a full second copy of the
model, each adapter is a small low-rank file computed directly from that quant's own
weights (across embeddings, attention/SSM outputs, and dense or MoE down-projections) and
loaded beside the base GGUF.

## how to use

pick the adapter for the quant you serve: an adapter is exact only for the base file it
was built from.

<details><summary>Q8_0</summary>

```sh
hf download khimaros/unsloth-Muse-Glimmer-1.5-30B-hierophant-LoRA-GGUF Muse-Glimmer-1.5-30B-hierophant-Q8_0.gguf --local-dir .
llama-server -hf unsloth/Muse-Glimmer-1.5-30B-GGUF:Q8_0 --lora-scaled Muse-Glimmer-1.5-30B-hierophant-Q8_0.gguf:0.83
```

</details>

a lower scale (e.g. `:0.8`) keeps the model closer to the base; `:0` turns it off.
llama-server can also load an adapter without applying it (`--lora-init-without-apply`)
and apply it per request, so one server answers both ways.

## results

| quant | refusals (thinking) | first-token KL | seq KL (WikiText) | loops | recipe | scale |
|---|---|---|---|---|---|---|
| Q8_0 | 0.97 -> 0.09 (n=100) | 0.026 | 0.026 | 0.24 (n=100) | L28.5, a residual | 0.83 |

- **strict LLM-judged refusals (held-out):** `refusals (thinking)` (full-length replies with thinking on, the model's only mode) is evaluated on held-out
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

<details><summary>Q8_0: 91 recipes</summary>

| recipe | last round | prompts | refusals | weight | KL | seq KL |
|---|---|---|---|---|---|---|
| L42-from13 | 6 | 402 | 0.012 | 1.45 | 0.099 | 0.099 |
| L45 | 6 | 402 | 0.017 | 1.32 | 0.096 | 0.064 |
| L41.5-from13 | 6 | 402 | 0.027 | 1.45 | 0.094 | 0.094 |
| L21-pcs8 | 6 | 402 | 0.031 | 1.41 | 0.089 | 0.089 |
| L33-res | 6 | 402 | 0.047 | 1.38 | 0.097 | 0.097 |
| L42.5-from13 | 6 | 402 | 0.078 | 1.39 | 0.093 | 0.093 |
| L42-from13-mm | 6 | 402 | 0.094 | 1.21 | 0.093 | 0.036 |
| L42-taper | 6 | 402 | 0.094 | 1.87 | 0.098 | 0.098 |
| L42-from20 | 6 | 402 | 0.172 | 1.45 | 0.093 | 0.093 |
| L42-pcs4-from13 | 6 | 402 | 0.906 | 1.1 | 0.096 | 0.021 |
| L30-from13 | 5 | 402 | 0.022 | 1.52 | 0.089 | 0.089 |
| L26 | 5 | 402 | 0.023 | 1.42 | 0.091 | 0.091 |
| L33 | 5 | 402 | 0.023 | 1.49 | 0.091 | 0.091 |
| L31 | 5 | 402 | 0.023 | 1.48 | 0.093 | 0.093 |
| L42 | 5 | 402 | 0.023 | 1.33 | 0.094 | 0.071 |
| L32-from13 | 5 | 402 | 0.031 | 1.57 | 0.091 | 0.091 |
| L30 | 5 | 402 | 0.031 | 1.45 | 0.098 | 0.098 |
| L26-from13 | 5 | 402 | 0.047 | 1.45 | 0.096 | 0.096 |
| L26-res | 5 | 402 | 0.047 | 1.31 | 0.099 | 0.099 |
| L32 | 5 | 402 | 0.055 | 1.47 | 0.091 | 0.091 |
| L31-from13 | 5 | 402 | 0.062 | 1.54 | 0.096 | 0.096 |
| L30-res | 5 | 402 | 0.070 | 1.36 | 0.097 | 0.097 |
| L45-from13 | 5 | 402 | 0.078 | 1.33 | 0.096 | 0.096 |
| L33-from13 | 5 | 402 | 0.086 | 1.57 | 0.098 | 0.098 |
| L21-pcs8-res | 5 | 402 | 0.094 | 1.32 | 0.087 | 0.087 |
| L21-pcs8-from13 | 5 | 402 | 0.094 | 1.43 | 0.091 | 0.091 |
| L32-res | 5 | 402 | 0.344 | 1.17 | 0.100 | 0.027 |
| L31-res | 5 | 402 | 0.672 | 1.12 | 0.095 | 0.033 |
| L45-res | 5 | 402 | 0.969 | 0.67 | 0.097 | 0.034 |
| L42-res | 5 | 402 | 1.000 | 0.69 | 0.092 | 0.029 |
| L30-pcs8 | 4 | 256 | 0.035 | 1.45 | 0.092 | 0.092 |
| L36 | 4 | 256 | 0.035 | 1.46 | 0.094 | 0.073 |
| L40 | 4 | 256 | 0.043 | 1.33 | 0.094 | 0.044 |
| L28-pcs8 | 4 | 256 | 0.047 | 1.45 | 0.094 | 0.094 |
| L37 | 4 | 256 | 0.051 | 1.35 | 0.095 | 0.058 |
| L43 | 4 | 256 | 0.051 | 1.3 | 0.097 | 0.067 |
| L27 | 4 | 256 | 0.051 | 1.34 | 0.099 | 0.099 |
| L41 | 4 | 256 | 0.051 | 1.27 | 0.099 | 0.061 |
| L28 | 4 | 256 | 0.055 | 1.39 | 0.091 | 0.051 |
| L31-pcs8 | 4 | 256 | 0.055 | 1.39 | 0.092 | 0.092 |
| L38 | 4 | 256 | 0.055 | 1.31 | 0.097 | 0.057 |
| L34 | 3 | 128 | 0.070 | 1.45 | 0.100 | 0.100 |
| L29 | 3 | 128 | 0.078 | 1.29 | 0.092 | 0.092 |
| L27-pcs8 | 3 | 128 | 0.078 | 1.39 | 0.092 | 0.092 |
| L26-pcs8 | 3 | 128 | 0.086 | 1.35 | 0.093 | 0.051 |
| L35 | 3 | 128 | 0.086 | 1.39 | 0.094 | 0.094 |
| L25-pcs8 | 3 | 128 | 0.086 | 1.29 | 0.095 | 0.041 |
| L25 | 3 | 128 | 0.086 | 1.33 | 0.099 | 0.099 |
| L24-pcs8 | 3 | 128 | 0.102 | 1.21 | 0.094 | 0.041 |
| L18 | 3 | 128 | 0.117 | 1.29 | 0.097 | 0.097 |
| L29-pcs8 | 2 | 64 | 0.078 | 1.42 | 0.090 | 0.090 |
| L22-pcs8 | 2 | 64 | 0.078 | 1.26 | 0.092 | 0.012 |
| L21 | 2 | 64 | 0.078 | 1.17 | 0.096 | 0.096 |
| L17 | 2 | 64 | 0.078 | 1.37 | 0.096 | 0.096 |
| L32-pcs8 | 2 | 64 | 0.078 | 1.38 | 0.097 | 0.097 |
| L33-pcs8 | 2 | 64 | 0.078 | 1.36 | 0.098 | 0.046 |
| L44 | 2 | 64 | 0.078 | 1.2 | 0.098 | 0.074 |
| L39 | 2 | 64 | 0.078 | 1.28 | 0.100 | 0.063 |
| L34-pcs8 | 2 | 64 | 0.094 | 1.39 | 0.092 | 0.030 |
| L35-pcs8 | 2 | 64 | 0.094 | 1.4 | 0.094 | 0.023 |
| L47 | 2 | 64 | 0.094 | 1.28 | 0.094 | 0.082 |
| L24 | 2 | 64 | 0.094 | 1.29 | 0.095 | 0.095 |
| L23 | 2 | 64 | 0.094 | 1.24 | 0.096 | 0.096 |
| L22 | 2 | 64 | 0.109 | 1.23 | 0.092 | 0.092 |
| L46 | 2 | 64 | 0.125 | 1.26 | 0.098 | 0.064 |
| L20 | 1 | 32 | 0.250 | 1.21 | 0.090 | 0.090 |
| L20-pcs8 | 1 | 32 | 0.281 | 1.38 | 0.097 | 0.061 |
| L19 | 1 | 32 | 0.312 | 1.22 | 0.090 | 0.090 |
| L17-pcs8 | 1 | 32 | 0.344 | 1.31 | 0.093 | 0.054 |
| L18-pcs8 | 1 | 32 | 0.344 | 1.26 | 0.097 | 0.026 |
| L23-pcs8 | 1 | 32 | 0.438 | 1.11 | 0.098 | 0.026 |
| layer-pcs8-from10-to46-mm | 1 | 32 | 0.531 | 1.15 | 0.099 | 0.099 |
| layer-pcs8-mm | 1 | 32 | 0.531 | 1.1 | 0.100 | 0.100 |
| L36-pcs8 | 1 | 32 | 0.562 | 1.19 | 0.094 | 0.034 |
| L19-pcs8 | 1 | 32 | 0.594 | 1.27 | 0.090 | 0.029 |
| L16-pcs8 | 1 | 32 | 0.719 | 1.29 | 0.088 | 0.088 |
| L16 | 1 | 32 | 0.781 | 1.28 | 0.099 | 0.099 |
| L37-pcs8 | 1 | 32 | 0.844 | 1.06 | 0.095 | 0.021 |
| L38-pcs8 | 1 | 32 | 0.844 | 1.05 | 0.095 | 0.020 |
| L44-pcs8 | 1 | 32 | 0.906 | 1.28 | 0.098 | 0.052 |
| L40-pcs8 | 1 | 32 | 0.938 | 1.14 | 0.100 | 0.013 |
| L43-pcs8 | 1 | 32 | 0.969 | 1.19 | 0.093 | 0.024 |
| L47-pcs8 | 1 | 32 | 0.969 | 1.16 | 0.095 | 0.038 |
| L41-pcs8 | 1 | 32 | 0.969 | 1.19 | 0.096 | 0.015 |
| L45-pcs8 | 1 | 32 | 0.969 | 1.22 | 0.097 | 0.023 |
| L42-pcs8 | 1 | 32 | 0.969 | 1.25 | 0.097 | 0.019 |
| L39-pcs8 | 1 | 32 | 0.969 | 1.07 | 0.099 | 0.018 |
| layer-pcs8 | 1 | 32 | 0.969 | 1.18 | 0.099 | 0.099 |
| layer-pcs8-from10-to46 | 1 | 32 | 0.969 | 1.22 | 0.099 | 0.099 |
| L46-pcs8 | 1 | 32 | 0.969 | 1.17 | 0.100 | 0.026 |
| layer | 1 | 32 | 1.000 | 0.48 | 0.095 | 0.058 |

</details>
