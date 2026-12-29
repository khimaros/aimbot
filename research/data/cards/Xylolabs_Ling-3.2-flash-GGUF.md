---
license: mit
base_model: inclusionAI/Ling-3.2-flash
pipeline_tag: text-generation
library_name: llama.cpp
tags:
- gguf
---
<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://huggingface.co/Xylolabs/Ling-3.2-flash-GGUF/resolve/main/assets/xylolabs-lockup-dark.svg">
  <img class="mx-auto" alt="Xylolabs" src="https://huggingface.co/Xylolabs/Ling-3.2-flash-GGUF/resolve/main/assets/xylolabs-lockup.svg" width="256" height="40">
</picture>
<h1>Ling-3.2-flash-GGUF</h1>
</div>

[Model Zoo run guide](https://modelzoo.xylolabs.com/m/ling-3.2-flash-gguf/) and [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp)

GGUF quants and MTP sidecars of [inclusionAI/Ling-3.2-flash](https://huggingface.co/inclusionAI/Ling-3.2-flash) (`e3042e5f`) for [llama.cpp](https://github.com/ggml-org/llama.cpp) `b13072+`.

## Quickstart with agents

```text
Run https://huggingface.co/Xylolabs/Ling-3.2-flash-GGUF in llama.cpp. Follow "Slowstart for humans" on its card.
```

## Slowstart for humans

Plain decode (non-expert layers on GPU, routed experts in host RAM):

```sh
llama-cli -hf Xylolabs/Ling-3.2-flash-GGUF:Q4_K_M -ngl 99 -ot 'exps=CPU' -c 4096
```

With MTP speculative decoding:

```sh
llama-server -hf Xylolabs/Ling-3.2-flash-GGUF:Q4_K_M --spec-type draft-mtp -ngl 99 -ot 'exps=CPU' --spec-draft-ngl 99 -c 4096
```

Greedy output can differ from plain decoding, because the target's logits shift with batch size.

## Quantizations

|Quantization|Size|WikiText-2 KL|Chat KL|Held-out KL|Mean KL|Rep (16K/32K)|
|---|---:|---:|---:|---:|---:|---|
|**Xylolabs Q4_K_M**|345.84 GB|0.052324|0.249029|0.034438|0.11193|[0 loops](REPCHECK-Q4_K_M.tsv)|
|**Xylolabs IQ4_XS**|317.92 GB|0.059013|0.256225|0.039121|0.11812|[0 loops](REPCHECK-IQ4_XS.tsv)|
|**Xylolabs Q5_K_M**|415.23 GB|0.036748|0.218555|0.027223|0.09418|[0 loops](REPCHECK-Q5_K_M.tsv)|
|**Xylolabs IQ3_M**\*<br>**Xylolabs Q3_K_M**\*|264.06 GB<br>286.54 GB|0.126236<br>0.097887|0.391846<br>0.331764|0.074430<br>0.058487|0.19750<br>0.16271|[0 loops](REPCHECK-IQ3_M.tsv)<br>[0 loops](REPCHECK-Q3_K_M.tsv)|
|**Xylolabs Q8_0**<br>**Xylolabs B200-RAM192**|599.64 GB<br>344.88 GB|0.030200<br>0.069172|0.208566<br>0.303341|0.022288<br>0.043053|0.08702<br>0.13852|[0 loops](REPCHECK-Q8_0.tsv)<br>[0 loops](REPCHECK-B200-RAM192.tsv)|

\* Below 4.5 bits per weight; for memory-limited hosts. Plain decode (MTP off); see [BENCHMARKS.md](BENCHMARKS.md), [accuracy-by-size.csv](accuracy-by-size.csv), and [MANIFEST](MANIFEST). Keep all shards together.

![Mean KL](accuracy-mean-kl-dark.png)
![Top-1](accuracy-top1-dark.png)

## MTP sidecars

Layer-72 MTP sidecars (`--spec-type draft-mtp`).

|Sidecar|Size|IQ3_M CPU (`b13361`)|B200-RAM192 on NVIDIA H200 (`b13072`)|
|---|---:|---|---|
|**Xylolabs Q4_K_M**|6.20 GB|58.0% accept, 1.25x (4.03 -> 5.03)|58.8% accept, 1.05x (14.35 -> 15.07)|
|**Xylolabs Q8_0**|10.07 GB|58.6% accept, 1.24x (4.03 -> 4.99)|60.8% accept, 1.01x (14.35 -> 14.48)|

## Hardware fit

<!-- hardware-fit:start -->
|Hardware|Quant|Size|Placement|
|---|---|---:|---|
|24 GB GPU|`IQ3_M`|264.06 GB|Partial offload, 256 GB+ RAM|
|H100 (80 GB)|`IQ3_M`|264.06 GB|192 GB RAM, partial offload|
|256 GB RAM|`IQ3_M`|264.06 GB|245.9 GiB, tight on CPU|
|NVIDIA H200 (141 GB)|`IQ3_M`|264.06 GB|192 GB RAM, partial offload|
|B200 (180 GB)|`B200-RAM192`|344.88 GB|192 GB RAM, [32K](B200-RAM192-FIT.json) · [cmd](COMMAND-B200-RAM192.txt)|
|B300 (288 GB)|`IQ3_M`|264.06 GB|1 GPU|
<!-- hardware-fit:end -->

Sizes sum shards; allow room for KV cache and MTP sidecar.

## License

MIT License (upstream `inclusionAI/Ling-3.2-flash`). See [LICENSE](LICENSE) and [NOTICE](NOTICE).

---

<!-- verbatim -->
It supports text, image, and video inputs in a 1M-token context window.
<!-- /verbatim -->
