---
license: other
license_name: tencent-hy-license
license_link: LICENSE
base_model:
- tencent/Hy4-flash-FP8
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
  <img class="mx-auto" alt="Xylolabs" src="https://huggingface.co/Xylolabs/Hy4-flash-GGUF/resolve/main/assets/xylolabs-lockup.svg" width="256" height="40">
</picture>
<h1>Hy4 flash GGUF</h1>
</div>

[Model Zoo run guide](https://modelzoo.xylolabs.com/m/hy4-flash-gguf/) and [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp)

The GGUF text weights use Tencent’s [Hy4-flash FP8 checkpoint](https://huggingface.co/tencent/Hy4-flash-FP8). Sidecars: `mmproj-Hy4-flash-Q8_0.gguf` (784.52 MB), `mmproj-Hy4-flash-BF16.gguf` (1.04 GB), and `Hy4-flash.imatrix.gguf` (809.74 MB).

## Quickstart with agents

Give your coding agent this prompt:

```text
Run https://huggingface.co/Xylolabs/Hy4-flash-GGUF in llama.cpp. Follow "Slowstart for humans" on its card.
```

## Slowstart for humans

```sh
llama-server -hf Xylolabs/Hy4-flash-GGUF:Q4M-E4 \
  --override-tensor '^per_layer_token_embd\.weight$=CPU' --load-mode mmap --lazy-mode on \
  -ngl 99 --jinja -c 8192 -np 1
```

`-np 1` raised a single request from 57 to 77 tokens/s with Hy4.1-flash (same architecture); leave it out for several users. Use E4 or E5 with current llama.cpp. `Q4_K_M`, `Q4_K_S`, `Q5_K_M`, `Q6_K`, `Q8_0`, and `NVFP4` need b12755 with `--no-mmproj`. `-hf` also gets the Q8_0 projector for images; `--no-mmproj` leaves it out.

## Hardware fit

|Hardware|Quant|Size|Placement|
|---|---|---:|---|
|24 GB GPU|`IQ2_XXS-E4`|83.07 GB|`-ngl 16`, 18.3 GB GPU / 64.8 GB RAM, 96 GB host|
|32 GB GPU|`IQ2_M-E4`|91.90 GB|`-ngl 20`, 25.9 GB GPU / 66.0 GB RAM, 96 GB host|
|H100 (80 GB)|`IQ3_XXS-E4`|100.53 GB|Engram in host RAM|
|RTX PRO 6000 (96 GB)|`IQ4_XS-E4`|122.58 GB|`-ngl 99`, 86.5 GB GPU / 36.0 GB RAM, 64 GB host|
|128 GB RAM (DGX Spark / Mac Studio)|`Q3_K_M-E4`|114.22 GB|Unified memory|
|192 GB RAM (Mac Studio)|`Q4_K_M`|161.17 GB|Unified memory|
|256 GB RAM (Mac Studio)|`Q6_K`|193.25 GB|Unified memory|
|NVIDIA H200 (141 GB)|`Q4M-E4`|133.45 GB|1 GPU|
|B200 (180 GB)|`Q4_K_M`|161.17 GB|1 GPU|
|B300 (288 GB)|`Q8_0`|228.86 GB|1 GPU|

Weight placement for text at 8K. [Memory budget](BENCHMARKS.md#memory-budget).

## Accuracy

Mean KL against BF16 with FP8 Engram on WikiText-2, chat and held-out text.

| Quant | Size | Mean KL |
|---|---:|---:|
| **Xylolabs Q8_0** | 228.9 GB | 0.1661 |
| **Xylolabs Q6_K** | 193.3 GB | 0.1647 |
| **Xylolabs Q5_K_M** | 176.7 GB | 0.1832 |
| **Xylolabs Q4_K_M** | 161.2 GB | 0.2257 |
| **Xylolabs Q4_K_S** | 155.5 GB | 0.2396 |
| **Xylolabs NVFP4** | 154.9 GB | 0.2756 |
| **Xylolabs Q4M-E5** | 141.4 GB | 0.2412 |
| **Xylolabs Q4M-E4** | 133.5 GB | 0.2467 |
| **Xylolabs IQ4_XS-E4** | 122.6 GB | 0.2580 |
| **Xylolabs Q3_K_M-E4** | 114.2 GB | 0.3677 |
| **Xylolabs IQ3_M-E4** | 108.1 GB | 0.4266 |
| **Xylolabs IQ3_XXS-E4** | 100.5 GB | 0.4863 |
| **Xylolabs IQ2_M-E4** | 91.9 GB | 0.6572 |
| **Xylolabs IQ2_XXS-E4** | 83.1 GB | 0.8635 |

[Benchmarks](BENCHMARKS.md) · [CSV](accuracy-by-size.csv)

![Mean KL](accuracy-mean-kl-dark.png) ![Top-1](accuracy-top1-dark.png)

## Changelog
2026-12-25: Fixed image input on the E4 and E5 files and the matching Q4_K_M. The weight tensors are unchanged. Download again if yours is older.

## License

[Tencent Hy License, Version 1.0](LICENSE) · [NOTICE](NOTICE)
