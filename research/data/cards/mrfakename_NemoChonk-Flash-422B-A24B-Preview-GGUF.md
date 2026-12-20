---
license: other
license_name: mistral-5-ecosystem-open-weight-license
license_link: LICENSE.md
base_model: mistralai/NemoChonk-Flash-422B-A24B-Preview
tags:
- gguf
- llama.cpp
- mistral
- mistral5
- nemochonk
- moe
- mxfp4
- quantized
- conversational
language:
- en
- fr
- de
- es
- pt
- it
- ja
- ko
- ru
- zh
---

# NemoChonk-Flash-422B-A24B-Preview (GGUF)

GGUF quantizations of [**mistralai/NemoChonk-Flash-422B-A24B-Preview**](https://huggingface.co/mistralai/NemoChonk-Flash-422B-A24B-Preview) (Mistral 5 Flash Preview: ~422B total / ~24B active parameters, 1M context window).

> [!IMPORTANT]
> **Custom `llama.cpp` fork required:** NemoChonk (`mistral5` architecture: Gated DeltaProduct linear attention with `P=3` Householder steps and `decay_lower_bound=-20.0`, 3-stream Wide Residual connections, NoPE Sparse MQA + DSA Lightning Indexer, Latent Shortcut MoE with logit-space router bias, Clamped ReLU²) is not yet in upstream `llama.cpp`.
>
> Build and run using the **`nemochonk`** branch of [**fakerybakery/llama.cpp**](https://github.com/fakerybakery/llama.cpp/tree/nemochonk) (verified against the PyTorch reference with `cos_sim = 0.99994` / `top1 = 8/8` on both Nano and Flash configs).

> **Related repositories:**
> - **Hugging Face Transformers (HF):** [mrfakename/NemoChonk-Flash-422B-A24B-Preview-HF](https://huggingface.co/mrfakename/NemoChonk-Flash-422B-A24B-Preview-HF)
> - **`llama.cpp` fork (`nemochonk` branch):** [fakerybakery/llama.cpp](https://github.com/fakerybakery/llama.cpp/tree/nemochonk)
> - **95B Nano sibling (GGUF):** [mrfakename/NemoChonk-Nano-95B-A7B-Preview-GGUF](https://huggingface.co/mrfakename/NemoChonk-Nano-95B-A7B-Preview-GGUF)

## Available Quantizations

All files are split at ≤40 GB per shard for Hugging Face Hub compatibility. Sensitive control/routing/indexing tensors (`indexer.*`, `wide_res*`, `ssm_alpha`, `ssm_beta`, `ssm_conv1d`, `ffn_gate_inp`) are kept unquantized (F32/BF16), and latent MoE projections (`ffn_routed_down`, `ffn_routed_up`) are kept at ≥Q8_0.

| Quant | Folder | Shards | Total Size | Notes |
| --- | --- | :---: | ---: | --- |
| **`MXFP4_MOE`** *(Recommended)* | [`MXFP4_MOE/`](MXFP4_MOE/) | 7 | **233.45 GB** | Preserves Mistral's native MXFP4 routed experts **losslessly**; non-experts quantized to `Q8_0`. Best quality-per-byte. |
| `Q3_K_M` | [`Q3_K_M/`](Q3_K_M/) | 6 | **210.55 GB** | Smallest footprint; requantized from native MXFP4 experts + BF16 trunk. |
| `Q4_K_M` | [`Q4_K_M/`](Q4_K_M/) | 8 | **264.00 GB** | Standard 4-bit K-quant mix; requantized from native MXFP4 experts + BF16 trunk. |
| `Q6_K` | [`Q6_K/`](Q6_K/) | 10 | **347.02 GB** | High-precision 6-bit K-quant mix (note: experts originate from MXFP4). |
| `Q8_0` | [`Q8_0/`](Q8_0/) | 13 | **449.07 GB** | Near-lossless 8-bit representation of dequantized MXFP4 experts + BF16 trunk. |

*(Text-only GGUF; vision projector `mmproj` and `mtp_*` speculative-decoding head are not included in these files.)*

## How to Build & Run

### 1. Build `fakerybakery/llama.cpp` (`nemochonk` branch)

```bash
git clone --branch nemochonk --depth 1 https://github.com/fakerybakery/llama.cpp.git
cd llama.cpp

# CPU / Apple Silicon (Metal is auto-enabled on macOS)
cmake -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build --target llama-cli llama-server -j

# For NVIDIA CUDA, add -DGGML_CUDA=ON:
# cmake -B build -DCMAKE_BUILD_TYPE=Release -DGGML_CUDA=ON
# cmake --build build --target llama-cli llama-server -j
```

### 2. Run directly with `llama-cli`

```bash
./build/bin/llama-cli \
  -hf mrfakename/NemoChonk-Flash-422B-A24B-Preview-GGUF:MXFP4_MOE \
  --jinja \
  -c 32768 \
  --temp 1.0 --top-p 1.0 --min-p 0.005 \
  -p "How many primes are there below 100?"
```

Or download a quant folder first (e.g., `MXFP4_MOE/`) and point `-m` at the first shard (`-00001-of-00007.gguf`); `llama.cpp` automatically loads the remaining shards.

### 3. OpenAI-compatible server

```bash
./build/bin/llama-server \
  -hf mrfakename/NemoChonk-Flash-422B-A24B-Preview-GGUF:MXFP4_MOE \
  --jinja \
  -c 32768 \
  --port 8080
```

## License

Distributed under the [Mistral 5 Ecosystem Open-Weight License](LICENSE.md), matching the original `mistralai/NemoChonk-Flash-422B-A24B-Preview` release.
