---
license: openmdw-1.1
base_model: nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16
base_model_relation: quantized
library_name: gguf
pipeline_tag: text-classification
language:
  - en
  - multilingual
tags:
  - gguf
  - llama.cpp
  - nemotron-3.5
  - decision-model
  - system-one
  - classification
---
# NVIDIA-Nemotron-3.5-Decision-8B GGUF

GGUF files of [nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16](https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16)
for [llama.cpp](https://github.com/ggml-org/llama.cpp). This is an unofficial community conversion, not affiliated
with NVIDIA.

**This is a decision model, not a chat model.** Give it a `state` and typed questions, and it returns a probability
for each option. Use llama.cpp's `POST /v1/systemone` endpoint, not chat completions.

## Files

| File | Type | Size | Notes |
|---|---|---:|---|
| `NVIDIA-Nemotron-3.5-Decision-8B-BF16.gguf` | BF16 | 16.99 GB | Not quantized |
| `NVIDIA-Nemotron-3.5-Decision-8B-Q8_0.gguf` | Q8_0 | 9.03 GB | 8-bit, suggested default |
| `NVIDIA-Nemotron-3.5-Decision-8B-Q6_K.gguf` | Q6_K | 6.97 GB | 6-bit |
| `NVIDIA-Nemotron-3.5-Decision-8B-Q5_K_M.gguf` | Q5_K_M | 6.06 GB | 5-bit |
| `NVIDIA-Nemotron-3.5-Decision-8B-Q4_K_M.gguf` | Q4_K_M | 5.20 GB | 4-bit, smallest |

Start with `Q8_0`: in our test it matched BF16's accuracy at about half the size
([results](#quants-compared-with-bf16)). `SHA256SUMS` lists the checksums.

## Run

You need llama.cpp **b13263 or later**, the first build with support for this model.

```bash
llama-server -hf dbirks/NVIDIA-Nemotron-3.5-Decision-8B-GGUF:Q8_0 \
  -ngl 999 --ctx-size 16384 --parallel 1 --batch-size 16384 --ubatch-size 16384
```

Attention is bidirectional, so the whole prompt must fit in one `--ubatch-size`. Raise it, with `--batch-size` and
`--ctx-size`, for longer inputs.

```bash
curl http://127.0.0.1:8080/v1/systemone -H 'Content-Type: application/json' -d '{
  "state": {"ticket": "The service is down."},
  "questions": {
    "team": {
      "type": "choice",
      "instructions": "Which team should handle this ticket?",
      "criteria": {"billing": "Payments and invoices", "operations": "Service outages"}
    },
    "urgent": {"type": "noul", "instructions": "Does the ticket need urgent attention?"},
    "severity": {
      "type": "score",
      "instructions": "How severe is the service impact?",
      "criteria": ["Low impact", "Degraded service", "Service unavailable"]
    }
  }
}'
```

Read `answers.team.choice`, `answers.urgent.noul` (the probability of yes) and `answers.severity.score` (the expected
level, counted from 0).

## Quants compared with BF16

**`Q8_0` scored the same as BF16 and picked the same answer on 99.25% of decisions.** The smaller quants change more
answers, and their probabilities move further.

| File | Accuracy | Same answer as BF16 | Changed answers | Mean probability change | p99 | Largest | Median time per case |
|---|---:|---:|---:|---:|---:|---:|---:|
| BF16 | 68.10% | reference | – | – | – | – | 508 ms |
| **Q8_0** | **68.10%** | **99.25%** | 15 | 0.006 | 0.033 | 0.096 | 511 ms |
| Q6_K | 67.90% | 98.35% | 33 | 0.012 | 0.070 | 0.135 | 964 ms |
| Q5_K_M | 68.00% | 97.30% | 54 | 0.020 | 0.118 | 0.181 | 628 ms |
| Q4_K_M | 67.35% | 95.25% | 95 | 0.037 | 0.190 | 0.646 | 622 ms |

- **Accuracy alone hides the difference.** Every quant's accuracy gap to BF16 is within sampling error (paired 95%
  bootstrap interval by case; for Q4_K_M it is -1.65 to +0.15 points). The changed answers and probability shifts show
  the quantization loss more clearly.
- **If you act on a probability threshold, prefer `Q8_0`.** One Q4_K_M probability moved by 0.65.
- **Smaller was not faster here.** On this GPU Q8_0 matched BF16, and Q6_K took almost twice as long. Other hardware may
  differ.

| File | KL from gold | Brier | ECE | KL from BF16 |
|---|---:|---:|---:|---:|
| BF16 | 0.672 | 0.203 | 0.127 | reference |
| Q8_0 | 0.672 | 0.204 | 0.124 | 0.0003 |
| Q6_K | 0.671 | 0.203 | 0.127 | 0.0011 |
| Q5_K_M | 0.678 | 0.206 | 0.127 | 0.0033 |
| Q4_K_M | 0.667 | 0.202 | 0.129 | 0.0114 |

**Test:** the `test` split of [LocalLLaMA/typed-decisions](https://huggingface.co/datasets/LocalLLaMA/typed-decisions)
at revision `fab1839a`: 400 cases with five questions each, 2,000 decisions, zero-shot. Scores use the formulas in the
dataset's own script. llama.cpp's `noul` probability was expanded to true and false first. "Probability change" is the
largest change on any option of a decision. The server was llama.cpp b13326 (ROCm) on one Radeon AI PRO R9700, with one
request at a time. A second BF16 run gave identical answers and probabilities.

**Limits:** this is one synthetic English dataset with short inputs. We ran it ourselves and did not submit it to the
dataset's leaderboard. Check a quant on your own decisions before you rely on it.

## How these were made

1. Source: `nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16` at revision `23d5cfcfa6df559b92b1d4be81c7d980055f829e`.
2. Converted to BF16 GGUF with `convert_hf_to_gguf.py --outtype bf16` from llama.cpp b13326.
3. Quantized from that file with `llama-quantize` from the same build, using the default tensor types.
   **No importance matrix** was used.

## Credits and license

- Model: NVIDIA, under the [OpenMDW License Agreement 1.1](LICENSE).
- NVIDIA built it from [Nemotron-Labs-Diffusion-8B](https://huggingface.co/nvidia/Nemotron-Labs-Diffusion-8B), which
  traces back to [Ministral-3-8B-Instruct-2512](https://huggingface.co/mistralai/Ministral-3-8B-Instruct-2512-BF16)
  by Mistral AI. [NOTICE](NOTICE) has the upstream notices.
- Conversion, quantization and the decision endpoint: [llama.cpp](https://github.com/ggml-org/llama.cpp).

`LICENSE` and `NOTICE` are unmodified copies from the source repository. See the
[original model card](https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16) for intended use,
limitations and evaluation details.
