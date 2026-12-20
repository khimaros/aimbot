---
license: other
license_name: tencent-hy-license
license_link: LICENSE
base_model:
- tencent/Hy4-flash
base_model_relation: quantized
library_name: gguf
pipeline_tag: image-text-to-text
language:
- en
- zh
tags:
- gguf
- llama-cpp
- quantized
- hy4-flash
- moe
- multimodal
---
<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://huggingface.co/Xylolabs/Hy4-flash-GGUF/resolve/main/assets/xylolabs-lockup-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://huggingface.co/Xylolabs/Hy4-flash-GGUF/resolve/main/assets/xylolabs-lockup.svg">
  <img class="mx-auto" alt="Xylolabs" src="https://huggingface.co/Xylolabs/Hy4-flash-GGUF/resolve/main/assets/xylolabs-lockup.svg" width="256" height="40">
</picture>
<h1>Hy4 flash GGUF</h1>
</div>

The GGUF text weights use Tencent’s [Hy4-flash FP8 checkpoint](https://huggingface.co/tencent/Hy4-flash-FP8). Q8_0 and BF16 vision projectors are available separately.

## Hardware fit

| Hardware | Quant | Size | Placement |
|---|---|---:|---|
| 24 GB GPU | `IQ2_XXS-E4` | 83.07 GB | Partial offload, 96 GB host RAM |
| H100 (80 GB) | `IQ3_XXS-E4` | 100.53 GB | Engram in host RAM |
| DGX Spark (128 GB) | `Q3_K_M-E4` | 114.22 GB | Unified memory |
| Mac Studio (256 GB) | `Q6_K` | 193.25 GB | Unified memory |
| NVIDIA H200 (141 GB) | `Q4M-E4` | 133.45 GB | 1 GPU |
| B200 (180 GB) | `Q4_K_M` | 161.17 GB | 1 GPU |
| B300 (288 GB) | `Q8_0` | 228.86 GB | 1 GPU |

Sizes sum both text GGUF shards. Allow room for the KV cache, buffers and the 0.8 GB Q8_0 vision projector.

## Run with llama.cpp

The [Hy4-flash build](https://github.com/ggml-org/llama.cpp/pull/32517) supports the Engram flags below. Keep both shards together.

```sh
git fetch origin pull/32517/head:hy4-flash && git checkout hy4-flash
llama-cli -m Hy4-flash-Q4_K_M-00001-of-00002.gguf \
  --override-tensor '^per_layer_token_embd\.weight$=CPU' --load-mode mmap --lazy-mode on \
  -ngl 99 --jinja -c 8192
```

Read the [Model Zoo run guide](https://modelzoo.xylolabs.com/m/hy4-flash-gguf/) for build instructions. For images, load `mmproj-Hy4-flash-Q8_0.gguf` with `llama-mtmd-cli`.

## Accuracy

Mean KL against BF16 with FP8 Engram on WikiText-2, chat and held-out text.

| Quant | Size | Mean KL | Answers |
|---|---:|---:|---:|
| **Xylolabs Q8_0** | 228.9 GB | 0.1661 | 5/5 |
| **Xylolabs Q6_K** | 193.3 GB | 0.1647 | 5/5 |
| **Xylolabs Q5_K_M** | 176.7 GB | 0.1832 | 5/5 |
| **Xylolabs Q4_K_M** | 161.2 GB | 0.2257 | 5/5 |
| **Xylolabs Q4_K_S** | 155.5 GB | 0.2396 | 5/5 |
| **Xylolabs Q4M-E5** | 141.4 GB | 0.2412 | 5/5 |
| **Xylolabs Q4M-E4** | 133.5 GB | 0.2467 | 5/5 |
| **Xylolabs Q3_K_M-E4** | 114.2 GB | 0.3677 | 5/5 |
| **Xylolabs IQ2_XXS-E4** | 83.1 GB | 0.8635 | 5/5 |
| [**Xylolabs NVFP4**](./tree/main), `Hy4-flash-NVFP4-00001-of-00002.gguf` + `Hy4-flash-NVFP4-00002-of-00002.gguf` | 154.9 GB | 0.2756 | 5/5 |
| **Xylolabs IQ2_M-E4** | 91.9 GB | 0.6572 | 5/5 |
| **Xylolabs IQ3_XXS-E4** | 100.5 GB | 0.4863 | 5/5 |
| **Xylolabs IQ3_M-E4** | 108.1 GB | 0.4266 | 5/5 |
| **Xylolabs IQ4_XS-E4** | 122.6 GB | 0.2580 | 5/5 |

[Benchmarks](BENCHMARKS.md) · [CSV](accuracy-by-size.csv)

![Mean KL](accuracy-mean-kl-dark.png)
![Top-1](accuracy-top1-dark.png)

## License

[Tencent Hy License, Version 1.0](LICENSE) · [NOTICE](NOTICE)
