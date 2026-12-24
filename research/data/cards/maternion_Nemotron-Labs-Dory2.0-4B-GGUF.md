---
library_name: llama.cpp
license: other
license_name: openmdw-1.1
license_link: https://openmdw.ai/license/1-1/
pipeline_tag: text-generation
language:
- en
tags:
- nvidia
- gguf
- nemotron-labs
- dory
datasets:
- nvidia/nemotron-post-training-v3
- nvidia/nemotron-pre-training-datasets
track_downloads: true
base_model:
- nvidia/NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16
base_model_relation: quantized
---

# NVIDIA-Nemotron-Labs-Dory2.0-4B-GGUF - Dynamic Quants

<div align="center" style="line-height: 1;">
  <a href="https://developer.nvidia.com/nemotron" target="_blank" style="margin: 2px;">
    <img alt="Homepage" src="https://img.shields.io/badge/🏠Nemotron Developer Page-Learn More Here!-536af5?color=76B900&logoColor=white" style="display: inline-block; vertical-align: middle;"/>
  </a>
  <a href="https://discord.gg/9xpKQtVvrk" target="_blank" style="margin: 2px;">
    <img alt="Discord" src="https://img.shields.io/badge/Discord-NVIDIA%20AI%20Developer-7289da?logo=discord&logoColor=white&color=7289da" style="display: inline-block; vertical-align: middle;"/>
  </a>
</div>

<div style="text-align: center; line-height: 1;">
  <a href="https://openmdw.ai/license/1-1/" style="margin: 2px;">
    <img alt="License" src="https://img.shields.io/badge/License-OpenMDW--1.1-f5de53" style="display: inline-block; vertical-align: middle;"/>
  </a>
</div>

| File Name | Size | KLD |
|---|---:|---:|
| NVIDIA-Nemotron-Labs-Dory2.0-4B-Q4_K_M.gguf | 2.76 GB | 0.019090 |
| NVIDIA-Nemotron-Labs-Dory2.0-4B-Q4_K_XL.gguf | 2.91 GB | 0.014528 |
| NVIDIA-Nemotron-Labs-Dory2.0-4B-Q5_K_S.gguf | 3.08 GB | 0.008344 |
| NVIDIA-Nemotron-Labs-Dory2.0-4B-Q5_K_M.gguf | 3.24 GB | 0.006409 |
| NVIDIA-Nemotron-Labs-Dory2.0-4B-Q6_K_XL.gguf | 3.62 GB | 0.003232 |
| NVIDIA-Nemotron-Labs-Dory2.0-4B-Q8_K_XL.gguf | 4.40 GB | 0.001032 |
| NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16.gguf | 8.24 GB | 0 (reference) |

KLD measured against the BF16 base at 4 loops on wikitext-2 (100 × 512-token chunks); quant layouts are per-tensor measured-error allocations from the dynq ladder campaign.

![image](https://cdn-uploads.huggingface.co/production/uploads/6890cfc61cb75b5d76290806/8q3tZaa28CqP_j3cAiYpj.png)

---

<div align="center">
  <img src="dory_logo.jpeg" alt="Dory logo" width="400">
</div>

## Model Summary

| | |
|:---|:---|
| **Total Parameters** | 4B |
| **Architecture** | Looped hybrid gated delta product (GDP) language model |
| **Precision** | BF16 (GGUF) |
| **Context Length** | Up to 256K tokens |
| **Supported Languages** | English |
| **Best For** | General-purpose reasoning on a small footprint |
| **License** | [OpenMDW License Agreement, version 1.1](https://raw.githubusercontent.com/OpenMDW/OpenMDW/refs/heads/main/1.1/LICENSE.OpenMDW-1.1) |
| **Release Date** | December 22, 2026 |

<!--
**Data Freshness:**

* The pre-training data has a cutoff date of TODO.
* The post-training data has a cutoff date of TODO.
-->

> *This is the BF16 GGUF version of [NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16](https://huggingface.co/nvidia/NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16) for llama.cpp.*

**NVIDIA-Nemotron-Labs-Dory2.0-4B-GGUF** is a 4B-parameter looped language model developed by NVIDIA. Built on a hybrid Gated DeltaProduct (GDP) and attention architecture and trained with Elastic Latent Recurrence, Dory2.0 scales inference compute by repeatedly applying a shared block of layers, increasing computation per token without adding parameters. The loop count can be adjusted during inference, allowing a single checkpoint to serve different compute budgets. In our evaluations, additional loops improve reasoning accuracy while reducing the number of generated tokens, enabling Dory2.0 to compete with substantially larger models. This model is ready for commercial or non-commercial use.

**Blog:** [Dory2.0 4B: A Looped Language Model That Teaches Itself](https://research.nvidia.com/labs/nemotron/dory2.0/)

**Paper:** [One Model to Loop Them All: Elastic Latent Recurrence for Language Models](https://arxiv.org/abs/2610.12582)

<div align="center">
  <img src="./dory_arch_overview.png" alt="Dory2.0 architecture: token embedding, a 14-layer input block, a 24-layer shared block run k times, a 14-layer output block and the LM head" width="800">
  <br>
  <em>Dory2.0 Architecture. The shared recurrent block runs k times, with k from 1 to 4 chosen per request. Each loop adds back the input block's output h<sup>in</sup> and receives loop conditioning c<sub>i</sub>, which encodes its position and the loop budget.</em>
</div>

## Highlights

* **Elastic Inference Compute:** Adjust the loop count per request to balance accuracy and compute using a single checkpoint, without retraining or switching models. From one to four loops, AIME25 rises from 74.8 to 94.6 and SWE-bench Verified from 47.1 to 65.5.
* **Strong Accuracy at 4B:** At four loops, Dory2.0-4B achieves the highest score among the compared models on τ³-Banking, AIME25, AIME26, IMO-AnswerBench and AA-LCR, including models with substantially more parameters (see [Benchmarks](#benchmarks)).
* **Token-Efficient Reasoning:** With looping, the model needs fewer generated tokens to solve a task. Extra computation per token goes into thinking in latent space rather than into longer outputs.
* **Lower Cost per Solved Task:** Shorter outputs and higher task completion rates can offset the additional computation per token. At two loops, Dory2.0 reduces the cost per solved task on most of the benchmarks compared with one loop.
* **Memory-Efficient Looping:** Dory2.0 supports last-loop key-value (KV) caching, which keeps a single cache per recurrent attention layer. When enabled, attention KV memory stays at the one-loop footprint, regardless of the inference loop count.
* **Self-Speculative Decoding:** The same checkpoint drafts tokens at one loop and verifies them at a higher loop count, accelerating decoding without a separate draft model.
* **Multiple Formats:** The model is available in BF16, NVFP4 and GGUF formats.

## License/Terms of Use

**Governing Download Terms:** Use of this model is governed by the [OpenMDW-1.1 model license](https://openmdw.ai/license/1-1/).

## Benchmarks

<div align="center">
  <img src="./dory_benchmark_table.png" alt="Dory2.0-4B benchmark results at K=1 to 4 loops versus Qwen3.5 4B, Qwen3.5 9B, Gemma4 12B, Gemma4 26B-A4B and Qwen3.6 35B-A3B" width="800">
</div>

<details>
<summary>Benchmark numbers as a table</summary>

<table>
  <thead>
    <tr>
      <th rowspan="2" align="left">Category</th>
      <th rowspan="2" align="left">Benchmark</th>
      <th colspan="4" align="center"><div align="center">Dory2.0-4B</div></th>
      <th rowspan="2">Qwen3.5 4B</th>
      <th rowspan="2">Qwen3.5 9B</th>
      <th rowspan="2">Gemma4 12B</th>
      <th rowspan="2">Gemma4 26B-A4B</th>
      <th rowspan="2">Qwen3.6 35B-A3B</th>
    </tr>
    <tr>
      <th>K=1</th>
      <th>K=2</th>
      <th>K=3</th>
      <th>K=4</th>
    </tr>
  </thead>
  <tbody>
    <tr><td rowspan="3">Agentic</td><td>GDPval (knowledge work, Elo)</td><td align="center">651</td><td align="center">878</td><td align="center">941</td><td align="center">943</td><td align="center">424</td><td align="center">546</td><td align="center">657</td><td align="center">752</td><td align="center"><b>987</b></td></tr>
    <tr><td>τ³-Banking</td><td align="center">10.7</td><td align="center">18.4</td><td align="center"><b>20.0</b></td><td align="center">19.7</td><td align="center">5.0</td><td align="center">7.2</td><td align="center">8.6</td><td align="center">13.7</td><td align="center">9.5</td></tr>
    <tr><td>Terminal-Bench 2.1</td><td align="center">14.5</td><td align="center">25.8</td><td align="center">30.8</td><td align="center">30.1</td><td align="center">14.9</td><td align="center">24.2</td><td align="center">24.6</td><td align="center">35.1</td><td align="center"><b>43.4</b></td></tr>
    <tr><td rowspan="2">Knowledge</td><td>HLE (Humanity's Last Exam)</td><td align="center">8.5</td><td align="center">13.7</td><td align="center">15.7</td><td align="center">15.8</td><td align="center">11.3</td><td align="center">15.4</td><td align="center">13.7</td><td align="center">17.8</td><td align="center"><b>19.2</b></td></tr>
    <tr><td>GPQA (graduate-level science)</td><td align="center">65.7</td><td align="center">72.5</td><td align="center">74.6</td><td align="center">75.6</td><td align="center">77.7</td><td align="center">80.9</td><td align="center">73.4</td><td align="center">80.4</td><td align="center"><b>85.4</b></td></tr>
    <tr><td rowspan="3">Math</td><td>AIME25</td><td align="center">74.8</td><td align="center">91.4</td><td align="center">93.2</td><td align="center"><b>94.6</b></td><td align="center">78.3</td><td align="center">86.4</td><td align="center">80.7</td><td align="center">88.5</td><td align="center">92.0</td></tr>
    <tr><td>AIME26</td><td align="center">72.8</td><td align="center">89.6</td><td align="center">91.4</td><td align="center"><b>93.4</b></td><td align="center">80.9</td><td align="center">86.5</td><td align="center">82.3</td><td align="center">87.0</td><td align="center">92.1</td></tr>
    <tr><td>IMO-AnswerBench (olympiad math)</td><td align="center">59.2</td><td align="center">76.6</td><td align="center">81.4</td><td align="center"><b>82.8</b></td><td align="center">65.5</td><td align="center">70.7</td><td align="center">65.6</td><td align="center">76.0</td><td align="center">80.4</td></tr>
    <tr><td rowspan="3">Coding</td><td>SciCode</td><td align="center">20.3</td><td align="center">32.4</td><td align="center">35.2</td><td align="center">35.2</td><td align="center">25.8</td><td align="center">28.2</td><td align="center">37.9</td><td align="center"><b>40.3</b></td><td align="center">37.2</td></tr>
    <tr><td>LiveCodeBench v6</td><td align="center">57.8</td><td align="center">72.8</td><td align="center">76.0</td><td align="center">77.4</td><td align="center">56.7</td><td align="center">66.5</td><td align="center">76.2</td><td align="center"><b>79.9</b></td><td align="center">79.3</td></tr>
    <tr><td>SWE-bench Verified</td><td align="center">47.1</td><td align="center">61.5</td><td align="center">64.1</td><td align="center">65.5</td><td align="center">54.7</td><td align="center">61.0</td><td align="center">47.3</td><td align="center">57.5</td><td align="center"><b>69.9</b></td></tr>
    <tr><td rowspan="1">Instruction following</td><td>IFBench</td><td align="center">67.0</td><td align="center">72.7</td><td align="center">75.3</td><td align="center">76.0</td><td align="center">53.8</td><td align="center">58.9</td><td align="center">73.4</td><td align="center"><b>77.9</b></td><td align="center">57.4</td></tr>
    <tr><td rowspan="1">Long context</td><td>AA-LCR</td><td align="center">57.0</td><td align="center">69.2</td><td align="center">72.2</td><td align="center"><b>73.0</b></td><td align="center">64.7</td><td align="center">68.4</td><td align="center">58.9</td><td align="center">64.6</td><td align="center">68.5</td></tr>
  </tbody>
</table>

</details>

<div align="center">
  <em>Accuracy numbers measured by NVIDIA on the BF16 checkpoint under a consistent harness (NeMo Gym / NeMo Evaluator SDK); each setting is a single run. Bold marks the best score in each row.</em>
</div>

<div align="center">
  <img src="./dory_tokens_reasoning.png" alt="Output token reduction from looping" width="600">
  <br>
  <em>Additional loops improve reasoning accuracy while reducing output length. Compared with one loop, Dory2.0 generates 34%, 42% and 44% fewer output tokens at two, three and four loops, averaged over all benchmarks, with reductions of about 50% on math and agentic tasks.</em>
</div>

<div align="center">
  <img src="./dory_cost_per_solved_task.png" alt="Cost per solved task relative to K=1" width="600">
  <br>
  <em>Shorter outputs and higher task completion rates can offset the additional computation from looping. Cost per solved task combines output length, decode throughput and solve rate, relative to one loop. Values below 1.0× indicate a lower cost. At two loops, Dory2.0 lowers the cost per solved task on 10 of 13 benchmarks, by more than half on SciCode, GDPval and Terminal-Bench 2.1. At four loops, it is lower on six benchmarks.</em>
</div>

<div align="center">
  <img src="./dory_lastloop_kv_cache.png" alt="Last-loop KV caching at four loops" width="600">
  <br>
  <em>Last-loop KV caching keeps attention KV memory at the one-loop footprint, regardless of loop count, with no retraining. By comparison, default per-loop caching uses 2.5× as much attention KV memory at four loops as at one loop. At K=4, last-loop caching retains most of the accuracy gains from looping.</em>
</div>

## **Quick Start Guide**

The model can be served with vLLM (an open-source inference engine) or llama.cpp.

### **vLLM**

**Note:** Dory2.0 support in vLLM is under review in [vllm-project/vllm#69214](https://github.com/vllm-project/vllm/pull/69214). Until it is included in a vLLM release, install vLLM from [`dory2-rebase-20261103`](https://github.com/fladhak/vllm/tree/dory2-rebase-20261103). It adds the Dory2.0 model, per-request loop counts, last-loop KV caching, and self-speculative decoding (`loop_draft`) with prefix caching.

```shell
VLLM_USE_PRECOMPILED=1 \
VLLM_PRECOMPILED_WHEEL_COMMIT=0b5a44fe08c86883a71223ec2920865ca5c1a227 \
pip install "git+https://github.com/fladhak/vllm.git@dory2-rebase-20261103"
```

`VLLM_USE_PRECOMPILED=1` reuses the prebuilt vLLM kernels of the upstream commit the branch is based on (`0b5a44fe08`), avoiding local CUDA compilation.

#### **Launch the Server**

```shell
vllm serve nvidia/NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16 \
    --dtype bfloat16 \
    --max-model-len 262144 \
    --hf-overrides '{"n_recurrent_loops": 4, "recurrent_kv_cache_mode": "per_loop"}' \
    --speculative-config '{"method": "loop_draft", "num_speculative_tokens": 3, "draft_loops": 1}' \
    --enable-prefix-caching \
    --attention-config '{"backend": "FLASH_ATTN"}' \
    --reasoning-parser nemotron_v3 \
    --tool-call-parser qwen3_coder \
    --enable-auto-tool-choice
```

**Validated context:** 256K tokens. Lower `--max-model-len` if you are memory-constrained or want more KV-cache headroom at higher concurrency.

#### **Choosing the Loop Count**

We recommend **two loops** as the default starting point for a good balance between accuracy and compute. Most of the accuracy gain from looping comes from the second loop, with smaller gains beyond that (see the [benchmarks](#benchmarks)).

Use **one loop** when minimizing compute per token is the priority. Consider **four loops** when additional accuracy matters more, particularly for agentic tasks such as Terminal-Bench and SWE-bench. Because higher loop counts can also reduce the number of generated tokens, evaluate the end-to-end latency and cost on your workload when choosing a setting.

To use a different loop count, update `n_recurrent_loops` in `--hf-overrides` in the command above.

#### **Reducing the KV Cache Memory Overhead**

By default, each loop keeps its own attention KV cache, so KV cache memory grows with the loop count. **Last-loop KV caching** instead keeps a single cache per recurrent attention layer where each loop overwrites the previous loop's entries, so the cache holds only the final loop's keys and values. This keeps the KV cache footprint at the one-loop size for any loop count, leaving more capacity for longer contexts or concurrent requests.

To enable it, set `recurrent_kv_cache_mode` to `"last_loop"`. In our experiments, the accuracy with last-loop caching stays close to the per-loop mode with nearly unchanged output lengths (see the figure above).

#### **Self-Speculative Decoding**

The same checkpoint drafts tokens at a lower loop count and verifies them at the request's loop count in a single pass, so no separate draft model is needed. The command above enables it with `--speculative-config '{"method": "loop_draft", "num_speculative_tokens": 3, "draft_loops": 1}'`; `draft_loops` must be below `n_recurrent_loops`. Remove `--speculative-config` to serve without speculation.

Self-speculative decoding works with both `per_loop` and `last_loop` KV caching. With speculative decoding, prefix caching is off unless `--enable-prefix-caching` is passed, as in the command above. Prefix-cache entries are kept separate per loop count.

### **llama.cpp**

**Note:** Dory2.0 support in llama.cpp is available in [ggml-org/llama.cpp#32766](https://github.com/ggml-org/llama.cpp/pull/32766). Until it is included in a llama.cpp release, build from the Dory2.0 enabled source below. These examples use the `nemotron-academia` branch and pin revision `c7a2009584dce855eb7dece379010e89f1ceb521`.

#### **Build on Apple Silicon**

These commands target **native ARM64 macOS on Apple Silicon**. Install [Homebrew](https://brew.sh/) and Apple's Command Line Tools (`xcode-select --install`) first.

```shell
brew install cmake openssl@3

git clone --branch nemotron-academia https://github.com/shan18/llama.cpp.git llama.cpp-dory
cd llama.cpp-dory
git checkout --detach c7a2009584dce855eb7dece379010e89f1ceb521

HF_UI_VERSION=b12110 cmake -S . -B build \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_OSX_ARCHITECTURES=arm64 \
    -DCMAKE_OSX_SYSROOT="$(xcrun --show-sdk-path)" \
    -DGGML_METAL=ON -DGGML_METAL_EMBED_LIBRARY=ON \
    -DGGML_BLAS=ON -DGGML_BLAS_VENDOR=Apple \
    -DLLAMA_BUILD_SERVER=ON \
    -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_APP=OFF \
    -DLLAMA_BUILD_UI=OFF -DLLAMA_USE_PREBUILT_UI=ON \
    -DLLAMA_OPENSSL=ON -DOPENSSL_ROOT_DIR="$(brew --prefix openssl@3)"
cmake --build build --target llama-server --parallel

./build/bin/llama-server --list-devices
```

The build uses Metal and a prebuilt browser UI. Confirm that `--list-devices` reports the Apple GPU before launching the server. No Python environment or JavaScript build is required to run the server.

#### **Build on Linux with CUDA**

These commands require Linux with a supported NVIDIA GPU and driver, the CUDA toolkit, a C/C++ compiler, CMake, and Git. Run them from the directory that will contain `llama.cpp-dory/`:

```shell
git clone --branch nemotron-academia https://github.com/shan18/llama.cpp.git llama.cpp-dory
cd llama.cpp-dory
git checkout --detach c7a2009584dce855eb7dece379010e89f1ceb521

HF_UI_VERSION=b12110 cmake -S . -B build-cuda \
    -DCMAKE_BUILD_TYPE=Release \
    -DGGML_CUDA=ON -DGGML_CUDA_GRAPHS=ON \
    -DGGML_NATIVE=OFF \
    -DLLAMA_BUILD_SERVER=ON \
    -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_APP=OFF \
    -DLLAMA_BUILD_UI=OFF -DLLAMA_USE_PREBUILT_UI=ON
cmake --build build-cuda --target llama-server --parallel

./build-cuda/bin/llama-server --list-devices
```

For NVIDIA GB300, add `-DCMAKE_CUDA_ARCHITECTURES=103` to the CMake command. For another NVIDIA GPU, set the option to its CUDA compute capability or omit it for native detection. Confirm that `--list-devices` reports the NVIDIA GPU before launching the server.

#### **Download the GGUF Checkpoint**

Download the [`NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16.gguf`](https://huggingface.co/nvidia/NVIDIA-Nemotron-Labs-Dory2.0-4B-GGUF) checkpoint and place it in `llama.cpp-dory/`.

#### **Launch the Server**

##### **Apple Silicon**

From `llama.cpp-dory/`, start a local server with two loops and reasoning enabled:

```shell
./build/bin/llama-server \
    -m ./NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16.gguf \
    --alias dory \
    --host 127.0.0.1 --port 8080 \
    -ngl 999 \
    --ctx-size 4096 --parallel 1 \
    --batch-size 512 --ubatch-size 512 \
    --cache-type-k f16 --cache-type-v f16 \
    --flash-attn on \
    --no-context-shift \
    --jinja --reasoning on \
    --temp 1.0 --top-p 0.95 --top-k 0 --min-p 0 --repeat-penalty 1 \
    --override-kv "dory2.num_loops=int:2,dory2.recurrent_kv_cache_mode=str:per_loop"
```

##### **Linux with CUDA**

From `llama.cpp-dory/`, start a local CUDA server with two loops and reasoning enabled:

```shell
export LD_LIBRARY_PATH="$PWD/build-cuda/bin${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

./build-cuda/bin/llama-server \
    -m ./NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16.gguf \
    --alias dory \
    --host 127.0.0.1 --port 8080 \
    -ngl 999 \
    --ctx-size 32768 --parallel 1 \
    --batch-size 512 --ubatch-size 512 \
    --cache-type-k f16 --cache-type-v f16 \
    --flash-attn on \
    --no-context-shift \
    --jinja --reasoning on \
    --temp 1.0 --top-p 0.95 --top-k 0 --min-p 0 --repeat-penalty 1 \
    --override-kv "dory2.num_loops=int:2,dory2.recurrent_kv_cache_mode=str:per_loop"
```

Keep `-ngl 999` to request GPU offload for all model layers. Verify GPU detection and layer offload in the startup logs.

Once the server is ready, open **http://127.0.0.1:8080** on the same machine for the chat interface. The server is local-only and unauthenticated. Its OpenAI-compatible API is at **http://127.0.0.1:8080/v1**, with model identifier `dory` from `--alias`. Use the [API client examples](#api-client) below to prompt the model programmatically.

#### **Loop Count and KV Cache**

Set `dory2.num_loops` in `--override-kv` to `1`, `2`, `3`, or `4`. As with vLLM, start with **two loops**, use **one loop** to minimize compute per token, or consider **four loops** when accuracy matters more.

The command above uses per-loop KV caching. To keep the KV cache footprint at the one-loop size, replace its `--override-kv` argument with:

```shell
--override-kv "dory2.num_loops=int:2,dory2.recurrent_kv_cache_mode=str:last_loop"
```

### **API Client**

The examples below use the OpenAI-compatible client. Reasoning is on by default; pass `extra_body={"chat_template_kwargs": {"enable_thinking": False}}` to turn it off. vLLM registers the model under the identifier passed to `vllm serve` unless `--served-model-name` is set; copy the identifier returned by `GET /v1/models` into MODEL below.

Recommended sampling settings are **Temperature 1.0** and **Top_P 0.95**.

```python
from openai import OpenAI
client = OpenAI(base_url="http://localhost:8000/v1", api_key="EMPTY")
MODEL = "nvidia/NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16"
MAX_TOKENS = 16000
```

For **llama.cpp**, use port `8080` and the `dory` alias instead. Use temperature **1.0** and top_p **0.95** in the examples below. The smaller output limit below leaves room for the prompt in the 4,096-token context; always keep prompt, history, and generated tokens within `--ctx-size`.

```python
from openai import OpenAI
client = OpenAI(base_url="http://127.0.0.1:8080/v1", api_key="EMPTY")
MODEL = "dory"
MAX_TOKENS = 2048
```

**Chat**

```python
response = client.chat.completions.create(
    model=MODEL,
    messages=[{"role": "user", "content": "Write a haiku about GPUs"}],
    max_tokens=MAX_TOKENS,
    temperature=1.0,
    top_p=0.95,
)
print(response.choices[0].message.content)
```

**Per-Request Loop Count (vLLM only)**

```python
response = client.chat.completions.create(
    model=MODEL,
    messages=[{"role": "user", "content": "What is 17 * 23?"}],
    max_tokens=MAX_TOKENS,
    temperature=1.0,
    top_p=0.95,
    extra_body={"vllm_xargs": {"num_loops": 2}},
)
print(response.choices[0].message.content)
```

**Streaming**

```python
stream = client.chat.completions.create(
    model=MODEL,
    messages=[{"role": "user", "content": "Explain how a transformer works in two sentences"}],
    max_tokens=MAX_TOKENS,
    temperature=1.0,
    top_p=0.95,
    stream=True,
)
for chunk in stream:
    print(chunk.choices[0].delta.content or "", end="", flush=True)
```

#### **Tool Calling**

The vLLM launch command above already enables tool calling with `--enable-auto-tool-choice --tool-call-parser qwen3_coder --reasoning-parser nemotron_v3`.

```python
tools = [{
    "type": "function",
    "function": {
        "name": "get_weather",
        "description": "Get the current weather for a city",
        "parameters": {
            "type": "object",
            "properties": {"city": {"type": "string"}},
            "required": ["city"],
        },
    },
}]

response = client.chat.completions.create(
    model=MODEL,
    messages=[{"role": "user", "content": "What's the weather in Santa Clara?"}],
    tools=tools,
    max_tokens=MAX_TOKENS,
    temperature=1.0,
    top_p=0.95,
)
print(response.choices[0].message.tool_calls)
```

## Deployment Geography: Global

## Use Case

NVIDIA-Nemotron-Labs-Dory2.0-4B-GGUF is a research model for general-purpose reasoning, intended to be used in English and code contexts. Its loop count can be set per request, so a single checkpoint can trade inference compute for accuracy. It is intended to be used by developers designing AI agent systems, chatbots, RAG systems, and other AI-powered applications, as well as by researchers studying looped language models.

## Release Date

Hugging Face - 12/22/2026 via [Hugging Face](https://huggingface.co/nvidia/NVIDIA-Nemotron-Labs-Dory2.0-4B-GGUF)

## Model Architecture

- **Architecture Type:** Other: Looped (latent-recurrent) hybrid Gated DeltaProduct (GDP) and attention model
- **Network Architecture:** Other: Looped hybrid GDP model; 14 input, 24 recurrent and 14 output layers
- **Number of model parameters:** 4B

## Model Design

The model was pre-trained on 7T tokens at 8K context length followed by a context extension phase of 50B tokens at 256K context length. It supports up to 256K context length.

## Training Methodology

Dory2.0-4B is trained with Elastic Latent Recurrence (see the [paper](https://arxiv.org/abs/2610.12582)).

Stage 1: Pre-Training

* NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16 model was pre-trained on 7T at 8K context length, with crawled and synthetic code, math, science, and general knowledge data.
* Pre-training was followed by a context extension phase of 50B tokens at 256K context length.
* Software used for pre-training: [MegatronLM](https://github.com/NVIDIA/Megatron-LM)

Stage 2: Supervised Fine-Tuning

* The model was further fine-tuned on an NVIDIA-curated SFT dataset.

Stage 3: Reinforcement Learning

* The model underwent multi-environment reinforcement learning using GRPO (Group Relative Policy Optimization) across math, code, science, instruction following, multi-step tool use, multi-turn conversations, and structured output environments. It utilized an asynchronous RL architecture that decouples training from inference.
* Software used for reinforcement learning: [NeMo RL](https://github.com/NVIDIA-NeMo/RL), [NeMo Gym](https://github.com/NVIDIA-NeMo/Gym)

Stage 4: GGUF Conversion

* NVIDIA-Nemotron-Labs-Dory2.0-4B-GGUF is a BF16 GGUF export of [NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16](https://huggingface.co/nvidia/NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16) for llama.cpp.

## Input

- **Input Type(s):** Text
- **Input Format(s):** String
- **Input Parameters:** One-Dimensional (1D): Sequences
- **Other Properties Related to Input:** Maximum context length up to 256K tokens. Supported language: English.

## Output

- **Output Type(s):** Text
- **Output Format:** String
- **Output Parameters:** One-Dimensional (1D): Sequences
- **Other Properties Related to Output:** Maximum context length up to 256K tokens. Our AI models are designed and/or optimized to run on NVIDIA GPU-accelerated systems. By leveraging NVIDIA's hardware (e.g. GPU cores) and software frameworks (e.g., CUDA libraries), the model achieves faster training and inference times compared to CPU-only solutions.

## Software Integration

- **Runtime Engine(s):** PyTorch
- **Supported Hardware Microarchitecture Compatibility:** NVIDIA Blackwell; NVIDIA Hopper
- **Preferred/Supported Operating System(s):** Linux

The integration of foundation and fine-tuned models into AI systems requires additional testing using use-case-specific data to ensure safe and effective deployment. Following the V-model methodology, iterative testing and validation at both unit and system levels are essential to mitigate risks, meet technical and functional requirements, and ensure compliance with safety and ethical standards before deployment.

## Model Version(s)

* v2.0: the model can be integrated into AI systems through the vLLM OpenAI-compatible server or llama.cpp (GGUF); see the Quick Start Guide.

## Training, Testing, and Evaluation Datasets

# Training

**Data Modality:** Text  
**Training Data Size:** 1 Billion to 10 Trillion Tokens (7 trillion tokens for pre-training; 50 billion tokens for context extension)  
**Total Size:** 4,494,540 supervised fine-tuning samples, plus 7.05 trillion tokens of pre-training text whose document count is not disclosed (3.1 trillion tokens from the Nemotron 3 Ultra phase 1 blend, 3.9 trillion tokens from the phase 2 blend, and 50 billion tokens for context extension)  
**Total Number of Datasets:** 215 (111 pre-training dataset groups with 1,998 data files across the two blends, 81 supervised fine-tuning datasets, and 23 reinforcement learning environments)  
**Dataset partition:** *Training [100%], testing [0%], validation [0%]*  
**Time period for training data collection:** 2013 to 2026  
**Time period for testing data collection:** 2013 to 2026  
**Time period for validation data collection:** 2013 to 2026  

**Data processing:** Web text is downloaded from Common Crawl snapshots CC-MAIN-2013-20 through CC-MAIN-2025-13 (English) and CC-MAIN-2024-51, CC-MAIN-2025-08 and CC-MAIN-2025-18 (other languages), then deduplicated and filtered with model-based quality classifiers and heuristics as described in the Nemotron-CC paper; for languages without reliable quality classifiers, heuristic filtering is used instead. Source code is collected from GitHub, and files whose license is not in a permissive-license set are removed. Documents such as PDFs, books and papers are converted to text and categorized by domain. Synthetic data is generated from seed datasets with the models listed in the synthetic-data tables below, then checked with automated verification (compilers, numerical checks, language identification) and filtered for quality. Benchmark data is decontaminated from reasoning-style training data. The data is tokenized and combined into two weighted blends: the phase 1 blend (1,975 data files, 3.1 trillion tokens consumed) and the phase 2 blend (1,260 data files, 3.9 trillion tokens consumed), which keeps most phase 1 sources, drops lower-quality ones and adds newer document, code and domain data. Validation and test splits are held out from the phase 1 sources.

**Harmful data mitigation:** Training datasets were passed through layered automated and human safeguards designed to reduce the presence of illegal, harmful or policy-violating content, including child sexual abuse material (CSAM), sexual content involving minors, weapons and criminal-planning content, harassment, hate speech, profanity, threats and incitement to violence, self-harm and suicide-related content, and graphic violence. A guard model fine-tuned on the Nemotron Content Safety Dataset v2 was used to exclude potentially illegal or harmful content from training and to quality-filter synthetically generated data. Translated web data is safety-filtered before use. Safety-alignment datasets, rule-based filtering and model-based filtering were also used, and datasets were subject to content-safety checks appropriate to their source. In post-training, malformed examples are removed with structural checks, reasoning traces with pathological repetition are removed, and keyword- and regex-based filters remove trajectories that align with specific political entities or promote nationalistic narratives. To respect rights reservations relevant to text and data mining, NVIDIA respects robots.txt directives at the domains accessed where those directives constitute a reservation of rights under Article 4(3) of Directive (EU) 2019/790, and filters datasets on any actionable metadata identifiers provided by rightsholders. Synthetic data is evaluated through internal validation before inclusion. After training, benchmark evaluations and red-team testing are applied to surface remaining safety gaps, and dataset review continues after release. More details are in the [Public Summary of Training Content](https://developer.download.nvidia.com/assets/nemo/docs/NVIDIA-Nemotron-Labs-Dory2.0-4B_EU_Training_Content_Summary.pdf).

**Dataset Properties:** Data count: 4,494,540 supervised fine-tuning samples and 7 trillion pre-training tokens plus 50 billion context-extension tokens (pre-training document count not disclosed). Modality: text, including code. Content includes webpages, dialogue, articles, code, math and science problems, and synthetic reasoning and question-answering data. Linguistic characteristics: English natural language (about 5% of pre-training tokens are in 11 other languages: Arabic, Chinese, French, German, Hebrew, Hindi, Italian, Japanese, Korean, Portuguese and Spanish) and 43 programming languages; post-training data is primarily English.  
**Data Collection Method by dataset:** Hybrid: Automated, Manually-Collected, Synthetic  
**Labeling Method by dataset:** Hybrid: Automated, Manually-Labeled, Synthetic  

NVIDIA-Nemotron-Labs-Dory2.0-4B-GGUF is pre-trained on a large corpus of high-quality curated and synthetically-generated data. It is trained in the English language, as well as 11 other languages and 43 programming languages. Our sources cover a variety of document types such as: webpages, dialogue, articles, and other written materials. The corpus spans domains including legal, math, science, finance, and more. We also include a small portion of question-answering, and alignment style data to improve model accuracy. The model was pre-trained for 7 trillion tokens using the two NVIDIA Nemotron 3 Ultra pre-training blends (3.1 trillion tokens from phase 1, then 3.9 trillion tokens from phase 2), followed by 50 billion tokens of context extension.

The post-training corpus for NVIDIA-Nemotron-Labs-Dory2.0-4B-GGUF consists of high-quality curated and synthetically-generated data. The primary language used for post-training is English.

These datasets, such as FinePDFs, EssentialWeb, HotpotQA, SQuAD, and HelpSteer3, do not collectively or exhaustively represent all demographic groups (and proportionally therein). For instance, these datasets do not contain explicit mentions of demographic classes such as age, gender, or ethnicity in 64-99% of samples, depending on the source. In the subset where such terms are present, document-based datasets (FinePDFs and EssentialWeb) contain representational skews, such as references to "male" outnumbering those to "female", and mentions of "White" as the most frequent among ethnic identifiers (comprising 43-44% of ethnicity mentions). To mitigate these imbalances, we recommend considering evaluation techniques such as bias audits, fine-tuning with demographically balanced datasets, and mitigation strategies like counterfactual data augmentation to align with the desired model behavior. This evaluation used a 3,000-sample subset per dataset, identified as the optimal threshold for maximizing embedder accuracy.

During post-training, we generate synthetic data by distilling trajectories and solutions from strong teacher models and agent systems, often grounded in real tasks or documents and aggressively filtered for quality. For math, code, and science, we start from curated problem sets and use open source permissive models such as GPT-OSS-120B to produce step-by-step reasoning traces, candidate solutions, best-of-n selection traces, and verified CUDA kernels. For long-context and science, we build synthetic QA and reasoning data by retrieving passages from long documents, generating MCQ/OpenQA questions and answers, and paraphrasing them into multiple prompt/response formats to ensure diversity. Across all pipelines we stack automated verification—compilers, numerical checks, language identification—to ensure our data is high quality.

For all domains, we apply a unified data filtering pipeline to ensure that only high-quality, license-compliant, and verifiable samples are used for post-training. We first discard malformed examples using structural checks (e.g., missing tool definitions when tool calls are present). We then aggressively filter reasoning traces exhibiting pathological repetition, such as repeated n-grams within a sliding window or across the entire trajectory, which we found to be a strong indicator of malformed or low-quality reasoning. Finally, based on internal audits of synthetically generated datasets, we observed that some teacher models occasionally produce reasoning traces and final responses that implicitly align with specific political entities or promote nationalistic narratives. To mitigate this, we apply targeted keyword- and regex-based filters and remove all trajectories matching such behavior.

For more information about the datasets used to train this model, please see the [Public Summary of Training Content](https://developer.download.nvidia.com/assets/nemo/docs/NVIDIA-Nemotron-Labs-Dory2.0-4B_EU_Training_Content_Summary.pdf)

## Detailed Training Dataset Information

<details>
  <summary>For Detailed Dataset Information: Click here!</summary>

#### **Base Pre-Training Corpus (Nemotron 3 Foundation)**

NVIDIA-Nemotron-Labs-Dory2.0-4B-GGUF was pre-trained on the same phase 1 and phase 2 blends as NVIDIA-Nemotron-3-Ultra, drawn from the **Nemotron-3-Ultra** corpus. The token counts below are for the full collections; Dory2.0 sampled 7 trillion tokens from these blends. The corpus comprises the following datasets from the [Nemotron Pretraining Datasets collection](https://huggingface.co/collections/nvidia/nemotron-pre-training-datasets):

| Dataset Collection | Token Counts | Description |
| :--- | :--- | :--- |
| **Nemotron-CC-v2** & **v2.1** | 9.1T | A massive collection of English web data filtered from Common Crawl, including 2.5T+ tokens of new organic, translated, and synthetically rephrased content. |
| **Nemotron-CC-Code-v1** | 427.9B | High-quality code tokens extracted from Common Crawl using the Lynx + LLM pipeline to preserve structure and equations. |
| **Nemotron-Pretraining-Code-v1** & **v2** & **v3** | 1.7T | Curated GitHub code references with multi-stage filtering, deduplication, and large-scale synthetic code data. |
| **Nemotron-CC-Math-v1** | 133.3B | High-quality math pre-training dataset preserving LaTeX formatting and mathematical structures. |
| **Nemotron-Pretraining-Specialized-v1** & **v1.1** & **v1.2** & **Nemotron-Pretraining-SFT-v1** | 660.0B | Synthetic datasets targeting specialized domains such as STEM reasoning and scientific coding. |
| **Nemotron-Pretraining-Legal-v1** | 4.3B | Synthetic datasets targeting the legal domain. |

### Public Datasets

| Dataset | Collection Period |
| :---- | :---- |
| [GSM8K](https://github.com/openai/grade-school-math) | 4/23/2025 |
| [CC-NEWS](https://commoncrawl.org/blog/news-dataset-available) | 4/23/2025 |
| [Common Crawl](https://commoncrawl.org/) | 4/23/2025 |
| [Wikimedia](https://dumps.wikimedia.org/) | 4/23/2025 |
| [Bespoke-Stratos-17k](https://huggingface.co/datasets/bespokelabs/Bespoke-Stratos-17k) | 4/23/2025 |
| [tigerbot-kaggle-leetcodesolutions-en-2k](https://huggingface.co/datasets/TigerResearch/tigerbot-kaggle-leetcodesolutions-en-2k) | 4/23/2025 |
| [glaive-function-calling-v2](https://huggingface.co/datasets/glaiveai/glaive-function-calling-v2) | 4/23/2025 |
| [APIGen Function-Calling](https://huggingface.co/datasets/Salesforce/xlam-function-calling-60k) | 4/23/2025 |
| [LMSYS-Chat-1M](https://huggingface.co/datasets/lmsys/lmsys-chat-1m) | 4/23/2025 |
| [Open Textbook Library \- CC BY-SA & GNU subset](https://open.umn.edu/opentextbooks/textbooks/) and [OpenStax \- CC BY-SA subset](https://openstax.org/) | 4/23/2025 |
| [Advanced Reasoning Benchmark](https://github.com/TheDuckAI/arb), [tigerbot-kaggle-leetcodesolutions-en-2k](https://huggingface.co/datasets/TigerResearch/tigerbot-kaggle-leetcodesolutions-en-2k), [PRM800K](https://github.com/openai/prm800k), and [SciBench](https://github.com/mandyyyyii/scibench) | 4/23/2025 |
| [FineWeb-2](https://huggingface.co/datasets/HuggingFaceFW/fineweb-2) | 4/23/2025 |
| [Court Listener](https://www.courtlistener.com/help/api/bulk-data/) | Legacy Download |
| [peS2o](https://huggingface.co/datasets/allenai/peS2o) | Legacy Download |
| [OpenWebMath](https://huggingface.co/datasets/open-web-math/open-web-math) | Legacy Download |
| [BioRxiv](https://www.biorxiv.org/tdm) | Legacy Download |
| [PMC Open Access Subset](https://pmc.ncbi.nlm.nih.gov/tools/openftlist/) | Legacy Download |
| [OpenWebText2](https://openwebtext2.readthedocs.io/en/latest/) | Legacy Download |
| [Stack Exchange Data Dump](https://archive.org/details/stackexchange) | Legacy Download |
| [PubMed Abstracts](https://github.com/thoppe/The-Pile-PubMed) | Legacy Download |
| [NIH ExPorter](https://exporter.nih.gov/ExPORTER_Catalog.aspx) | Legacy Download |
| [arXiv](https://info.arxiv.org/help/bulk_data/index.html) | Legacy Download |
| [BigScience Workshop Datasets](https://github.com/bigscience-workshop/bigscience/tree/master/train/tr11-176B-ml#datasets) | Legacy Download |
| [Reddit Dataset](https://files.pushshift.io/reddit/) | Legacy Download |
| [SEC's Electronic Data Gathering, Analysis, and Retrieval (EDGAR)](https://www.sec.gov/search-filings) | Legacy Download |
| [Advanced Mathematical Problem Solving](https://github.com/hendrycks/math?tab=readme-ov-file) | Legacy Download |
| [MathPile](https://github.com/GAIR-NLP/MathPile/) | Legacy Download |
| [NuminaMath CoT](https://huggingface.co/datasets/AI-MO/NuminaMath-CoT) | Legacy Download |
| [PMC Article](https://pmc.ncbi.nlm.nih.gov/tools/textmining/) | Legacy Download |
| [FLAN](https://github.com/google-research/FLAN) | Legacy Download |
| [Advanced Reasoning Benchmark](https://github.com/TheDuckAI/arb) | Legacy Download |
| [SciBench](https://github.com/mandyyyyii/scibench) | Legacy Download |
| [WikiTableQuestions](https://huggingface.co/datasets/wikitablequestions) | Legacy Download |
| [FinQA](https://finqasite.github.io/) | Legacy Download |
| [Riddles](https://github.com/crawsome/riddles) | Legacy Download |
| [Problems in Elementary Mathematics for Home Study](https://archive.org/details/AntonovVygodskyNikitinSankinProblemsInElementaryMathematicsForHomeStudyMir1982) | Legacy Download |
| [MedMCQA](https://huggingface.co/datasets/openlifescienceai/medmcqa) | Legacy Download |
| [Cosmos QA](https://huggingface.co/datasets/allenai/cosmos_qa) | Legacy Download |
| [MCTest](https://huggingface.co/datasets/sagnikrayc/mctest) | Legacy Download |
| [AI2's Reasoning Challenge](https://huggingface.co/datasets/ai2_arc) | Legacy Download |
| [OpenBookQA](https://github.com/allenai/OpenBookQA) | Legacy Download |
| [MMLU Auxiliary Train](https://huggingface.co/datasets/cais/mmlu/viewer/all/auxiliary_train) | Legacy Download |
| [social-chemestry-101](https://huggingface.co/datasets/tasksource/social-chemestry-101) | Legacy Download |
| [Moral Stories](https://huggingface.co/datasets/demelin/moral_stories) | Legacy Download |
| [The Common Pile v0.1](https://huggingface.co/common-pile) | Legacy Download |
| [FineMath](https://huggingface.co/datasets/HuggingFaceTB/finemath) | Legacy Download |
| [MegaMath](https://huggingface.co/datasets/LLM360/MegaMath) | Legacy Download |
| [MegaMath](https://huggingface.co/datasets/LLM360/MegaMath) | Legacy Download |
| [MultiverseMathHard](https://huggingface.co/datasets/Nexusflow/MultiverseMathHard) | 10/2/2025 |
| [News Commentary](https://opus.nlpl.eu/News-Commentary.php) | 10/2/2025 |
| [Essential-Web](https://huggingface.co/datasets/EssentialAI/essential-web-v1.0) | 10/2/2025 |
| [finepdfs](https://huggingface.co/datasets/HuggingFaceFW/finepdfs) | 10/2/2025 |
| [HotpotQA](https://huggingface.co/hotpot_qa/datasets) | 10/2/2025 |
| [SQuAD2.0](https://rajpurkar.github.io/SQuAD-explorer/) | 10/2/2025 |
| [NLTK Words Lists](https://www.nltk.org/nltk_data/) | 10/2/2025 |

### **Crawled and Scraped from Online Sources by NVIDIA**

The English Common Crawl data was downloaded from the Common Crawl Foundation (see their FAQ for details on their crawling) and includes the snapshots CC-MAIN-2013-20 through CC-MAIN-2025-13. The data was subsequently deduplicated and filtered in various ways described in the Nemotron-CC paper. Additionally, we extracted data for fifteen languages from the following three Common Crawl snapshots: CC-MAIN-2024-51, CC-MAIN-2025-08, CC-MAIN-2025-18. The fifteen languages included were Arabic, Chinese, Danish, Dutch, French, German, Italian, Japanese, Korean, Polish, Portuguese, Russian, Spanish, Swedish, and Thai. As we did not have reliable multilingual model-based quality classifiers available, we applied just heuristic filtering instead—similar to what we did for lower quality English data in the Nemotron-CC pipeline, but selectively removing some filters for some languages that did not work well. Deduplication was done in the same way as for Nemotron-CC.

The GitHub Crawl was collected using the GitHub REST API and the Amazon S3 API. Each crawl was operated in accordance with the rate limits set by its respective source, either GitHub or S3. We collect raw source code and subsequently remove any having a license which does not exist in our permissive-license set (for additional details, refer to the [NVIDIA Nemotron 3 Ultra technical report](https://research.nvidia.com/labs/nemotron/files/NVIDIA-Nemotron-3-Ultra-Technical-Report.pdf)).

| Dataset | Modality | Dataset Size | Collection Period | Collecting Organisation |
| :---- | :---- | :---- | :---- | :---- |
| English Common Crawl | Text | 3.36T | 4/8/2025 | NVIDIA Advanced Deep Learning Research |
| English Common Crawl 1.1 | Text | Not disclosed | 10/2/2025 | NVIDIA Advanced Deep Learning Research |
| Multilingual Common Crawl | Text | 812.7B | 5/1/2025 | NVIDIA Advanced Deep Learning Research |
| GitHub Crawl | Text | 747.4B | 4/29/2025 | NVIDIA Advanced Deep Learning Research |
| GitHub Crawl 1.1 | Text | 172.7B | 9/30/2025 | NVIDIA Advanced Deep Learning Research |

| Field | Response |
| :---- | :---- |
| Crawler name / identifier | NVIDIA crawler, identifier `nvidiabot`; additional third-party crawler identifiers unknown (Common Crawl data was crawled by the Common Crawl Foundation) |
| Operating organization | NVIDIA Corporation (NVIDIA Advanced Deep Learning Research for the datasets above); Common Crawl Foundation for Common Crawl snapshots |
| Purpose | Acquire large-scale web text for pre-training, and permissively licensed source code for code pre-training |
| Crawler behaviour | Automated crawlers navigated publicly accessible pages, extracted relevant links and associated metadata, and collected eligible content; each crawl was operated within the rate limits set by its source |
| Period of collection | 2013 to 2026 |
| Overall size per modality | Text: 3.36T tokens (English Common Crawl) + 812.7B (multilingual Common Crawl) + 920.1B (GitHub crawls), plus English Common Crawl 1.1 (not disclosed) |
| Number of data points | Not disclosed |
| Content types | Web pages, articles and other written web content in English and other languages; source code |
| Most relevant domain names crawled | github.com; for Common Crawl, the open web as sampled by the Common Crawl Foundation |
| robots.txt and text and data mining (TDM) opt-outs | NVIDIA respects robots.txt directives at the domains accessed where those directives constitute a reservation of rights under Article 4(3) of Directive (EU) 2019/790, and filters datasets on any actionable metadata identifiers provided by rightsholders |

### Private Non-publicly Accessible Datasets of Third Parties

| Dataset | Model(s) used |
|---------|---------------|
| HackerRank Coding | Unknown |
| Scale HLE | Unknown |
| Math CoT — SFT | Kimi K3 |
| Chat — SFT | Undisclosed |
| Chat, Reasoning Off — SFT | Undisclosed |
| Math CoT, Low Variant — SFT | Kimi K3 |
| Document-Grounded Finance Reasoning — SFT | Undisclosed |
| Response-Length Instruction Following, Reasoning Off — SFT | Undisclosed |
| Math Python TIR, Low Variant — SFT | Kimi K3 |
| Math Python TIR — SFT | Kimi K3 |
| General-Purpose Tool Calling — SFT | Qwen3.5-397B-A17B; Gemma-4-31B-it |
| Knowledge Agent — SFT | Undisclosed |
| Response-Length Instruction Following — SFT | Undisclosed |
| Filtered CUDA Coding — SFT | Undisclosed |
| Competitive Coding Challenges v2 — SFT | GLM-5.2 |
| Multi-Turn Instruction Following, Reasoning Off — SFT | Undisclosed |
| Multi-Turn Instruction Following — SFT | Undisclosed |
| Instruction Following, Filtered RLHF Prompts — SFT | Undisclosed |
| Long-Context General Data — SFT | Undisclosed |
| Competitive Coding, OCR Python — SFT | DeepSeek-V4-Pro |
| Lean Formal Proofs — SFT | gpt-oss-120b; Goedel-Prover-V2-32B; Qwen2.5-32B-Instruct |
| Search Graph Walks — SFT | MiniMax-M2 |
| General-Purpose Tool Calling, Reasoning Off — SFT | Undisclosed |
| Knowledge Agent Tau3, Reasoning Off — SFT | Undisclosed |
| ACEProof — SFT | Undisclosed |
| Long Translation — SFT | Undisclosed |
| Agentless Software Engineering — SFT | Undisclosed |
| Long-Context PDF Translation v1.0 — SFT | DeepSeek-V4-Flash (translation generation); GPT-5.6 Sol (filtering and judging) |
| RL data for Search | Gemini 3; GPT-5 |
| Structured Outputs v3 — RL | gpt-oss-120b |
| Citation Formatting — RL | gpt-oss-120b |
| Free-Form Formatting — RL | gpt-oss-120b |
| Tool-Call Schema — RL | No model used for RL conversion; source-generation models undisclosed |
| Calendar — RL | Undisclosed |

### Private Non-publicly Accessible Datasets by NVIDIA

| Dataset | Model(s) used |
|---------|---------------|
| Long context RL | Undisclosed |
| Competitive Coding RL data from Nemotron Cascade | Undisclosed |
| Single-step SWE RL for patch generation | Undisclosed |

### NVIDIA-Sourced Synthetic Datasets (Pre-Training)

| Dataset | Modality | Dataset Size | Seed Dataset | Model(s) used for generation |
| :---- | :---- | :---- | :---- | :---- |
| Nemotron-Pretraining-Fact-Seeking | Text | 35.0B | [FineWiki](https://huggingface.co/datasets/HuggingFaceFW/finewiki) | [Qwen3-30B-A3B-Instruct-2507](https://huggingface.co/Qwen/Qwen3-30B-A3B-Instruct-2507) |
| Nemotron-Pretraining-Legal | Text | 4.3B | CommonPile (caselaw_access_project_filtered); California Code of Regulations; Judicial Ethics Opinions; [GLOBALCIT](https://globalcit.eu/); [CUAD](https://www.atticusprojectai.org/cuad); Nemotron Personas; [ToSDR Terms of Service Corpus](https://www.kaggle.com/datasets/sonu1607/tosdr-terms-of-service-corpus); CodeHima/TOS_Dataset; [ContractNLI](https://stanfordnlp.github.io/contract-nli/); CaseHOLD; Code of Federal Regulations; [Canadian Case Law](https://huggingface.co/datasets/a2aj/canadian-case-law) (subsets that allow commercial use) | [Qwen3-235B-A22B-Thinking-2507](https://huggingface.co/Qwen/Qwen3-235B-A22B-Thinking-2507) |
| Nemotron-Pretraining-Formal-Logic | Text | 128M | [Nemotron Personas](https://huggingface.co/datasets/nvidia/Nemotron-Personas-USA) | [Qwen3-235B-A22B-Thinking-2507](https://huggingface.co/Qwen/Qwen3-235B-A22B-Thinking-2507) |
| Nemotron-Pretraining-Economics | Text | 73.4M | - | [Qwen3-235B-A22B-Thinking-2507](https://huggingface.co/Qwen/Qwen3-235B-A22B-Thinking-2507) |
| Nemotron-Pretraining-Multiple-Choice | Text | 1.6B | [MMLU Auxiliary Train](https://huggingface.co/datasets/cais/mmlu/viewer/all/auxiliary_train) | [DeepSeek-V3](https://huggingface.co/deepseek-ai/DeepSeek-V3); [Qwen3-235B-A22B](https://huggingface.co/Qwen/Qwen3-235B-A22B) |
| Nemotron-Pretraining-Code-Concepts | Text | 7.3B | - | [gpt-oss-20b](https://huggingface.co/openai/gpt-oss-20b); [gpt-oss-120b](https://huggingface.co/openai/gpt-oss-120b) |
| Nemotron-Pretraining-Unconditional-Algorithmic | Text | 196.5M | - | [gpt-oss-120b](https://huggingface.co/openai/gpt-oss-120b); [Qwen3-235B-A22B](https://huggingface.co/Qwen/Qwen3-235B-A22B) |
| More Synthetic Tasks from DeepSeek-V3 and Qwen3-235B-A22B | Text | 1.1B | train splits of acp_bench; ai2_arc; babi; gsm8k; hendrycks_math; IFEval; MedText; mediqa_qa; mlqa; MMLU-Pro; mmlu-pro-plus; MMLU-ProX; nq_open; tinyGSM8k; truthful_qa; truthfulqa-multi; MATH-lighteval; mmlu; awesome-chatgpt-prompts; super_glue | [DeepSeek v3](https://huggingface.co/deepseek-ai/DeepSeek-V3); [Qwen3-235B-A22B](https://huggingface.co/Qwen/Qwen3-235B-A22B) |
| Synthetic Tasks from DeepSeek-V3 and Qwen3-235B-A22B | Text | 6.7B | train splits of Into the Unknown; AI2 ARC (AI2 Reasoning Challenge); BLiMP (Benchmark of Linguistic Minimal Pairs); CommonSenseQA; GLUE; HeadQA; Hendrycks Ethics; Memo Trap; modus-tollens; NeQA; pattern-matching-suppression; mastermind_24_mcq_random; mastermind_24_mcq_close; quote-repetition; redefine-math; Repetitive Algebra; sig-figs; MMLU-Pro; MC-TACO; MedConceptsQA; MMLU_dataset; OpenbooksQA; PIQA (Physical Interaction Question Answering); SocialIQA; SuperGLUE; tinyAI2_arc; tinyMMLU; tinyWinogrande; TruthfulQA; WebQuestions; Winogrande; GPQA; MBPP | [DeepSeek v3](https://huggingface.co/deepseek-ai/DeepSeek-V3); [Qwen3-235B-A22B](https://huggingface.co/Qwen/Qwen3-235B-A22B) |
| Synthetic Art of Problem Solving from DeepSeek-R1 | Text | 40B | [Art of Problem Solving](https://artofproblemsolving.com/company); [American Mathematics Competitions 8](https://artofproblemsolving.com/wiki/index.php/AMC_8_Problems_and_Solutions); [American Mathematics Competitions 10](https://artofproblemsolving.com/wiki/index.php/AMC_10_Problems_and_Solutions); | [DeepSeek-R1](https://huggingface.co/deepseek-ai/DeepSeek-R1) |
| Synthetic Moral Stories and Social Chemistry from Qwen3-235B-A22B-Thinking-2507 and Mixtral-8x22B-v0.1 | Text | 15.2M | [social-chemestry-101](https://huggingface.co/datasets/tasksource/social-chemestry-101); [Moral Stories](https://huggingface.co/datasets/demelin/moral_stories) | [Qwen3-235B-A22B-Thinking-2507](https://huggingface.co/Qwen/Qwen3-235B-A22B-Thinking-2507); [Mixtral-8x22B-v0.1](https://huggingface.co/mistralai/Mixtral-8x22B-v0.1) |
| Synthetic Moral Stories and Social Chemistry from Mixtral-8x22B-v0.1 | Text | 327M | [social-chemestry-101](https://huggingface.co/datasets/tasksource/social-chemestry-101); [Moral Stories](https://huggingface.co/datasets/demelin/moral_stories) | [Mixtral-8x22B-v0.1](https://huggingface.co/mistralai/Mixtral-8x22B-v0.1) |
| Synthetic Social Sciences seeded with OpenStax from DeepSeek-V3, Mixtral-8x22B-v0.1, and Qwen2.5-72B | Text | 83.6M | [OpenStax \- CC BY-SA subset](https://openstax.org/) | [DeepSeek-V3](https://huggingface.co/deepseek-ai/DeepSeek-V3); [Mixtral-8x22B-v0.1](https://huggingface.co/mistralai/Mixtral-8x22B-v0.1); [Qwen2.5-72B](https://huggingface.co/Qwen/Qwen2.5-72B) |
| Synthetic Health Sciences seeded with OpenStax from DeepSeek-V3, Mixtral-8x22B-v0.1, and Qwen2.5-72B | Text | 9.7M | [OpenStax \- CC BY-SA subset](https://openstax.org/) | [DeepSeek-V3](https://huggingface.co/deepseek-ai/DeepSeek-V3); [Mixtral-8x22B-v0.1](https://huggingface.co/mistralai/Mixtral-8x22B-v0.1); [Qwen2.5-72B](https://huggingface.co/Qwen/Qwen2.5-72B) |
| Synthetic STEM seeded with OpenStax, Open Textbook Library, and GSM8K from DeepSeek-R1, DeepSeek-V3, DeepSeek-V3-0324, and Qwen2.5-72B | Text | 175M | [OpenStax \- CC BY-SA subset](https://openstax.org/); [GSM8K](https://github.com/openai/grade-school-math); [Open Textbook Library \- CC BY-SA & GNU subset](https://open.umn.edu/opentextbooks/textbooks/) | [DeepSeek-R1](https://huggingface.co/deepseek-ai/DeepSeek-R1), [DeepSeek-V3](https://huggingface.co/deepseek-ai/DeepSeek-V3); [DeepSeek-V3-0324](https://huggingface.co/deepseek-ai/DeepSeek-V3-0324); [Qwen2.5-72B](https://huggingface.co/Qwen/Qwen2.5-72B) |
| [Nemotron-PrismMath](https://huggingface.co/datasets/nvidia/Nemotron-PrismMath) | Text | 4.6B | [Big-Math-RL-Verified](https://huggingface.co/datasets/SynthLabsAI/Big-Math-RL-Verified); [OpenR1-Math-220k](https://huggingface.co/datasets/open-r1/OpenR1-Math-220k) | [Qwen2.5-0.5B-instruct](https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct), [Qwen2.5-72B-Instruct](https://huggingface.co/Qwen/Qwen2.5-72B-Instruct); [DeepSeek-R1-Distill-Qwen-32B](https://huggingface.co/deepseek-ai/DeepSeek-R1-Distill-Qwen-32B) |
| Synthetic Question Answering Data from Papers and Permissible Books from Qwen2.5-72B-Instruct | Text | 350M | [arXiv](https://info.arxiv.org/help/bulk_data/index.html); [National Institutes of Health ExPorter](https://www.nih.gov/); [BioRxiv](https://www.biorxiv.org/tdm); [PMC Article](https://pmc.ncbi.nlm.nih.gov/tools/textmining/); [USPTO Backgrounds](https://data.uspto.gov/apis/transition-guide/bdss#pats); [peS2o](https://huggingface.co/datasets/allenai/peS2o); Global Regulation; [CORE](https://core.ac.uk/documentation/dataset); [PG-19](https://github.com/google-deepmind/pg19); [DOAB CC BY & CC BY-SA subset](https://www.doabooks.org/en); [NDLTD](https://ndltd.org/thesis-resources/global-etd-search/) | [Qwen2.5-72B-Instruct](https://huggingface.co/Qwen/Qwen2.5-72B-Instruct) |
| Synthetic Rephrased [Math Data from Common Crawl](https://huggingface.co/datasets/nvidia/Nemotron-MIND) from phi-4 | Text | 73B | [Common Crawl](https://commoncrawl.org/latest-crawl) | [phi-4](https://huggingface.co/microsoft/phi-4) |
| Synthetic Math Data from Common Crawl 4plus | Text | 52.3B | [Common Crawl](https://commoncrawl.org/latest-crawl) | [phi-4](https://huggingface.co/microsoft/phi-4) |
| Synthetic Math Data from Common Crawl 3 | Text | 80.9B | [Common Crawl](https://commoncrawl.org/latest-crawl) | [phi-4](https://huggingface.co/microsoft/phi-4) |
| Synthetic AGIEval seeded with AQUA-RAT, LogiQA, and AR-LSAT from DeepSeek-V3 and DeepSeek-V3-0324 | Text | 4.0B | [AQUA-RAT](https://huggingface.co/datasets/deepmind/aqua_rat); [LogiQA](https://huggingface.co/datasets/lucasmccabe/logiqa); [AR-LSAT](https://github.com/zhongwanjun/AR-LSAT) | [DeepSeek-V3](https://huggingface.co/deepseek-ai/DeepSeek-V3); [DeepSeek-V3-0324](https://huggingface.co/deepseek-ai/DeepSeek-V3-0324) |
| Synthetic AGIEval seeded with AQUA-RAT, LogiQA, and AR-LSAT from Qwen3-30B-A3B | Text | 4.2B | [AQUA-RAT](https://huggingface.co/datasets/deepmind/aqua_rat); [LogiQA](https://huggingface.co/datasets/lucasmccabe/logiqa); [AR-LSAT](https://github.com/zhongwanjun/AR-LSAT) | [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B) |
| Synthetic Art of Problem Solving from Qwen2.5-32B-Instruct, Qwen2.5-Math-72B, Qwen2.5-Math-7B, and Qwen2.5-72B-Instruct | Text | Undisclosed | [Art of Problem Solving](https://artofproblemsolving.com/company); [American Mathematics Competitions 8](https://artofproblemsolving.com/wiki/index.php/AMC_8_Problems_and_Solutions); [American Mathematics Competitions 10](https://artofproblemsolving.com/wiki/index.php/AMC_10_Problems_and_Solutions); [GSM8K](https://github.com/openai/grade-school-math); [PRM800K](https://github.com/openai/prm800k) | [Qwen2.5-32B-Instruct](https://huggingface.co/Qwen/Qwen2.5-32B-Instruct); [Qwen2.5-Math-72B](https://huggingface.co/Qwen/Qwen2.5-Math-72B); [Qwen2.5-Math-7B](https://huggingface.co/Qwen/Qwen2.5-Math-7B); [Qwen2.5-72B-Instruct](https://huggingface.co/Qwen/Qwen2.5-72B-Instruct) |
| Synthetic MMLU Auxiliary Train from DeepSeek-R1 | Text | 0.5B | [MMLU Auxiliary Train](https://huggingface.co/datasets/cais/mmlu/viewer/all/auxiliary_train) | [DeepSeek-R1](https://huggingface.co/deepseek-ai/DeepSeek-R1) |
| Synthetic Long Context Continued Post-Training Data from Papers and Permissible Books from Qwen2.5-72B-Instruct | Text | Undisclosed | [arXiv](https://info.arxiv.org/help/bulk_data/index.html); [National Institutes of Health ExPorter](https://www.nih.gov/); [BioRxiv](https://www.biorxiv.org/tdm); [PMC Article](https://pmc.ncbi.nlm.nih.gov/tools/textmining/); [USPTO Backgrounds](https://data.uspto.gov/apis/transition-guide/bdss#pats); [peS2o](https://huggingface.co/datasets/allenai/peS2o); Global Regulation; [CORE](https://core.ac.uk/documentation/dataset); [PG-19](https://github.com/google-deepmind/pg19); [DOAB CC BY & CC BY-SA subset](https://www.doabooks.org/en); [NDLTD](https://ndltd.org/thesis-resources/global-etd-search/) | [Qwen2.5-72B-Instruct](https://huggingface.co/Qwen/Qwen2.5-72B-Instruct) |
| Synthetic Common Crawl from Qwen3-30B-A3B and Mistral-Nemo-12B-Instruct | Text | 415.8B | [Common Crawl](https://commoncrawl.org/) | [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B); [Mistral-NeMo-12B-Instruct](https://huggingface.co/nvidia/Mistral-NeMo-12B-Instruct) |
| Synthetic Multilingual Data from Common Crawl from Qwen3-30B-A3B | Text | Undisclosed | [Common Crawl](https://commoncrawl.org/) | [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B) |
| Synthetic Multilingual Data from Wikimedia from Qwen3-30B-A3B | Text | Undisclosed | [Wikimedia](https://dumps.wikimedia.org/) | [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B) |
| Synthetic Math Data from Wikimedia from Nemotron-4-340B-Instruct | Text | Undisclosed | \- | [Nemotron-4-340B-Instruct](https://huggingface.co/nvidia/Nemotron-4-340B-Instruct) |
| Synthetic Common Crawl Code from phi-4 | Text | 427.9B | [Common Crawl](https://commoncrawl.org/latest-crawl) | [phi-4](https://huggingface.co/microsoft/phi-4) |
| Synthetic Scientific Coding from Qwen3-235B-A22B | Text | 1.2B | [Wikimedia](https://dumps.wikimedia.org/) | [Qwen3-235B-A22B](https://huggingface.co/Qwen/Qwen3-235B-A22B-Instruct-2507) |
| Tool Calling Data | Text | 26.2B |  | [Qwen3-235B-A22B-2507](https://huggingface.co/Qwen/Qwen3-235B-A22B-Instruct-2507); [gpt-oss-120b](https://huggingface.co/openai/gpt-oss-120b) |
| Synthetic Essential-Web from QwQ-32B | Text | 28.1B | [Essential-Web](https://huggingface.co/datasets/EssentialAI/essential-web-v1.0) |  [QwQ-32B](https://huggingface.co/Qwen/QwQ-32B) |
| Translated Synthetic Crawl | Text | 389.9B | [Common Crawl](https://commoncrawl.org/) | [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B) |
| Translated Synthetic Wikipedia | Text | 7.9B | [Wikimedia](https://dumps.wikimedia.org/) | [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B) |
| Synthetic Long Context from Qwen3-235B-A22B-Instruct-2507 | Text | Undisclosed | [CORE](https://core.ac.uk/documentation/dataset); [PG-19](https://github.com/google-deepmind/pg19); [DOAB CC BY & CC BY-SA subset](https://www.doabooks.org/en); [NDLTD](https://ndltd.org/thesis-resources/global-etd-search/) | [Qwen3-235B-A22B-Instruct-2507](https://huggingface.co/Qwen/Qwen3-235B-A22B-Instruct-2507) |
| Synthetic Search STEM OPENQ from DeepSeek-R1-0528 | Text | Undisclosed | - | [DeepSeek-R1-0528](https://huggingface.co/deepseek-ai/DeepSeek-R1-0528) |
| Synthetic MCQ from Qwen2.5-32B-Instruct and DeepSeek-R1-0528 | Text | Undisclosed | - | [Qwen2.5-32B-Instruct](https://huggingface.co/Qwen/Qwen2.5-32B-Instruct); [DeepSeek-R1-0528](https://huggingface.co/deepseek-ai/DeepSeek-R1-0528) |
| Synthetic Offline Search MCQA HLE from DeepSeek-R1-0528 | Text | Undisclosed | - | [DeepSeek-R1-0528](https://huggingface.co/deepseek-ai/DeepSeek-R1-0528) |
| Synthetic Offline Search MCQA GPQA from Qwen3-235B-A22B and DeepSeek-R1-0528 | Text | Undisclosed | - | [Qwen3-235B-A22B](https://huggingface.co/Qwen/Qwen3-235B-A22B); [DeepSeek-R1-0528](https://huggingface.co/deepseek-ai/DeepSeek-R1-0528) |
| Synthetic Human Preference from QwQ-32B, Qwen3-30B-A3B, Qwen3-235B-A22B, Qwen3-235B-A22B-Instruct-2507, Mistral-Small-3.1-24B-Instruct-2503, Mistral-Small-3.2-24B-Instruct-2506, MiniMax-M1-80k, MiniMax-M1-40k, Kimi-K2-Instruct, DeepSeek-V3-0324, DeepSeek-R1-0528 | Text | Undisclosed | - | [QwQ-32B](https://huggingface.co/Qwen/QwQ-32B); [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B); [Qwen3-235B-A22B](https://huggingface.co/Qwen/Qwen3-235B-A22B); [Qwen3-235B-A22B-Instruct-2507](https://huggingface.co/Qwen/Qwen3-235B-A22B-Instruct-2507); [Mistral-Small-3.1-24B-Instruct-2503](https://huggingface.co/mistralai/Mistral-Small-3.1-24B-Instruct-2503); [Mistral-Small-3.2-24B-Instruct-2506](https://huggingface.co/mistralai/Mistral-Small-3.2-24B-Instruct-2506); [MiniMax-M1-80k](https://huggingface.co/MiniMaxAI/MiniMax-M1-80k); [MiniMax-M1-40k](https://huggingface.co/MiniMaxAI/MiniMax-M1-40k); [Kimi-K2-Instruct](https://huggingface.co/moonshotai/Kimi-K2-Instruct); [DeepSeek-V3-0324](https://huggingface.co/deepseek-ai/DeepSeek-V3-0324); [DeepSeek-R1-0528](https://huggingface.co/deepseek-ai/DeepSeek-R1-0528) |
| Synthetic Code from Qwen3-32B | Text | Undisclosed | English Common Crawl; English Common Crawl 1.1 | [Qwen3-32B](https://huggingface.co/Qwen/Qwen3-32B) |
| Synthetic OpenCodeReasoning from DeepSeek-R1 | Text | Undisclosed | [OpenCodeReasoning](https://huggingface.co/datasets/nvidia/OpenCodeReasoning) | [DeepSeek-R1](https://huggingface.co/deepseek-ai/DeepSeek-R1) |
| Synthetic LIMO from DeepSeek-R1-0528 | Text | Undisclosed | [LIMO](https://huggingface.co/datasets/GAIR/LIMO) | [DeepSeek-R1-0528](https://huggingface.co/deepseek-ai/DeepSeek-R1-0528) |
| Synthetic SCP from DeepSeek-R1-0528 | Text | Undisclosed | [SCP-116K](https://huggingface.co/datasets/EricLu/SCP-116K) | [DeepSeek-R1-0528](https://huggingface.co/deepseek-ai/DeepSeek-R1-0528) |
| Synthetic Stack Exchange from DeepSeek-R1-0528 | Text | Undisclosed | [Stack Exchange](https://archive.org/details/stackexchange) | [DeepSeek-R1-0528](https://huggingface.co/deepseek-ai/DeepSeek-R1-0528) |
| Synthetic Common Crawl from Qwen3-30B-A3B | Text | Undisclosed | [Common Crawl](https://commoncrawl.org/) | [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B) |
| Synthetic Wikipedia from Qwen3-30B-A3B | Text | Undisclosed | [Wikimedia](https://dumps.wikimedia.org/) | [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B) |
| Synthetic Essential-Web from Qwen3-30B-A3B and Qwen3-235B-A22B-Thinking-2507 | Text | Undisclosed | [Essential-Web](https://huggingface.co/datasets/EssentialAI/essential-web-v1.0) | [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B); [Qwen3-235B-A22B-Thinking-2507](https://huggingface.co/Qwen/Qwen3-235B-A22B-Thinking-2507) |
| Synthetic Textbook Math from Qwen3-30B-A3B, Qwen3-235B-A22B, phi-4 | Text | Undisclosed | [Common Crawl](https://commoncrawl.org/); [FineMath](https://huggingface.co/datasets/HuggingFaceTB/finemath) | [Qwen3-30B-A3B](https://huggingface.co/Qwen/Qwen3-30B-A3B); [Qwen3-235B-A22B](https://huggingface.co/Qwen/Qwen3-235B-A22B); [phi-4](https://huggingface.co/microsoft/phi-4) |
| Synthetic Math and Code from DeepSeek-R1 and DeepSeek-R1-0528 | Text | Undisclosed | [Magicoder-Evol-Instruct-110K](https://huggingface.co/datasets/ise-uiuc/Magicoder-Evol-Instruct-110K); [opc-sft-stage2](https://huggingface.co/datasets/OpenCoder-LLM/opc-sft-stage2); [TACO](https://huggingface.co/datasets/BAAI/TACO); [OpenCodeReasoning](https://huggingface.co/datasets/nvidia/OpenCodeReasoning); [OpenMathReasoning](https://huggingface.co/datasets/nvidia/OpenMathReasoning); [NuminaMath CoT](https://huggingface.co/datasets/AI-MO/NuminaMath-CoT) | [DeepSeek-R1](https://huggingface.co/deepseek-ai/DeepSeek-R1); [DeepSeek-R1-0528](https://huggingface.co/deepseek-ai/DeepSeek-R1-0528) |

### NVIDIA-Sourced Synthetic Datasets (Post-Training)

The supervised fine-tuning data is the text portion of the NVIDIA-Nemotron-3.5-Super post-training data: 81 datasets with 4,494,540 samples in total. Reinforcement learning used 23 environments from the same post-training data (math, science, code, software engineering, tool use, search, instruction following, long context, structured outputs, safety and abstention). The rows below are the corresponding entries from the [NVIDIA-Nemotron-3.5-Super-VL-120B-A12B-BF16](https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B-BF16) model card.

| Dataset | Modality | Dataset Size | Seed Dataset | Model(s) used for generation |
| :---- | :---- | :---- | :---- | :---- |
| Turing Math Data Pack | Text | Undisclosed | [Turing Math Data Pack dataset] | [Undisclosed - purchased dataset] |
| Vendor Terminal Bench-like Tasks from Mercor | Text | Undisclosed | [Terminal bench like tasks curated by the vendor] | [Undisclosed - purchased dataset] |
| Synthetic Text-To-SQL | Text | 96,564 | [In-house Text-to-SQL data] | [gpt-oss-120b] |
| Synthetic Multilingual Safety from Riva-Translate-4B-Instruct-v1.1 | Text | 132,067 | [Safety SFT Data: Ultra] | [nvidia/Riva-Translate-4B-Instruct-v1.1] |
| Synthetic Tulu Instruction Following from DeepSeek-R1-0528 | Text | 105,361 | [Nemotron-X training datasets] | [DeepSeek-R1-0528] |
| Synthetic Identity Data from Qwen3-Next-80B-A3B-Instruct and Qwen3-235B-A22B-Instruct-2507 | Text | 25,992 | [Hand-written prompts] | [Qwen3-Next-80B-A3B-Instruct]; [Qwen3-235B-A22B-Instruct-2507] |
| Synthetic ARC-AGI Ultra Data | Text | 192,016 | [ARC-AGI-2]; [arc dataset collection] | [ARC-AGI-2] |
| Synthetic CUDA 100k | Text | 93,086 | [KernelBook]; [HuggingFace Transformers]; [FlashInfer] | [gpt-oss-120b]; [DeepSeek-R1-0528] |
| Synthetic Long Context from Qwen3-235B-A22B-Instruct-2507 | Text | Undisclosed | [Long-context SFT seed blend (pre-training blend + nano-v1 post-training data)]; [Long-context SFT data: lc_nothink 256k, MRCR 200k, RULER 256k]; [AALCR seed blend: SEC Filings, CC, Wikipedia, FinePDFs, ArXiv, Pile-NIH ExPorter, BioRxiv, PMC Article, USPTO Backgrounds, peS2o, Global Regulations, CORE, Gutenberg (PG-19), DOAB CC-BY, NDLTD, Amps, StackExchange, MathPile, Numinas] | [Qwen/Qwen3-235B-A22B-Thinking-2507]; [deepseek-ai/DeepSeek-R1]; [Qwen3-30B-A3B] |
| Synthetic Search Graph Walk | Text | 6,977 | [Wikidata / Wikipedia KnowledgeBase] | [MiniMaxAI/MiniMax-M2] |
| Synthetic Agentic Code from gpt-oss-120b | Text | 109,086 | [NVAgenticCLIPrompts-v1]; [NVAgenticSkills-v1]; [NVAgenticCLIMultiTurnPrompts-v1] | [openai/gpt-oss-120b] |
| Synthetic Abstention Data from Nemotron Super v3 | Text | Undisclosed | [Go abstention Dataset] | [nvidia/nvidia/nemotron-3-super-v3] |
| Synthetic Long Context Equivalence Rule from Qwen3-235B-A22B-Thinking-2507 and DeepSeek-R1 | Text | Undisclosed | [Long-context SFT data] | [Qwen/Qwen3-235B-A22B-Thinking-2507]; [Deepseek-ai/DeepSeek-R1] |
| Synthetic Instruction Following for RL | Text | Undisclosed | [WildChat-1M]; [LMSYS-340B-Eval Dataset]; [LMSYS-Chat-1M Prompts]; [IFEval]; [IFEvalG] | [Qwen/Qwen3-235B-A22B-Thinking-2507]; [gpt-oss-120b]; [Qwen3-235B-A22B-Instruct-2507] |
| Synthetic Tool Call Schema for RL | Text | 469,983 | [UltraTool]; [ToolEyes]; [AutoTools]; [API-Bank]; [Nemotron-Personas-USA]; [Salesforce xLAM function-calling]; [Glaive function-calling-v2]; [Agent-Ark/Toucan-1.5M] | [DeepSeek-V3.2]; [GLM-4.6]; [gpt-oss-120b]; [Kimi-K2-Instruct] |
| Synthetic Single-Step Tool Use — RL | Text | Approximately 1,433,203 samples | Handwritten prompts; no external seed data | DeepSeek-V3.2; DeepSeek-R1-0528; Qwen3-235B-A22B-Thinking-2507; Qwen3-32B |

### Internally-Generated / User-Sourced Data

| Field | Response |
| :---- | :---- |
| Was data from user interactions with the AI model (e.g. user input and prompts) used to train the model? | No |
| Was data collected from user interactions with NVIDIA's other services or products used to train the model? | No |
| Number of data points | Not Applicable |
| Size per modality | Not Applicable |
| Provider services or products used to collect the data | Not Applicable |

### Self-Sourced Synthetic Data

| Field | Response |
| :---- | :---- |
| Number of data points | Post-training: 4,494,540 supervised fine-tuning samples from 81 datasets; pre-training: not disclosed |
| Overall size per modality | Text: at least 1.6 trillion tokens of pre-training synthetic data with disclosed sizes (table above); post-training synthetic data size not disclosed |
| Generation methods | Rephrasing and translating web, Wikipedia and document text; generating question-answer, multiple-choice, tool-calling, long-context and reasoning data from seed datasets; and distilling step-by-step reasoning traces and solutions for math, code and science problems from teacher models, followed by automated verification and filtering |
| Model(s) used for generation | The models listed in the pre-training synthetic data table above (including Qwen2.5, Qwen3, QwQ-32B, DeepSeek-V3, DeepSeek-R1, phi-4, Mixtral-8x22B, Mistral-NeMo-12B-Instruct, Nemotron-4-340B-Instruct and gpt-oss models) and, for post-training, open models such as GPT-OSS-120B |
| Training data of the generation models | Third-party models were trained by their providers on data described in their own documentation; NVIDIA models are trained on the data described in their model cards and the [Public Summary of Training Content](https://developer.download.nvidia.com/assets/nemo/docs/NVIDIA-Nemotron-Labs-Dory2.0-4B_EU_Training_Content_Summary.pdf) |

</details>

## Testing Datasets

**Data Collection Method by dataset:** Hybrid: Automated, Manually-Collected, Synthetic

**Labeling Method by dataset:** Hybrid: Automated, Manually-Labeled, Synthetic

**Properties:** 13 public benchmarks, listed in the [Benchmarks](#benchmarks) section: agentic tasks (GDPval, 220 tasks; τ³-Banking, 97 tasks; Terminal-Bench 2.1, 89 tasks), knowledge (HLE, 2,158 text-only questions; GPQA Diamond, 198 questions), math (AIME25, 30 problems; AIME26, 30 problems; IMO-AnswerBench, 400 problems), coding (SciCode, 65 problems with 288 subproblems; LiveCodeBench v6, 454 problems; SWE-bench Verified, 500 tasks), instruction following (IFBench, 300 prompts) and long-context reasoning (AA-LCR, 100 questions).  
**Data count:** 4,864 items in total  
**Modality:** Text, including code  
**Nature of content:** Publicly released benchmark questions, problems and agentic tasks with reference answers or automated graders; not intended to contain personal data  
**Linguistic characteristics:** English natural language and source code

## Evaluation Datasets

**Data Collection Method by dataset:** Hybrid: Automated, Manually-Collected, Synthetic

**Labeling Method by dataset:** Hybrid: Automated, Manually-Labeled, Synthetic

**Properties:** 13 public benchmarks, listed in the [Benchmarks](#benchmarks) section: agentic tasks (GDPval, 220 tasks; τ³-Banking, 97 tasks; Terminal-Bench 2.1, 89 tasks), knowledge (HLE, 2,158 text-only questions; GPQA Diamond, 198 questions), math (AIME25, 30 problems; AIME26, 30 problems; IMO-AnswerBench, 400 problems), coding (SciCode, 65 problems with 288 subproblems; LiveCodeBench v6, 454 problems; SWE-bench Verified, 500 tasks), instruction following (IFBench, 300 prompts) and long-context reasoning (AA-LCR, 100 questions).  
**Data count:** 4,864 items in total  
**Modality:** Text, including code  
**Nature of content:** Publicly released benchmark questions, problems and agentic tasks with reference answers or automated graders; not intended to contain personal data  
**Linguistic characteristics:** English natural language and source code

## Inference

* **Acceleration Engine:** llama.cpp
* **Test Hardware:**
    * NVIDIA Hopper H100
    * NVIDIA Blackwell B200
    * NVIDIA Blackwell B300
    * NVIDIA Blackwell DGX Spark

### Other Checkpoint Formats

In addition to this GGUF checkpoint, other versions of Dory2.0-4B are available:

* [**NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16**](https://huggingface.co/nvidia/NVIDIA-Nemotron-Labs-Dory2.0-4B-BF16): BF16 checkpoint for vLLM.
* [**NVIDIA-Nemotron-Labs-Dory2.0-4B-NVFP4**](https://huggingface.co/nvidia/NVIDIA-Nemotron-Labs-Dory2.0-4B-NVFP4): mixed-precision export (NVFP4 and MXFP8 weights, BF16 activations; about 3.5 GB) for vLLM.

## Ethical Considerations

NVIDIA believes Trustworthy AI is a shared responsibility and we have established policies and practices to enable development for a wide array of AI applications. When downloaded or used in accordance with our terms of service, developers should work with their internal model team to ensure this model meets requirements for the relevant industry and use case and addresses unforeseen product misuse.

We advise against circumvention of any provided safety guardrails contained in the Model without a substantially similar guardrail appropriate for your use case. For more details: [Safety](./safety.md) and [Explainability](./explainability.md) Subcards.

For more detailed information on ethical considerations for this model, please see the Model Card++ [Bias](./bias.md), and [Privacy](./privacy.md) Subcards.

Please report model quality, risk, security vulnerabilities or NVIDIA AI Concerns [here](https://www.nvidia.com/en-us/support/submit-security-vulnerability/).