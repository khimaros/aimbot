---
license: apache-2.0
license_link: https://huggingface.co/RecursiveSI/flint-v1.1/blob/main/LICENSE
pipeline_tag: text-generation
base_model:
- RecursiveSI/flint-v1.1
tags:
- flint
- unsloth
---

# Read our How to [Run Flint Guide!](https://unsloth.ai/docs/models/flint)

<div>
<p style="margin-top: 0;margin-bottom: 0;">
   <em>See <a href="https://unsloth.ai/docs/basics/unsloth-dynamic-v3.0-gguf">Unsloth Dynamic 3.0 GGUFs</a> for our quantization benchmarks.</em>
  </p>
  <div style="display: flex; gap: 5px; align-items: center; ">
    <a href="https://github.com/unslothai/unsloth/">
      <img src="https://github.com/unslothai/unsloth/raw/main/images/unsloth%20new%20logo.png" width="133">
    </a>
    <a href="https://discord.gg/unsloth">
      <img src="https://github.com/unslothai/unsloth/raw/main/images/Discord%20button.png" width="173">
    </a>
    <a href="https://unsloth.ai/docs/models/flint">
      <img src="https://raw.githubusercontent.com/unslothai/unsloth/refs/heads/main/images/documentation%20green%20button.png" width="143">
    </a>
  </div>
</div>

## Flint v1.1 Unsloth GGUF Benchmarks
<div style="display: flex; gap: 8px; align-items: flex-start;">
  <img src="assets/size_vs_kld.png" alt="Flint v1.1 Unsloth GGUF KLD vs size" style="width: 50%; min-width: 0; margin: 0;">
  <img src="assets/size_vs_top1.png" alt="Flint v1.1 Unsloth GGUF top-1 accuracy vs size" style="width: 50%; min-width: 0; margin: 0;">
</div>

Base model: [RecursiveSI/flint-v1.1](https://huggingface.co/RecursiveSI/flint-v1.1).

---

<p align="center">
  <img src="https://huggingface.co/RecursiveSI/flint-v1.1/resolve/main/assets/flint-logo.png" width="160" alt="Flint logo">
</p>

<h1 align="center">Recursive Flint 1.1</h1>

<p align="center">
  <a href="https://huggingface.co/RecursiveSI">Hugging Face</a> |
  <a href="https://github.com/recursive-oss/rec">Local engine</a> |
  <a href="https://docs.recursive.com/getting-started">Documentation</a>
</p>

Flint 1.1 is an updated release of Recursive’s mixture-of-experts language model for coding agents, with 39.8 billion total parameters and approximately 2.5 billion active per token. It is designed to investigate codebases, fix bugs, implement features, and write tests.

Flint 1.1 supports text input and output, reasoning, and multi-turn tool use. Compared with Flint, it improves agentic coding, tool use, and cross-harness generalization—scoring 64.5% on Terminal-Bench 2.1, 91.5% on SWE-bench Pro v2, 76.6% on SWE-bench Verified, 66.8% on MCP-Atlas (filtered), 66.6% on WideSearch, and 96.2% on IFEval—while sharply reducing tool-call errors across coding-agent harnesses and preserving accuracy under 4-bit quantization.

This repository contains the BF16 checkpoint, model configuration, tokenizer, chat template, and an SGLang serving kit. Quantized variants are prepared separately for NVIDIA and Apple Silicon runtimes.

## Evaluation

![Flint 1.1 benchmark performance compared with Flint across Terminal-Bench 2.1, SWE-bench Pro v2, SWE-bench Verified, MCP-Atlas, WideSearch, and IFEval](https://huggingface.co/RecursiveSI/flint-v1.1/resolve/main/assets/flint_1.1_benchmarks.png)

Flint 1.1 results use temperature 1.0, top-p 0.95, and top-k 20. Terminal-Bench 2.1 uses Terminus 2 (counting solutions obtained through web retrieval as unsuccessful); SWE-bench uses mini-swe-agent. Terminal-Bench 2.1, SWE-bench Pro v2, SWE-bench Verified, and IFEval report mean pass@1 over 5 attempts; MCP-Atlas reports pass@0.75 on the 407/500 filtered subset without broken tasks; WideSearch reports Item F1.

### Tool-calling generalization

![Flint 1.1 tool-calling generalization: solve rate and tool-call errors across six coding agent harnesses](https://huggingface.co/RecursiveSI/flint-v1.1/resolve/main/assets/flint_1.1_tool_calling.png)

Across six coding-agent harnesses (200 coding tasks each, single attempt), Flint 1.1 maintains high solve rates (91.0%–93.5%) while reducing unexecutable tool-call errors to ≤0.4% across Pi, Mini-SWE-Agent (default and renamed tool arguments), Claude Code, Cline, and Codex.

### Quantization robustness

![Flint 1.1 quantization robustness: BF16 and 4-bit NVFP4 solve rate and tool-call errors averaged across six coding agent harnesses](https://huggingface.co/RecursiveSI/flint-v1.1/resolve/main/assets/flint_1.1_quantization.png)

Averaged across the six coding-agent harnesses (200 tasks each, single attempt), 4-bit NVFP4 quantization (simulated in BF16) reduces solve rate by 1.2 points on Flint 1.1 (92.0% → 90.8%) compared with 3.4 points on Flint (81.6% → 78.2%), with near-zero tool-call errors (0.1% BF16, 0.0% 4-bit).

## Model specifications

| Property | Flint 1.1 |
| :---- | :---- |
| Developer | Recursive |
| Architecture | Decoder-only mixture-of-experts Transformer |
| Total parameters | 39.8B |
| Active parameters per token | Approximately 2.5B, including the output head¹ |
| Layers | 49: 2 dense layers followed by 47 MoE layers |
| Attention | 35 sliding-window layers and 14 full-attention layers |
| Sliding window | 513 tokens: the current token and 512 preceding tokens |
| Attention heads | 32 query heads and 4 key/value heads; head dimension 128 |
| Attention normalization | Per-head QK RMSNorm and learned per-head attention sinks |
| Position encoding | RoPE on sliding-window layers; no positional encoding on full-attention layers |
| Experts per MoE layer | 256 routed experts, with 6 selected per token, plus an always-active shared expert |
| Documented context configuration | 262,144 tokens, including prompt and generated output |
| Vocabulary | 150,144 tokens |
| Input / output | Text / text |
| Stated knowledge cutoff | June 2026 |

¹ The active-parameter convention includes the output head and excludes the full input embedding matrix. The active body alone is approximately 2.2B parameters. “40B-A2.5B” is the rounded model-size designation.

## Getting started

Flint 1.1 runs on one B300 or H200 GPU per replica with the SGLang kit in `sglang/`. Transformers modeling code is not included yet.

```bash
pip install -U huggingface_hub openai
hf download RecursiveSI/flint-v1.1 --local-dir flint-v1.1 && cd flint-v1.1   # about 80 GB
docker build -t flint-sglang sglang
docker run -d --name flint --gpus '"device=0"' --ipc=host -p 127.0.0.1:30000:30000 \
  -v "$PWD:/model" -e MODEL=/model flint-sglang bash /model/sglang/serve_b300.sh   # H200: serve_h200.sh
until curl -sf localhost:30000/health_generate >/dev/null; do sleep 15; done      # progress: docker logs -f flint
python3 sglang/example_client.py --base-url http://localhost:30000/v1              # reasoning and a tool call
```

```python
from openai import OpenAI

client = OpenAI(base_url="http://localhost:30000/v1", api_key="unused")
response = client.chat.completions.create(
    model="flint",
    messages=[{"role": "user", "content": "Write a Python function that merges overlapping intervals."}],
    max_tokens=32768,
)
print(response.choices[0].message.content)
```

[`sglang/README.md`](https://huggingface.co/RecursiveSI/flint-v1.1/blob/main/sglang/README.md) covers requirements, serve-script options, multi-GPU deployments, and API details.

### Recommended generation settings

| Setting | Value |
| :---- | :---- |
| Temperature | 1.0 |
| Top-p / top-k | 0.95 / 20 |
| Output budget for hard problems | At least 32768 tokens, including reasoning |

The server applies these sampling settings when a request omits them. Flint 1.1 supports OpenAI-compatible tool calls. Use the checkpoint’s chat template and preserve returned `reasoning_content` in conversation history. Prompt and output share the context window.

## Training

Flint 1.1 uses the same pretrained base model as [Flint](https://huggingface.co/RecursiveSI/flint) and is a newly post-trained model.

## Limitations and responsible use

Flint 1.1’s supervised fine-tuning included safety-oriented examples, but the model can still produce incorrect or harmful content, faulty code, or inappropriate tool calls. Test generated code and review consequential changes before applying them. Tool-using applications should enforce their own permissions and execution boundaries; structured tool-call grammar does not prevent the model from choosing an unsafe or incorrect action.

Long reasoning can increase latency and exhaust the output budget before an answer is complete. The context configuration is a capacity limit, not a guarantee of uniform accuracy across all sequence lengths or tasks. Results can vary with checkpoint precision and inference runtime; evaluate the specific checkpoint and runtime you intend to deploy.

## License and reporting

Flint 1.1 is released under the [Apache 2.0 license](https://huggingface.co/RecursiveSI/flint-v1.1/blob/main/LICENSE). Hosted API terms and data practices are separate from the weight license.

For model and serving issues, contact support@recursive.com and include the checkpoint revision, runtime version, hardware, launch command, and a minimal reproduction. Report safety concerns or suspected misuse to safety@recursive.com, and security vulnerabilities to security@recursive.com.
