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
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/XylolabsInc/tensix-bfp-gptq/main/assets/xylolabs-lockup-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/XylolabsInc/tensix-bfp-gptq/main/assets/xylolabs-lockup.svg">
  <img class="mx-auto" alt="Xylolabs" src="https://raw.githubusercontent.com/XylolabsInc/tensix-bfp-gptq/main/assets/xylolabs-lockup.svg" width="256" height="40">
</picture>
<h1>Ling-3.2-flash-GGUF</h1>
</div>

GGUF quants and MTP sidecars of [inclusionAI/Ling-3.2-flash](https://huggingface.co/inclusionAI/Ling-3.2-flash) (`e3042e5f`) for llama.cpp `b13072+` (`b13361`).

## Quantizations

| Quantization | Size | Bits/wt | WikiText-2 KL | Chat KL | Held-out KL | Mean KL | Answers | Rep (16K/32K) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| Q4_K_M | 345.84 GB | 4.91 | 0.052324 | 0.249029 | 0.034438 | 0.11193 | 39/40 | [0 loops](REPCHECK-Q4_K_M.tsv) |
| IQ4_XS | 317.92 GB | 4.51 | 0.059013 | 0.256225 | 0.039121 | 0.11812 | 39/40 | [0 loops](REPCHECK-IQ4_XS.tsv) |
| Q5_K_M | 415.23 GB | 5.89 | 0.036748 | 0.218555 | 0.027223 | 0.09418 | 38/40 | [0 loops](REPCHECK-Q5_K_M.tsv) |
| IQ3_M* | 264.06 GB | 3.75 | 0.126236 | 0.391846 | 0.074430 | 0.19750 | 38/40 | [0 loops](REPCHECK-IQ3_M.tsv) |
| Q3_K_M* | 286.54 GB | 4.06 | 0.097887 | 0.331764 | 0.058487 | 0.16271 | 39/40 | [0 loops](REPCHECK-Q3_K_M.tsv) |
| Q8_0 | 599.64 GB | 8.51 | pending | pending | pending | pending | pending | pending |

\* Below 4.5 bits per weight; for memory-limited hosts. Plain decode (MTP off); see [BENCHMARKS.md](BENCHMARKS.md), [accuracy-by-size.csv](accuracy-by-size.csv), and [MANIFEST](MANIFEST). Keep all splits of a quantization together.

## MTP sidecars

Layer-72 Multi-Token Prediction (`--spec-type draft-mtp`) sidecars for `llama.cpp` `b13072+`:

| Sidecar | Size | IQ3_M CPU (`b13361`) | B200-RAM192 (NVIDIA H200, `b13072`) |
|---|---:|---|---|
| **mtp-Ling-3.2-flash-Q4_K_M.gguf** | 6.20 GB | 58.0% accept, 1.25x (4.03 -> 5.03 tok/s) | 58.8% accept, 1.05x (14.35 -> 15.07 tok/s) |
| **mtp-Ling-3.2-flash-Q8_0.gguf** | 10.07 GB | 58.6% accept, 1.24x (4.03 -> 4.99 tok/s) | 60.8% accept, 1.01x (14.35 -> 14.48 tok/s) |

## Hardware fit

<!-- hardware-fit:start -->
| Preset | GPU | RAM | Ctx | Size | Bits/wt | Mean KL | Answers | Rep | Command |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| **Xylolabs B200-RAM192** | B200 | 192 GB | 32K | 344.88 GB | 4.89 | 0.13852 | 38/40 | [0 loops](REPCHECK-B200-RAM192.tsv) | [cmd](COMMAND-B200-RAM192.txt) |
<!-- hardware-fit:end -->

## Run with llama.cpp

Plain decode (non-expert layers on GPU, routed experts in host RAM):

```sh
llama-cli -m Ling-3.2-flash-Q4_K_M-00001-of-00008.gguf -ngl 99 -ot 'exps=CPU' -c 4096 -cnv
```

With MTP speculative decoding (local or `-hf`):

```sh
llama-server -m Ling-3.2-flash-Q4_K_M-00001-of-00008.gguf \
  -md mtp-Ling-3.2-flash-Q4_K_M.gguf --spec-type draft-mtp \
  -ngl 99 -ot 'exps=CPU' --spec-draft-ngl 99 -c 4096

llama-server -hf Xylolabs/Ling-3.2-flash-GGUF:Q4_K_M --spec-type draft-mtp \
  -ngl 99 -ot 'exps=CPU' --spec-draft-ngl 99 -c 4096
```

## License

MIT License (upstream `inclusionAI/Ling-3.2-flash`). See [LICENSE](LICENSE) and [NOTICE](NOTICE).

## Updates

- 2026-12-18: Measured `mtp-Q4_K_M` on `B200-RAM192` (58.8% accept, 1.05x; same-session `Q8_0`: 60.8%, 1.01x).

---

<!-- verbatim -->
It supports text, image, and video inputs in a 1M-token context window.
<!-- /verbatim -->
