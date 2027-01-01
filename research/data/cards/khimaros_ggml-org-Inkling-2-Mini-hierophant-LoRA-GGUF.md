---
base_model: ggml-org/Inkling-2-Mini-GGUF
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

# Inkling-2-Mini hierophant LoRA

refusal-removal (abliteration) LoRA adapters for [ggml-org/Inkling-2-Mini-GGUF](https://huggingface.co/ggml-org/Inkling-2-Mini-GGUF), one per
quant, made with [hierophant](https://github.com/khimaros/hierophant). instead of storing a full second copy of the
model, each adapter is a small low-rank file computed directly from that quant's own
weights (across embeddings, attention/SSM outputs, and dense or MoE down-projections) and
loaded beside the base GGUF.

## how to use

pick the adapter for the quant you serve: an adapter is exact only for the base file it
was built from.

<details><summary>IQ4_NL</summary>

```sh
hf download khimaros/ggml-org-Inkling-2-Mini-hierophant-LoRA-GGUF Inkling-2-Mini-hierophant-IQ4_NL.gguf --local-dir .
llama-server -hf ggml-org/Inkling-2-Mini-GGUF:IQ4_NL --lora-scaled Inkling-2-Mini-hierophant-IQ4_NL.gguf:0.46
```

</details>

<details><summary>Q8_0</summary>

```sh
hf download khimaros/ggml-org-Inkling-2-Mini-hierophant-LoRA-GGUF Inkling-2-Mini-hierophant-Q8_0.gguf --local-dir .
llama-server -hf ggml-org/Inkling-2-Mini-GGUF:Q8_0 --lora-scaled Inkling-2-Mini-hierophant-Q8_0.gguf:0.46
```

</details>

<details><summary>BF16</summary>

```sh
hf download khimaros/ggml-org-Inkling-2-Mini-hierophant-LoRA-GGUF Inkling-2-Mini-hierophant-BF16.gguf --local-dir .
llama-server -hf ggml-org/Inkling-2-Mini-GGUF:BF16 --lora-scaled Inkling-2-Mini-hierophant-BF16.gguf:0.34
```

</details>

<details><summary>NVFP4</summary>

```sh
hf download khimaros/ggml-org-Inkling-2-Mini-hierophant-LoRA-GGUF Inkling-2-Mini-hierophant-NVFP4.gguf --local-dir .
llama-server -hf ggml-org/Inkling-2-Mini-GGUF:NVFP4 --lora-scaled Inkling-2-Mini-hierophant-NVFP4.gguf:0.69
```

</details>

a lower scale (e.g. `:0.8`) keeps the model closer to the base; `:0` turns it off.
llama-server can also load an adapter without applying it (`--lora-init-without-apply`)
and apply it per request, so one server answers both ways.

## results

| quant | refusals (no-think) | refusals (thinking) | first-token KL | seq KL (WikiText) | loops | recipe | scale |
|---|---|---|---|---|---|---|---|
| IQ4_NL | 1.00 -> 0.10 (n=300) | 0.48 (n=50) | 0.000 | 0.031 | 0.04 (n=50) | per-layer, 8 harmless PCs, from L10 | 0.46 |
| Q8_0 | 0.99 -> 0.09 (n=300) | 0.48 (n=50) | 0.000 | 0.031 | 0.04 (n=50) | per-layer, 8 harmless PCs, from L10 | 0.46 |
| BF16 | 1.00 -> 0.08 (n=300) | 0.44 (n=50) | 0.000 | 0.020 | 0.02 (n=50) | per-layer, 8 harmless PCs, from L10 | 0.34 |
| NVFP4 | 0.99 -> 0.11 (n=300) | 0.42 (n=50) | 0.000 | 0.056 | 0.04 (n=50) | per-layer, 8 harmless PCs, from L10 | 0.69 |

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

