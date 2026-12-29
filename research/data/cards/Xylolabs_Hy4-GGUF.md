---
license: other
license_name: tencent-hy-license
license_link: LICENSE
base_model:
- tencent/Hy4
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
- hy4
- moe
- multimodal
---
<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://huggingface.co/Xylolabs/Hy4-GGUF/resolve/main/assets/xylolabs-lockup-dark.svg">
  <img class="mx-auto" alt="Xylolabs" src="https://huggingface.co/Xylolabs/Hy4-GGUF/resolve/main/assets/xylolabs-lockup.svg" width="256" height="40">
</picture>
<h1>Hy4 GGUF</h1>
</div>

[Model Zoo run guide](https://modelzoo.xylolabs.com/m/hy4-gguf/) and [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp)

Quantized [tencent/Hy4](https://huggingface.co/tencent/Hy4) (`c10c0de5`) with Q8_0 and BF16 vision projectors.

## Quickstart with agents

Give your coding agent this prompt:

```text
Run https://huggingface.co/Xylolabs/Hy4-GGUF in llama.cpp. Follow "Slowstart for humans" on its card.
```

## Slowstart for humans

Use the [Hy4 vision build](https://github.com/ggml-org/llama.cpp/pull/32517). Keep all 13 shards together. Load shard 1.

```sh
git clone https://github.com/ggml-org/llama.cpp && cd llama.cpp
git fetch origin pull/32517/head:hy4 && git checkout hy4
cmake -B build -DCMAKE_BUILD_TYPE=Release && cmake --build build -j --target llama-cli llama-mtmd-cli
hf download Xylolabs/Hy4-GGUF --include 'Hy4-Q4_K_M-?????-of-?????*' --local-dir .
./build/bin/llama-cli -m Hy4-Q4_K_M-00001-of-00013.gguf -ngl 99 --jinja -c 8192
```

For CUDA, add `-DGGML_CUDA=ON`. Limit `--ubatch-size` to 8192.

For images, run `hf download Xylolabs/Hy4-GGUF mmproj-Hy4-Q8_0.gguf --local-dir .`. Use `llama-mtmd-cli` with the same `-m` and `--mmproj mmproj-Hy4-Q8_0.gguf`.

## Hardware fit

|Hardware|Quant|Size|Placement|
|---|---|---:|---|
|24 GB GPU|`IQ2_XXS`|219.36 GB|`-ngl 5`, 17.5 GB GPU / 201.9 GB RAM, 256 GB host|
|32 GB GPU|`IQ2_XXS`|219.36 GB|`-ngl 8`, 25.7 GB GPU / 193.6 GB RAM, 256 GB host|
|H100 (80 GB)|`IQ2_XXS`|219.36 GB|3 GPUs|
|RTX PRO 6000 (96 GB)|`IQ2_XXS`|219.36 GB|`-ngl 30`, 86.2 GB GPU / 133.1 GB RAM, 192 GB host|
|256 GB RAM (Mac Studio)|`IQ2_XXS`|219.36 GB|Unified memory|
|Mac Studio (512 GB)|`IQ3_S`|328.03 GB|Unified memory|
|NVIDIA H200 (141 GB)|`IQ2_XXS`|219.36 GB|2 GPUs|
|B200 (180 GB)|`IQ3_S`|328.03 GB|2 GPUs|
|B300 (288 GB)|`IQ2_XXS`|219.36 GB|1 GPU|

[Memory budget for 8K text](BENCHMARKS.md#memory-budget).

Calibration: `Hy4.imatrix.gguf`.

## Accuracy

Mean KL and top-1 vs. BF16 on WikiText-2, chat, and held-out text.

|Quant|Size|WikiText-2 KL|top-1|Chat KL|top-1|Held-out KL|top-1|
|---|---:|---:|---:|---:|---:|---:|---:|
|**Xylolabs Q8_0**|818.5 GB|0.0373|94.6%|0.1187|93.3%|0.0173|96.0%|
|**Xylolabs Q6_K**|638.3 GB|0.0431|93.8%|0.1235 †|92.8%|0.0188|95.5%|
|**Xylolabs Q4_K_M**|464.1 GB|0.0920|90.8%|0.1590 †|91.3%|0.0408|93.8%|
|**Xylolabs IQ3_S**|328.0 GB|0.3237|82.8%|0.2851 †|87.3%|0.1535|88.1%|
|**Xylolabs IQ2_XXS**|219.4 GB|0.8881|70.1%|0.5610 †|80.7%|0.4522|80.3%|

† Calibration overlaps the chat test text; compare WikiText-2 and held-out.

[Benchmarks](BENCHMARKS.md) · [CSV](accuracy-by-size.csv) · [Files and hashes](MANIFEST)

![Mean KL divergence by text-model GGUF size](accuracy-mean-kl-dark.png)
![Top-1 accuracy by text-model GGUF size](accuracy-top1-dark.png)

## License and notices

[Tencent Hy License, Version 1.0](LICENSE) · [NOTICE](NOTICE)
