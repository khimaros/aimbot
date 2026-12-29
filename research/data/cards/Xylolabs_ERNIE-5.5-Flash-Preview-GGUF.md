---
license: apache-2.0
base_model:
- baidu/ERNIE-5.5-Flash-Preview
base_model_relation: quantized
library_name: gguf
pipeline_tag: text-generation
language:
- en
- zh
tags:
- gguf
- llama-cpp
- quantized
- moe
---
<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/XylolabsInc/tensix-bfp-gptq/main/assets/xylolabs-lockup-dark.svg">
  <img class="mx-auto" alt="Xylolabs" src="https://raw.githubusercontent.com/XylolabsInc/tensix-bfp-gptq/main/assets/xylolabs-lockup.svg" width="256" height="40">
</picture>
<h1>ERNIE-5.5-Flash-Preview GGUF</h1>
</div>

[Model Zoo run guide](https://modelzoo.xylolabs.com/m/ernie-5.5-flash-preview-gguf/) and [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp)

GGUF quants of Baidu's [ERNIE-5.5-Flash-Preview](https://huggingface.co/baidu/ERNIE-5.5-Flash-Preview) for llama.cpp, without the DSpark draft head. They need llama.cpp built from pull request [#31925](https://github.com/ggml-org/llama.cpp/pull/31925) (commit `7d9d5c35`).

## Quickstart with agents

Give your coding agent this prompt:

```text
Run https://huggingface.co/Xylolabs/ERNIE-5.5-Flash-Preview-GGUF in llama.cpp. Follow "Slowstart for humans" on its card.
```

## Slowstart for humans

Each quant is split into 5 parts; download one quant and point llama.cpp at the first part.

```sh
hf download Xylolabs/ERNIE-5.5-Flash-Preview-GGUF --include '*IQ2_XXS*' --local-dir .
hf download Xylolabs/ERNIE-5.5-Flash-Preview-GGUF --include chat_template.jinja --local-dir .
git clone https://github.com/ggml-org/llama.cpp && cd llama.cpp
git fetch origin pull/31925/head:ernie5_5 && git checkout 7d9d5c35117dc67a70fb0ec6e0fb9e104633c158
cmake -B build -DGGML_CUDA=ON && cmake --build build -j --target llama-server
./build/bin/llama-server -m ../ERNIE-5.5-Flash-Preview-IQ2_XXS-00001-of-00005.gguf --jinja --chat-template-file ../chat_template.jinja -ngl 99 -c 32768
```

## Accuracy

Against the original weights.

|Quant|Size|WikiText-2 KL|top-1|Chat KL|top-1|Held-out KL|top-1|
|---|---:|---:|---:|---:|---:|---:|---:|
|**Xylolabs Q3_K_M**|138.51 GB|0.159302|88.93%|0.034455|93.82%|0.064832|91.10%|
|**Xylolabs IQ3_XXS**|127.23 GB|0.225180|86.94%|0.050677|92.61%|0.101372|87.88%|
|**Xylolabs Q2_K**|108.21 GB|0.451899|80.26%|0.099800|88.94%|0.197415|83.57%|
|**Xylolabs IQ2_XXS**|82.84 GB|0.781156|72.97%|0.251677|84.04%|0.370447|78.00%|
|**Xylolabs IQ1_M**|72.97 GB|1.119074|66.62%|0.404082|79.51%|0.622966|70.45%|

The importance matrix `ERNIE-5.5-Flash-Preview.imatrix` (1.10 GB) is included. All files and rivals: [BENCHMARKS.md](./BENCHMARKS.md)

<img src="https://huggingface.co/Xylolabs/ERNIE-5.5-Flash-Preview-GGUF/resolve/main/accuracy-mean-kl-dark.png" alt="Mean KL divergence by quant size">

<img src="https://huggingface.co/Xylolabs/ERNIE-5.5-Flash-Preview-GGUF/resolve/main/accuracy-top1-dark.png" alt="Top-1 agreement by quant size">

## Hardware

|Memory|File|Context|
|---|---|---:|
|80 GB (H100)|`IQ1_M` (73.0 GB)|32K|
|96 GB (RTX PRO 6000)|`IQ2_XXS` (82.8 GB)|64K|
|128 GB (DGX Spark)|`Q2_K` (108.2 GB)|64K|
|141 GB (H200)|`IQ3_XXS` (127.2 GB)|64K|
|180 GB (B200) and up|`Q3_K_M` (138.5 GB)|256K|

Each file is the one with the lowest mean KL that fits with its KV cache and 1 GB of buffers.

## License

Apache License 2.0 (`LICENSE`, from Baidu's release); we converted the weights to GGUF and quantized them.

