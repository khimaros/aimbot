---
license: mit
---

<p align="center">
    <img src="https://mdn.alipayobjects.com/huamei_qa8qxu/afts/img/A*4QxcQrBlTiAAAAAAQXAAAAgAemJ7AQ/original" width="100"/>
</p>
<p align="center">🤗 <a href="https://huggingface.co/inclusionAI">Hugging Face</a>&nbsp;&nbsp; | &nbsp;&nbsp;🤖 <a href="https://modelscope.cn/models/inclusionAI/Ling-3.2-flash">ModelScope</a>&nbsp;&nbsp; | &nbsp;&nbsp;🐙 <a href="https://computrix.ai/sg/models/modelservice-1793847516851001818">Computrix</a>&nbsp;&nbsp;</p>

## Introduction

We introduce **Ling-3.2-flash**, a native multimodal mixture-of-experts model with 560B total parameters and 25B active per token. It supports text, image, and video inputs in a 1M-token context window. On **DeepSWE**, Ling-3.2-flash solves **72.1%** of multi-step engineering tasks in existing codebases, up from 59.7% for [**Ling-3.1-flash-1019**](https://huggingface.co/inclusionAI/Ling-3.1-flash-1019). It also completes **19.1%** of the terminal-based scientific workflows on **Terminal-Bench-Science 0.1**, more than four times the earlier model’s 4.3% pass rate. Its overall **Artificial Analysis Intelligence Index v5.0.2** score rises from 30 to **33**.

Ling-3.2-flash is also stronger at working with long professional documents. On **GDP.pdf**, it meets every requirement of a task nearly twice as often as its predecessor, with the all-pass rate rising from 12.6% to **24.8%**. Extracting text, tables, and formulas from document pages is another strength. It scores **92.1** on **OmniDocBench 1.5**, the highest of the seven models in our comparison. On **AA-Briefcase v1.1**, where agents turn source files into spreadsheets, presentations, and memos, Ling-3.2-flash earns an Elo rating of **1,534**, compared with **1,448** for GLM-5.3-Flash (max effort).

<img src="https://intranetproxy.alipay.com/skylark/lark/0/2026/png/308395/1796640519352-111b8cb2-b345-4754-aa49-aa9bf83d0d66.png" alt="Ling-3.2-flash language benchmark results" width="889" style="max-width: 100%; height: auto;" />

<img src="https://intranetproxy.alipay.com/skylark/lark/0/2026/png/308395/1796640534662-7257673f-f631-4e64-95ff-89ddcb881d65.png" alt="Ling-3.2-flash vision-language benchmark results" width="877" style="max-width: 100%; height: auto;" />

## Model Overview

The model summary information and architecture diagram are as follows:

<div align="center">
<table align="center" style="display: table; width: auto; margin: 0 auto;">
  <thead>
    <tr><th>Architecture</th><th>Hybrid-linear MoE</th></tr>
  </thead>
  <tbody>
    <tr><td>Parameter Scale</td><td>Total 560B, Activated 25B</td></tr>
    <tr><td>Transformer Layers</td><td>63 KDA + 9 Gated MLA (7:1)</td></tr>
    <tr><td>Number of Dense Layers</td><td>4</td></tr>
    <tr><td>Number of Routed Experts</td><td>512</td></tr>
    <tr><td>Number of Shared Experts</td><td>1</td></tr>
    <tr><td>Number of Activated Experts</td><td>8</td></tr>
    <tr><td>Attention Heads</td><td>64</td></tr>
    <tr><td>Hidden Size</td><td>4096</td></tr>
    <tr><td>Expert Intermediate Size</td><td>1280</td></tr>
    <tr><td>Dense Intermediate Size</td><td>10240</td></tr>
    <tr><td>Vocabulary Size</td><td>157184</td></tr>
  </tbody>
</table>
</div>

<img src="https://intranetproxy.alipay.com/skylark/lark/0/2026/png/308395/1796638586511-cbbd0dd5-b444-40ab-b631-e88827f17471.png" alt="Ling-3.2-flash architecture" style="max-width: 100%; height: auto;" />

## Quickstart

Multi-token prediction (MTP) is disabled by default during inference, but the checkpoint still includes the MTP weights.

### SGLang

The hardware- and recipe-specific launch matrix (FP8 × Low-Latency / High-Throughput), with a live command generator and verified configurations, lives in the SGLang cookbook:

**Cookbook:** [<font>https://docs.sglang.io/cookbook/autoregressive/InclusionAI/Ling-3.2-flash</font>](https://docs.sglang.io/cookbook/autoregressive/InclusionAI/Ling-3.2-flash)

#### Install SGLang

```bash
docker pull lmsysorg/sglang:ling-3.2-flash
```

#### Run Inference

Recommended recipe with 1M context (YaRN), on 8× 141GB-class GPUs (H20-3e / H200) or 4-GPU Blackwell nodes (B300 / GB300):

```bash
docker run --rm --gpus all --ipc=host --shm-size 32g \
  -p 30000:30000 \
  -e HF_TOKEN=<your-hf-token> \
  lmsysorg/sglang:ling-3.2-flash \
  env SGLANG_ALLOW_OVERWRITE_LONGER_CONTEXT_LEN=1 \
  python3 -m sglang.launch_server \
    --model-path inclusionAI/Ling-3.2-flash \
    --tp 8 \
    --context-length 1048576 \
    --json-model-override-args '{"text_config":{"max_position_embeddings":1048576,"rope_parameters":{"rope_type":"yarn","factor":4.0,"original_max_position_embeddings":262144,"partial_rotary_factor":0.5,"rope_theta":6000000,"mscale":1,"mscale_all_dim":0,"mrope_section":[8,12,12],"video_rope":true}}}' \
    --trust-remote-code \
    --reasoning-parser auto \
    --tool-call-parser auto \
    --host 0.0.0.0 \
    --port 30000
```

On 80GB cards (H100 / H800), scale out to `--tp 8`. The reasoning and tool-call parsers resolve automatically to `ling3` from the chat template; you can also set them explicitly with `--reasoning-parser ling3 --tool-call-parser ling3`.

**Client**

Thinking is enabled by default by the chat template; disable it per request with `"chat_template_kwargs": {"enable_thinking": false}`. Recommended sampling: `temperature=1.0`, `top_p=0.95`, `top_k=20` (per `generation_config.json`).

```bash
curl -s http://localhost:30000/v1/chat/completions \
  -H 'Content-Type: application/json' \
  -d '{
    "model": "inclusionAI/Ling-3.2-flash",
    "messages": [
      {
        "role": "user",
        "content": [
          {"type": "image_url", "image_url": {"url": "https://example.com/image.png"}},
          {"type": "text", "text": "Describe this image in one sentence."}
        ]
      }
    ],
    "stream": true,
    "temperature": 1.0,
    "top_k": 20,
    "top_p": 0.95
  }'
```

Video input uses `{"type": "video_url", "video_url": {"url": "..."}}` in the same message shape.

### vLLM

#### Environment Preparation

```bash
pip install uv

uv venv ~/my_ling_env

source ~/my_ling_env/bin/activate

git clone https://github.com/vllm-project/vllm.git

cd vllm

VLLM_USE_PRECOMPILED=1 uv pip install --editable . --torch-backend=auto
```

#### Run Inference

**Server**

```bash
vllm serve "$MODEL_PATH" \
    --port "$PORT" \
    --trust-remote-code \
    --served-model-name auto \
    --tensor-parallel-size 8 \
    --gpu-memory-utilization 0.85 \
    --enable-prefix-caching \
    --enable-auto-tool-choice \
    --tool-call-parser ling3 \
    --reasoning-parser ling3 \
    --hf-overrides '{
      "text_config": {
        "max_position_embeddings": 1048576,
        "rope_parameters": {
          "rope_type": "yarn",
          "factor": 4.0,
          "original_max_position_embeddings": 262144,
          "rope_theta": 6000000,
          "partial_rotary_factor": 0.5,
          "mrope_section": [8, 12, 12],
          "mscale": 1.0,
          "mscale_all_dim": 0.0
        }
      }
    }' \
    --max-model-len 1048576
```

**Client**

Thinking is enabled by default by the chat template; disable it per request with `"chat_template_kwargs": {"enable_thinking": false}`. Recommended sampling: `temperature=1.0`, `top_p=0.95`, `top_k=20` (per `generation_config.json`).

```bash
curl -s http://${MASTER_IP}:${PORT}/v1/chat/completions \
  -H 'Content-Type: application/json' \
  -d '{
    "model": "auto",
    "messages": [
      {
        "role": "user",
        "content": [
          {"type": "image_url", "image_url": {"url": "https://example.com/image.png"}},
          {"type": "text", "text": "Describe this image in one sentence."}
        ]
      }
    ],
    "stream": true,
    "temperature": 1.0,
    "top_k": 20,
    "top_p": 0.95
  }'
```

Video input uses `{"type": "video_url", "video_url": {"url": "..."}}` in the same message shape.