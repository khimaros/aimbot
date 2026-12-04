---
license: apache-2.0
base_model: openbmb/MiniCPM5-15B-A2.5B
base_model_relation: quantized
library_name: gguf
pipeline_tag: text-generation
tags:
- gguf
- llama-cpp
---

<div align="center">

<img class="block dark:hidden mx-auto" src="https://raw.githubusercontent.com/XylolabsInc/tensix-bfp-gptq/main/assets/xylolabs-lockup.svg" alt="Xylolabs" width="256" height="40">
<img class="hidden dark:block mx-auto" src="https://raw.githubusercontent.com/XylolabsInc/tensix-bfp-gptq/main/assets/xylolabs-lockup-dark.svg" alt="Xylolabs" width="256" height="40">

<h1>MiniCPM5-15B-A2.5B GGUF</h1>

[![Base model](https://img.shields.io/badge/base-openbmb%2FMiniCPM5--15B--A2.5B-blue)](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B)
[![Formats](https://img.shields.io/badge/formats-BF16%20%2F%20Q8__0%20%2F%20MIX--Q6__K%20%2F%20MIX--Q5__K__M%20%2F%20MIX--Q5__K__S%20%2F%20MIX--Q4__K__M%20%2F%20MIX--Q4__K__S%20%2F%20MIX--IQ4__XS%20%2F%20MIX--IQ4__NL%20%2F%20MIX--Q3__K__L%20%2F%20MIX--Q3__K__M%20%2F%20MIX--Q3__K__S%20%2F%20MIX--IQ3__M%20%2F%20MIX--IQ3__S%20%2F%20MIX--IQ3__XS%20%2F%20MIX--IQ3__XXS%20%2F%20MIX--IQ2__M%20%2F%20MIX--IQ2__S%20%2F%20MIX--IQ2__XS%20%2F%20MIX--IQ2__XXS%20%2F%20MIX--IQ1__M-5B2C83)](#files)
[![License](https://img.shields.io/badge/license-apache--2.0-green)](https://huggingface.co/Xylolabs/MiniCPM5-15B-A2.5B-GGUF/blob/main/LICENSE)
[![Code](https://img.shields.io/badge/code-llama.cpp-black)](https://github.com/ggml-org/llama.cpp/tree/b12847)

</div>

Instruction-tuned weights from [openbmb/MiniCPM5-15B-A2.5B](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B) for llama.cpp.

## Files

| File | Parts | Size |
|---|---:|---:|
| [`MiniCPM5-15B-A2.5B-BF16.gguf`](./MiniCPM5-15B-A2.5B-BF16.gguf) | 1 | 30.028 GB |
| [`MiniCPM5-15B-A2.5B-Q8_0.gguf`](./MiniCPM5-15B-A2.5B-Q8_0.gguf) | 1 | 15.972 GB |
| [`MiniCPM5-15B-A2.5B-MIX-Q6_K.gguf`](./MiniCPM5-15B-A2.5B-MIX-Q6_K.gguf) | 1 | 12.680 GB |
| [`MiniCPM5-15B-A2.5B-MIX-Q5_K_M.gguf`](./MiniCPM5-15B-A2.5B-MIX-Q5_K_M.gguf) | 1 | 11.344 GB |
| [`MiniCPM5-15B-A2.5B-MIX-Q5_K_S.gguf`](./MiniCPM5-15B-A2.5B-MIX-Q5_K_S.gguf) | 1 | 10.876 GB |
| [`MiniCPM5-15B-A2.5B-MIX-Q4_K_M.gguf`](./MiniCPM5-15B-A2.5B-MIX-Q4_K_M.gguf) | 1 | 9.617 GB |
| [`MiniCPM5-15B-A2.5B-MIX-Q4_K_S.gguf`](./MiniCPM5-15B-A2.5B-MIX-Q4_K_S.gguf) | 1 | 9.177 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ4_XS.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ4_XS.gguf) | 1 | 8.752 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ4_NL.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ4_NL.gguf) | 1 | 9.617 GB |
| [`MiniCPM5-15B-A2.5B-MIX-Q3_K_L.gguf`](./MiniCPM5-15B-A2.5B-MIX-Q3_K_L.gguf) | 1 | 7.500 GB |
| [`MiniCPM5-15B-A2.5B-MIX-Q3_K_M.gguf`](./MiniCPM5-15B-A2.5B-MIX-Q3_K_M.gguf) | 1 | 7.322 GB |
| [`MiniCPM5-15B-A2.5B-MIX-Q3_K_S.gguf`](./MiniCPM5-15B-A2.5B-MIX-Q3_K_S.gguf) | 1 | 7.032 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ3_M.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ3_M.gguf) | 1 | 7.390 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ3_S.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ3_S.gguf) | 1 | 7.032 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ3_XS.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ3_XS.gguf) | 1 | 6.560 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ3_XXS.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ3_XXS.gguf) | 1 | 6.395 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ2_M.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ2_M.gguf) | 1 | 5.579 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ2_S.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ2_S.gguf) | 1 | 5.045 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ2_XS.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ2_XS.gguf) | 1 | 4.843 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ2_XXS.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ2_XXS.gguf) | 1 | 4.444 GB |
| [`MiniCPM5-15B-A2.5B-MIX-IQ1_M.gguf`](./MiniCPM5-15B-A2.5B-MIX-IQ1_M.gguf) | 1 | 3.941 GB |
| [`imatrix.gguf`](./imatrix.gguf) | 1 | 163.73 MB |

## How to run

Requires llama.cpp b12847 or newer.

```sh
llama-cli -m MiniCPM5-15B-A2.5B-MIX-Q4_K_M.gguf -c 32768 -ngl 99 --min-p 0
```

## Accuracy

The charts average WikiText-2, chat, and held-out scores against the BF16 GGUF.

| Quant | Size | WikiText-2 KL | top-1 | Chat KL | top-1 | Held-out KL | top-1 | Answer check |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Q8_0 | 15.972 GB | 0.007007 | 95.971% | 0.006021 | 96.777% | 0.007679 | 95.221% | 6/6 |
| MIX-Q6_K | 12.680 GB | 0.008048 | 95.892% | 0.006247 | 96.630% | 0.008928 | 94.902% | 6/6 |
| MIX-Q5_K_M | 11.344 GB | 0.010731 | 95.343% | 0.007603 | 96.287% | 0.011200 | 94.105% | 6/6 |
| MIX-Q5_K_S | 10.876 GB | 0.011675 | 94.804% | 0.008740 | 96.275% | 0.013217 | 93.676% | 6/6 |
| MIX-IQ4_NL | 9.617 GB | 0.023991 | 93.157% | 0.015185 | 94.963% | 0.023468 | 92.304% | 6/6 |
| MIX-Q4_K_M | 9.617 GB | 0.021845 | 93.029% | 0.013910 | 94.816% | 0.021136 | 92.623% | 6/6 |
| MIX-Q4_K_S | 9.177 GB | 0.026359 | 92.608% | 0.018090 | 94.142% | 0.028794 | 91.311% | 4/6 |
| MIX-IQ4_XS | 8.752 GB | 0.029879 | 92.059% | 0.020034 | 93.909% | 0.032484 | 91.042% | 5/6 |
| MIX-Q3_K_L | 7.500 GB | 0.072477 | 87.902% | 0.044586 | 90.515% | 0.069455 | 87.047% | 6/6 |
| MIX-IQ3_M | 7.390 GB | 0.077382 | 87.755% | 0.046528 | 90.490% | 0.078238 | 86.887% | 5/6 |
| MIX-Q3_K_M | 7.322 GB | 0.078045 | 87.461% | 0.047920 | 90.515% | 0.076417 | 86.409% | 5/6 |
| MIX-IQ3_S | 7.032 GB | 0.087396 | 86.559% | 0.058277 | 89.277% | 0.102415 | 84.926% | 5/6 |
| MIX-Q3_K_S | 7.032 GB | 0.085984 | 86.745% | 0.059525 | 89.412% | 0.103131 | 84.056% | 5/6 |
| MIX-IQ3_XS | 6.560 GB | 0.121831 | 84.520% | 0.070293 | 88.909% | 0.117128 | 84.020% | 4/6 |
| MIX-IQ3_XXS | 6.395 GB | 0.121970 | 84.402% | 0.083038 | 88.076% | 0.141276 | 82.353% | 4/6 |
| MIX-IQ2_M | 5.579 GB | 0.216634 | 79.696% | 0.138380 | 83.713% | 0.224433 | 77.451% | 5/6 |
| MIX-IQ2_S | 5.045 GB | 0.310208 | 76.794% | 0.225442 | 80.380% | 0.361931 | 70.882% | 4/6 |
| MIX-IQ2_XS | 4.843 GB | 0.360971 | 74.353% | 0.256605 | 78.909% | 0.409043 | 69.779% | 4/6 |
| MIX-IQ2_XXS | 4.444 GB | 0.470729 | 70.294% | 0.338806 | 76.348% | 0.514767 | 67.096% | 4/6 |
| MIX-IQ1_M | 3.941 GB | 0.805248 | 63.069% | 0.667559 | 66.973% | 0.873925 | 57.034% | 3/6 |
| AtomicChat Q8_0 | 15.972 GB | 0.007007 | 95.971% | 0.006021 | 96.777% | 0.007679 | 95.221% | 6/6 |
| AtomicChat Q6_K | 12.340 GB | 0.019669 | 93.500% | 0.013265 | 94.779% | 0.020638 | 92.377% | 6/6 |
| AtomicChat Q5_K_M | 10.679 GB | 0.025279 | 92.275% | 0.017127 | 94.020% | 0.025470 | 91.556% | 6/6 |
| AtomicChat AD-Q4_K_M | 9.301 GB | 0.033028 | 91.167% | 0.023271 | 93.468% | 0.037518 | 90.735% | 6/6 |
| AtomicChat AD-IQ3_XXS | 6.192 GB | 0.178777 | 80.961% | 0.127566 | 85.074% | 0.195588 | 78.836% | 6/6 |
| AtomicChat AD-IQ1-mixed-4.84GB | 4.844 GB | 0.516434 | 69.441% | 0.356810 | 74.963% | 0.467148 | 67.745% | 4/6 |
| bartowski Q8_0 | 15.972 GB | 0.007007 | 95.971% | 0.006021 | 96.777% | 0.007679 | 95.221% | 6/6 |
| bartowski Q6_K_L | 13.981 GB | 0.007636 | 95.931% | 0.005839 | 96.716% | 0.008588 | 95.355% | 6/6 |
| bartowski Q6_K | 13.331 GB | 0.007967 | 96.118% | 0.006151 | 96.863% | 0.008395 | 94.951% | 6/6 |
| bartowski Q6_K_S | 12.721 GB | 0.008215 | 95.765% | 0.006659 | 96.630% | 0.008751 | 94.816% | 6/6 |
| bartowski Q5_K_M | 11.635 GB | 0.011479 | 94.843% | 0.007770 | 96.360% | 0.011432 | 94.461% | 5/6 |
| bartowski Q5_K_S | 10.876 GB | 0.011892 | 94.706% | 0.009346 | 96.066% | 0.013882 | 93.627% | 5/6 |
| bartowski Q4_K_L | 10.591 GB | 0.019067 | 93.441% | 0.012375 | 95.784% | 0.018123 | 93.137% | 6/6 |
| bartowski IQ4_NL | 9.776 GB | 0.025039 | 92.873% | 0.016295 | 94.914% | 0.024223 | 92.279% | 6/6 |
| bartowski Q4_K_M | 9.776 GB | 0.023475 | 92.824% | 0.014758 | 95.000% | 0.022259 | 92.488% | 6/6 |
| bartowski Q4_1 | 9.523 GB | 0.068518 | 88.137% | 0.045068 | 91.593% | 0.071873 | 87.169% | 5/6 |
| bartowski Q4_K_S | 9.118 GB | 0.027631 | 92.569% | 0.021085 | 94.118% | 0.032285 | 90.686% | 5/6 |
| bartowski Q4_0 | 8.647 GB | 0.095800 | 85.382% | 0.066669 | 88.493% | 0.103829 | 84.020% | 5/6 |
| bartowski IQ4_XS | 8.631 GB | 0.032141 | 91.843% | 0.025728 | 93.162% | 0.038723 | 89.841% | 5/6 |
| bartowski IQ3_M | 8.006 GB | 0.062171 | 88.216% | 0.039169 | 91.287% | 0.060953 | 87.843% | 5/6 |
| bartowski Q3_K_L | 8.006 GB | 0.060033 | 88.108% | 0.040676 | 91.176% | 0.061124 | 87.782% | 5/6 |
| bartowski Q3_K_M | 7.511 GB | 0.076362 | 87.078% | 0.049771 | 90.282% | 0.079199 | 86.152% | 6/6 |
| bartowski IQ3_XS | 7.001 GB | 0.098042 | 85.441% | 0.068760 | 88.824% | 0.116235 | 83.676% | 5/6 |
| bartowski Q3_K_S | 6.996 GB | 0.091905 | 85.990% | 0.071927 | 88.223% | 0.130048 | 82.243% | 5/6 |
| bartowski IQ3_XXS | 6.848 GB | 0.110192 | 85.706% | 0.066783 | 89.510% | 0.110573 | 84.559% | 4/6 |
| bartowski Q2_K | 6.014 GB | 0.266181 | 77.471% | 0.185910 | 83.027% | 0.268869 | 75.355% | 5/6 |
| bartowski IQ2_M | 5.806 GB | 0.210868 | 80.157% | 0.130643 | 85.208% | 0.217079 | 76.973% | 4/6 |
| bartowski IQ2_S | 5.289 GB | 0.306104 | 76.471% | 0.206717 | 81.569% | 0.333667 | 73.260% | 5/6 |
| llama.cpp Q4_K_M | 9.116 GB | 0.136202 | 83.833% | 0.110249 | 86.017% | 0.151349 | 81.973% | 5/6 |
| openbmb Q8_0 | 15.972 GB | 0.007007 | 95.971% | 0.006021 | 96.777% | 0.007679 | 95.221% | 6/6 |
| openbmb Q4_K_M | 9.116 GB | 0.044520 | 90.088% | 0.030525 | 92.047% | 0.048098 | 88.848% | 5/6 |

[Accuracy CSV](./accuracy-by-size.csv)

<img src="./accuracy-mean-kl-dark.png" alt="Mean KL divergence by file size">

<img src="./accuracy-top1-dark.png" alt="Top-1 agreement by file size">

## Which file for your hardware

| Hardware | Memory | File | Context |
|---|---|---|---:|
| RTX 4090 / RTX 3090 | 24 GB | `MiniCPM5-15B-A2.5B-Q8_0.gguf` (16.0 GB) | 32K |
| RTX 5090 | 32 GB | `MiniCPM5-15B-A2.5B-Q8_0.gguf` (16.0 GB) | 32K |
| RTX 6000 Ada, or 2 x 24 GB | 48 GB | `MiniCPM5-15B-A2.5B-BF16.gguf` (30.0 GB) | 32K |
| One H100 | 80 GB | `MiniCPM5-15B-A2.5B-BF16.gguf` (30.0 GB) | 32K |
| RTX PRO 6000 Blackwell (GDDR7) | 96 GB | `MiniCPM5-15B-A2.5B-BF16.gguf` (30.0 GB) | 32K |
| DGX Spark | 128 GB unified | `MiniCPM5-15B-A2.5B-BF16.gguf` (30.0 GB) | 32K |
| Mac Studio M5 Max | 128 GB unified | `MiniCPM5-15B-A2.5B-BF16.gguf` (30.0 GB) | 32K |
| One H200 (HBM3e) | 141 GB | `MiniCPM5-15B-A2.5B-BF16.gguf` (30.0 GB) | 32K |
| One B200 | 192 GB | `MiniCPM5-15B-A2.5B-BF16.gguf` (30.0 GB) | 32K |
| Mac Studio M5 Ultra | 256 GB unified | `MiniCPM5-15B-A2.5B-BF16.gguf` (30.0 GB) | 32K |
| Mac Studio M5 Ultra | 512 GB unified | `MiniCPM5-15B-A2.5B-BF16.gguf` (30.0 GB) | 32K |
| One B300 (HBM3e) | 288 GB | `MiniCPM5-15B-A2.5B-BF16.gguf` (30.0 GB) | 32K |

## License and notices

Apache License 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

## Updates

- 2026-12-05: Added the GGUF files and accuracy results.

## Upstream model card

<!-- verbatim -->

<div align="center">
<img src="https://raw.githubusercontent.com/OpenBMB/MiniCPM/main/assets/minicpm_logo.png" width="500em" />
</div>

<p align="center">
<a href="https://arxiv.org/pdf/2506.07900" target="_blank">MiniCPM Tech Report</a> |
<a href="https://modelbest.feishu.cn/wiki/UtWxwcERfiRIpIkBOjuc3h9tn1D" target="_blank">MiniCPM Wiki(Chinese)</a> |
<a href="https://github.com/OpenBMB/MiniCPM" target="_blank">GitHub Repo</a> |
<a href="https://openbmb.cn/ultradata/" target="_blank">UltraData</a> |
<a href="https://huggingface.co/spaces/openbmb/MiniCPM5-15B-A2.5B-Demo" target="_blank">Online Demo</a>
</p>

<p align="center">
English |
<a href="https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B/blob/main/README-cn.md" target="_blank">中文</a>
</p>

## ✨ Highlights

MiniCPM5-15B-A2.5B is a sparse Mixture-of-Experts (MoE) model in the MiniCPM5 series, designed for on-device agents.

- 📱 **An efficient foundation model for on-device agents**: Built for on-device agents, MiniCPM5-15B-A2.5B delivers efficient inference locally on phones and PCs. It is compatible with agent harnesses such as Codex, Claude Code, DeepSeek Harness, and WorkBuddy, and offers general-purpose work-agent and coding-agent capabilities. It provides reliable agent services while keeping users' private data entirely on-device.
- ⚡ **On-device inference speed**: On an iPhone 18 Pro Max with no memory constraints, MiniCPM5-15B-A2.5B reaches a decoding speed of 52 tokens/s. Building on LES 1.0, MiniCPM5-15B-A2.5B further introduces native prefetch-routing training, improving expert-prefetch prediction accuracy by an average of about 11%. With about 3 GB of memory usage, it reaches 30 tokens/s on an iPhone 18 Pro Max.
- 🏆 **The top-performing LLM under 20B**: MiniCPM5-15B-A2.5B demonstrates exceptional capability density, outperforming Qwen3.6-35B-A3B in overall capability with less than half the total parameter count of Qwen3.6-35B-A3B. On the AA-Index benchmark, it scores 11 and ranks first among models under 20B.
- 🧠 **IMO/CMO gold-medal-level reasoning**: MiniCPM5-15B-A2.5B officially participated in the 2026 Chinese Mathematical Olympiad (CMO 2026) finals, earning an official gold-medal certification with a score of 123 out of 126. This model also achieved a score of 32 in a self-evaluation on the 2026 International Mathematical Olympiad (IMO 2026), surpassing the gold-medal cutoff of 29. MiniCPM5-15B-A2.5B is the first on-device model to reach IMO gold-medal level.

<div style="margin-top:18px"><svg viewBox="0 0 950 570" xmlns="http://www.w3.org/2000/svg">
<text x="16" y="28" font-size="16" font-weight="600" fill="currentColor">Capability Radar by Dimension</text>
<g class="radar-legend" font-size="13" fill="currentColor" stroke-width="1.7">
<line x1="154" x2="182" y1="62" y2="62" stroke="#1D6FD0" stroke-width="2.4"/>
<text x="190" y="67" font-weight="700">MiniCPM5-15B-A2.5B</text>
<line x1="365" x2="393" y1="62" y2="62" stroke="#d35727" stroke-dasharray="8 4"/>
<text x="401" y="67">Qwen3.6-35B-A3B</text>
<line x1="576" x2="604" y1="62" y2="62" stroke="#7750ab" stroke-dasharray="3 3"/>
<text x="612" y="67">Qwen3.5-35B-A3B</text>
<line x1="154" x2="182" y1="86" y2="86" stroke="#168361" stroke-dasharray="11 4"/>
<text x="190" y="91">Gemma-4-26B-A4B-it</text>
<line x1="365" x2="393" y1="86" y2="86" stroke="#b13e69" stroke-dasharray="7 3 2 3"/>
<text x="401" y="91">LFM2.5-24B-A2B</text>
<line x1="576" x2="604" y1="86" y2="86" stroke="#8796a8" stroke-dasharray="2 4"/>
<text x="612" y="91">Nemotron-Lightning-30B-A3B</text>
</g>
<g class="radar-plot" transform="translate(135 40)">
<polygon points="340.0,255.0 364.7,265.3 375.0,290.0 364.7,314.7 340.0,325.0 315.3,314.7 305.0,290.0 315.3,265.3" fill="none" stroke="rgba(128,128,128,0.18)" stroke-width="0.8"/>
<polygon points="340.0,220.0 389.5,240.5 410.0,290.0 389.5,339.5 340.0,360.0 290.5,339.5 270.0,290.0 290.5,240.5" fill="none" stroke="rgba(128,128,128,0.18)" stroke-width="0.8"/>
<polygon points="340.0,185.0 414.2,215.8 445.0,290.0 414.2,364.2 340.0,395.0 265.8,364.2 235.0,290.0 265.8,215.8" fill="none" stroke="rgba(128,128,128,0.18)" stroke-width="0.8"/>
<polygon points="340.0,150.0 439.0,191.0 480.0,290.0 439.0,389.0 340.0,430.0 241.0,389.0 200.0,290.0 241.0,191.0" fill="none" stroke="rgba(128,128,128,0.18)" stroke-width="0.8"/>
<polygon points="340.0,115.0 463.7,166.3 515.0,290.0 463.7,413.7 340.0,465.0 216.3,413.7 165.0,290.0 216.3,166.3" fill="none" stroke="rgba(29,111,208,0.28)" stroke-width="1"/>
<g stroke="rgba(128,128,128,0.25)" stroke-width="0.8">
<line x1="340.0" y1="255.0" x2="340.0" y2="115.0"/>
<line x1="364.7" y1="265.3" x2="463.7" y2="166.3"/>
<line x1="375.0" y1="290.0" x2="515.0" y2="290.0"/>
<line x1="364.7" y1="314.7" x2="463.7" y2="413.7"/>
<line x1="340.0" y1="325.0" x2="340.0" y2="465.0"/>
<line x1="315.3" y1="314.7" x2="216.3" y2="413.7"/>
<line x1="305.0" y1="290.0" x2="165.0" y2="290.0"/>
<line x1="315.3" y1="265.3" x2="216.3" y2="166.3"/>
</g>
<g font-size="12" font-weight="600" fill="currentColor">
<text x="340.0" y="83.5" text-anchor="middle">General Knowledge<tspan class="radar-range" x="340.0" dy="15">Score range: 15-75</tspan></text>
<text x="486.0" y="144.0">Math<tspan class="radar-range" x="486.0" dy="15">Score range: 25-85</tspan></text>
<text x="546.5" y="287.0">Code<tspan class="radar-range" x="546.5" dy="15">Score range: 15-75</tspan></text>
<text x="486.0" y="436.0">Instruction Following<tspan class="radar-range" x="486.0" dy="15">Score range: 25-85</tspan></text>
<text x="340.0" y="496.5" text-anchor="middle">Long Context<tspan class="radar-range" x="340.0" dy="15">Score range: 25-85</tspan></text>
<text x="194.0" y="436.0" text-anchor="end">Tool Use<tspan class="radar-range" x="194.0" dy="15">Score range: 10-70</tspan></text>
<text x="133.5" y="287.0" text-anchor="end">Coding Agent<tspan class="radar-range" x="133.5" dy="15">Score range: 0-60</tspan></text>
<text x="194.0" y="144.0" text-anchor="end">General Agent<tspan class="radar-range" x="194.0" dy="15">Score range: 0-60</tspan></text>
</g>
<g class="radar-series" fill="none" stroke-width="1.7" stroke-linejoin="round">
<polygon points="340.0,127.9 433.6,196.4 469.0,290.0 434.8,384.8 340.0,443.3 237.8,392.2 194.6,290.0 248.8,198.8" stroke="#d35727" stroke-dasharray="8 4"><title>Qwen3.6-35B-A3B</title></polygon>
<polygon points="340.0,127.7 432.6,197.4 465.9,290.0 440.4,390.4 340.0,444.0 241.8,388.2 203.2,290.0 255.9,205.9" stroke="#7750ab" stroke-dasharray="3 3"><title>Qwen3.5-35B-A3B</title></polygon>
<polygon points="340.0,130.4 426.0,204.0 468.6,290.0 447.6,397.6 340.0,416.9 253.5,376.5 223.0,290.0 256.9,206.9" stroke="#168361" stroke-dasharray="11 4"><title>Gemma-4-26B-A4B-it</title></polygon>
<polygon points="340.0,142.8 421.2,208.8 438.5,290.0 430.6,380.6 340.0,353.7 248.2,381.8 238.3,290.0 256.2,206.2" stroke="#b13e69" stroke-dasharray="7 3 2 3"><title>LFM2.5-24B-A2B</title></polygon>
<polygon points="340.0,174.4 415.1,214.9 441.2,290.0 432.1,382.1 340.0,392.8 255.6,374.4 228.7,290.0 254.7,204.7" stroke="#8796a8" stroke-dasharray="2 4"><title>Nemotron-Lightning-30B-A3B</title></polygon>
<polygon points="340.0,129.2 450.1,179.9 491.8,290.0 432.7,382.7 340.0,437.3 226.3,403.7 189.4,290.0 242.4,192.4" fill="#1D6FD0" fill-opacity="0.10" stroke="#1D6FD0" stroke-width="2.4"><title>MiniCPM5-15B-A2.5B</title></polygon>
</g>
<circle cx="340.0" cy="129.2" r="3" fill="#1D6FD0"/>
<circle cx="450.1" cy="179.9" r="3" fill="#1D6FD0"/>
<circle cx="491.8" cy="290.0" r="3" fill="#1D6FD0"/>
<circle cx="432.7" cy="382.7" r="3" fill="#1D6FD0"/>
<circle cx="340.0" cy="437.3" r="3" fill="#1D6FD0"/>
<circle cx="226.3" cy="403.7" r="3" fill="#1D6FD0"/>
<circle cx="189.4" cy="290.0" r="3" fill="#1D6FD0"/>
<circle cx="242.4" cy="192.4" r="3" fill="#1D6FD0"/>
</g>
</svg></div>

## 🎬 Showcase

MiniCPM5-15B-A2.5B completes several agent tasks on its own, entirely on-device — planning, calling tools, and working step by step until each task is finished.

<p align="center">
<a href="https://youtu.be/wLtfCsiK6BQ"><img src="https://img.youtube.com/vi/wLtfCsiK6BQ/maxresdefault.jpg" width="720"></a>
</p>

## Model List

Use this list to choose the model format that matches your runtime:

**MiniCPM5-15B-A2.5B**

- **[MiniCPM5-15B-A2.5B](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-15B-A2.5B) · BF16 final release (post-trained with RL + OPD) **👈 you are here**
- **[MiniCPM5-15B-A2.5B-SFT](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-SFT)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-15B-A2.5B-SFT) · BF16 SFT-only checkpoint (before RL / OPD)
- **[MiniCPM5-15B-A2.5B-Midtrain](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-Midtrain)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-15B-A2.5B-Midtrain) · BF16 mid-training checkpoint (before SFT)
- **[MiniCPM5-15B-A2.5B-Base](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-Base)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-15B-A2.5B-Base) · BF16 base checkpoint (pre-training only)
- **[MiniCPM5-15B-A2.5B-GGUF](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-GGUF)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-15B-A2.5B-GGUF) · GGUF for llama.cpp / Ollama / LM Studio
- **[MiniCPM5-15B-A2.5B-Q3_gud-LCO-GGUF](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-Q3_gud-LCO-GGUF)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-15B-A2.5B-Q3_gud-LCO-GGUF) · Q3_gud quantized GGUF version for [llama.cpp-omni](https://github.com/tc-mb/llama.cpp-omni)
- **[MiniCPM5-15B-A2.5B-Q4_K_M-LCO-GGUF](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-Q4_K_M-LCO-GGUF)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-15B-A2.5B-Q4_K_M-LCO-GGUF) · Q4_K_M quantized GGUF version for [llama.cpp-omni](https://github.com/tc-mb/llama.cpp-omni)
- **[MiniCPM5-15B-A2.5B-MLX](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-MLX)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-15B-A2.5B-MLX) · MLX 4-bit for MLX-VLM on Apple Silicon
- **[MiniCPM5-15B-A2.5B-GPTQ](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-GPTQ)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-15B-A2.5B-GPTQ) · GPTQ / 4bit quantized model
- **[MiniCPM5-15B-A2.5B-LiteRT](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-LiteRT)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-15B-A2.5B-LiteRT) · the LiteRT-LM version of MiniCPM5-15B-A2.5B

**Other models in the MiniCPM5 series:**

<details>
<summary>MiniCPM5-2B</summary>

- **[MiniCPM5-2B](https://huggingface.co/openbmb/MiniCPM5-2B)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-2B) · BF16 final release (post-trained with RL + OPD)
- **[MiniCPM5-2B-SFT](https://huggingface.co/openbmb/MiniCPM5-2B-SFT)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-2B-SFT) · BF16 SFT-only checkpoint (before RL / OPD)
- **[MiniCPM5-2B-Midtrain](https://huggingface.co/openbmb/MiniCPM5-2B-Midtrain)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-2B-Midtrain) · BF16 mid-training checkpoint (before SFT)
- **[MiniCPM5-2B-Base](https://huggingface.co/openbmb/MiniCPM5-2B-Base)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-2B-Base) · BF16 base checkpoint (pre-training only)
- **[MiniCPM5-2B-GGUF](https://huggingface.co/openbmb/MiniCPM5-2B-GGUF)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-2B-GGUF) · GGUF for llama.cpp / Ollama / LM Studio
- **[MiniCPM5-2B-MLX](https://huggingface.co/openbmb/MiniCPM5-2B-MLX)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-2B-MLX) · MLX / 4bit for Apple Silicon
- **[MiniCPM5-2B-GPTQ](https://huggingface.co/openbmb/MiniCPM5-2B-GPTQ)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-2B-GPTQ) · GPTQ / 4bit quantized model
- **[MiniCPM5-2B-LiteRT](https://huggingface.co/litert-community/MiniCPM5-2B)** · [ModelScope](https://www.modelscope.cn/models/litert-community/MiniCPM5-2B) · the LiteRT-LM version of MiniCPM5-2B

</details>

<details>
<summary>MiniCPM5-1B</summary>

- **[MiniCPM5-1B](https://huggingface.co/openbmb/MiniCPM5-1B)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-1B) · BF16 final release (post-trained with RL + OPD)
- **[MiniCPM5-1B-SFT](https://huggingface.co/openbmb/MiniCPM5-1B-SFT)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-1B-SFT) · BF16 SFT-only checkpoint (before RL / OPD)
- **[MiniCPM5-1B-Base](https://huggingface.co/openbmb/MiniCPM5-1B-Base)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-1B-Base) · BF16 base checkpoint (pre-training only)
- **[MiniCPM5-1B-GGUF](https://huggingface.co/openbmb/MiniCPM5-1B-GGUF)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-1B-GGUF) · GGUF for llama.cpp / Ollama / LM Studio
- **[MiniCPM5-1B-MLX](https://huggingface.co/openbmb/MiniCPM5-1B-MLX)** · [ModelScope](https://www.modelscope.cn/models/OpenBMB/MiniCPM5-1B-MLX) · MLX / 4bit for Apple Silicon

</details>

## Model Information

MiniCPM5-15B-A2.5B has the following features:

- **Type**: Causal Language Model
- **Architecture**: `MiniCPM5MoEForCausalLM`
- **Number of Parameters**: 15B in total and 2.5B activated
- **Hidden Size**: 2,048
- **Vocabulary Size**: 130,560
- **Number of Layers**: 28
- **Gated Attention**:
  - **Attention Heads (GQA)**: 32 Q heads / 2 KV heads
  - **Head Dimension**: 128
- **Feed-forward Network**:
  - **Layer 0**: Dense MLP with an intermediate size of 8,192
  - **Layers 1–27**: MoE
    - **Routed Experts**: 160
    - **Activated Experts**: **16 routed + 1 shared**
    - **Expert Intermediate Size**: 512
- **Context Length**: 524,288

## Introduction

MiniCPM5-15B-A2.5B is a sparse Mixture-of-Experts (MoE) model, designed for native on-device agents. It runs locally on phones, PCs, and other edge devices, providing general work, coding, tool-use, and complex reasoning capabilities under constrained resources. The model supports hybrid thinking and long-context understanding, enabling it to fit into real personal workflows while keeping data and execution on the user's device.

## Evaluation Results

With only 15B total and 2.5B activated parameters, MiniCPM5-15B-A2.5B achieves outstanding performance, outperforming both 30B-class MoE models and 10B-class dense models. Among all compared MoE baselines, it ranks first on 22 out of 36 benchmarks across general knowledge, math, coding, long context, tool use, and agentic tasks. Even when compared against some 30B-class dense models, it maintains competitive performance, demonstrating exceptional capability density.

<div style="margin-top:18px">
<svg viewBox="0 0 1010 1570" xmlns="http://www.w3.org/2000/svg" font-family="-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,'PingFang SC','Microsoft YaHei',sans-serif">
<text x="4" y="30" font-size="24" font-weight="700" fill="#1D6FD0">MiniCPM5-15B-A2.5B Benchmark Comparison</text>
<g transform="translate(0,44)">
<rect x="200" y="4" width="92" height="1398" fill="#1D6FD0" fill-opacity="0.08"/>
<text x="467.0" y="21" text-anchor="middle" font-size="13" font-weight="600" fill="#1D6FD0">MoE</text>
<line x1="296" x2="638" y1="29.5" y2="29.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="712.0" y="21" text-anchor="middle" font-size="13" font-weight="600" fill="#1D6FD0">10B-class Dense</text>
<line x1="646" x2="778" y1="29.5" y2="29.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="894.0" y="21" text-anchor="middle" font-size="13" font-weight="600" fill="#1D6FD0">30B-class Dense</text>
<line x1="786" x2="1002" y1="29.5" y2="29.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="246.0" y="40.1" text-anchor="middle" font-size="14" font-weight="600" fill="#1D6FD0">MiniCPM5-</text>
<text x="246.0" y="57.6" text-anchor="middle" font-size="14" font-weight="600" fill="#1D6FD0">15B-A2.5B</text>
<text x="327.0" y="53.6" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Qwen3.6-</text>
<text x="327.0" y="69.2" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">35B-A3B</text>
<text x="397.0" y="53.6" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Qwen3.5-</text>
<text x="397.0" y="69.2" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">35B-A3B</text>
<text x="467.0" y="53.6" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Gemma-4-</text>
<text x="467.0" y="69.2" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">26B-A4B-it</text>
<text x="537.0" y="53.6" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">LFM2.5-</text>
<text x="537.0" y="69.2" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">24B-A2B</text>
<text x="607.0" y="45.8" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Nemotron-</text>
<text x="607.0" y="61.4" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Lightning-</text>
<text x="607.0" y="77.0" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">30B-A3B</text>
<text x="677.0" y="53.6" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Qwen3.5-</text>
<text x="677.0" y="69.2" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">9B</text>
<text x="747.0" y="53.6" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Gemma-4-</text>
<text x="747.0" y="69.2" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">12B-it</text>
<text x="817.0" y="53.6" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Qwen3.6-</text>
<text x="817.0" y="69.2" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">27B</text>
<text x="887.0" y="53.6" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Qwen3.5-</text>
<text x="887.0" y="69.2" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">27B</text>
<text x="964.0" y="53.6" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Muse-</text>
<text x="964.0" y="69.2" text-anchor="middle" font-size="12.5" font-weight="500" fill="#1D6FD0">Glimmer-30B</text>
<line x1="4" x2="1006" y1="83" y2="83" stroke="#1D6FD0" stroke-width="2"/>
<rect x="4" y="84" width="1002" height="30" fill="#1D6FD0" fill-opacity="0.03"/>
<text x="18" y="104.0" font-size="13" font-weight="600" fill="currentColor">Average</text>
<text x="246.0" y="104.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">64.4</text>
<text x="327.0" y="104.0" text-anchor="middle" font-size="14" fill="currentColor">59.9</text>
<text x="397.0" y="104.0" text-anchor="middle" font-size="14" fill="currentColor">58.7</text>
<text x="467.0" y="104.0" text-anchor="middle" font-size="14" fill="currentColor">55.1</text>
<text x="537.0" y="104.0" text-anchor="middle" font-size="14" fill="currentColor">49.5</text>
<text x="607.0" y="104.0" text-anchor="middle" font-size="14" fill="currentColor">47.9</text>
<text x="677.0" y="104.0" text-anchor="middle" font-size="14" fill="currentColor">53.7</text>
<text x="747.0" y="104.0" text-anchor="middle" font-size="14" fill="currentColor">51.9</text>
<text x="817.0" y="104.0" text-anchor="middle" font-size="14" fill="currentColor">63.0</text>
<text x="887.0" y="104.0" text-anchor="middle" font-size="14" fill="currentColor">63.2</text>
<text x="964.0" y="104.0" text-anchor="middle" font-size="14" fill="currentColor">61.5</text>
<line x1="4" x2="1006" y1="113.5" y2="113.5" stroke="#808080" stroke-opacity="0.15"/>
<rect x="4" y="114" width="1002" height="26" fill="#1D6FD0" fill-opacity="0.14"/>
<text x="14" y="131.5" font-size="13" font-weight="600" fill="#1D6FD0">General Knowledge</text>
<line x1="4" x2="1006" y1="139.5" y2="139.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="18" y="160.0" font-size="13" font-weight="600" fill="currentColor">MMLU-Pro</text>
<text x="246.0" y="160.0" text-anchor="middle" font-size="14" fill="currentColor">83.5</text>
<text x="327.0" y="160.0" text-anchor="middle" font-size="14" fill="currentColor">84.7</text>
<text x="397.0" y="160.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">85.0</text>
<text x="467.0" y="160.0" text-anchor="middle" font-size="14" fill="currentColor">83.9</text>
<text x="537.0" y="160.0" text-anchor="middle" font-size="14" fill="currentColor">75.8</text>
<text x="607.0" y="160.0" text-anchor="middle" font-size="14" fill="currentColor">80.6</text>
<text x="677.0" y="160.0" text-anchor="middle" font-size="14" fill="currentColor">81.6</text>
<text x="747.0" y="160.0" text-anchor="middle" font-size="14" fill="currentColor">77.2</text>
<text x="817.0" y="160.0" text-anchor="middle" font-size="14" fill="currentColor">85.7</text>
<text x="887.0" y="160.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">85.8</text>
<text x="964.0" y="160.0" text-anchor="middle" font-size="14" fill="currentColor">83.4</text>
<line x1="4" x2="1006" y1="169.5" y2="169.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="190.0" font-size="13" font-weight="600" fill="currentColor">MMLU-Redux</text>
<text x="246.0" y="190.0" text-anchor="middle" font-size="14" fill="currentColor">92.5</text>
<text x="327.0" y="190.0" text-anchor="middle" font-size="14" fill="currentColor">93.0</text>
<text x="397.0" y="190.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">93.3</text>
<text x="467.0" y="190.0" text-anchor="middle" font-size="14" fill="currentColor">91.9</text>
<text x="537.0" y="190.0" text-anchor="middle" font-size="14" fill="currentColor">87.6</text>
<text x="607.0" y="190.0" text-anchor="middle" font-size="14" fill="currentColor">38.7</text>
<text x="677.0" y="190.0" text-anchor="middle" font-size="14" fill="currentColor">90.9</text>
<text x="747.0" y="190.0" text-anchor="middle" font-size="14" fill="currentColor">90.4</text>
<text x="817.0" y="190.0" text-anchor="middle" font-size="14" fill="currentColor">93.3</text>
<text x="887.0" y="190.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">93.6</text>
<text x="964.0" y="190.0" text-anchor="middle" font-size="14" fill="currentColor">85.6</text>
<line x1="4" x2="1006" y1="199.5" y2="199.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="220.0" font-size="13" font-weight="600" fill="currentColor">AA-HLE-Diamond</text>
<text x="246.0" y="220.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">8.0</text>
<text x="259.6" y="215.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="327.0" y="220.0" text-anchor="middle" font-size="14" fill="currentColor">6.9</text>
<text x="340.6" y="215.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="397.0" y="220.0" text-anchor="middle" font-size="14" fill="currentColor">4.9</text>
<text x="467.0" y="220.0" text-anchor="middle" font-size="14" fill="currentColor">6.2</text>
<text x="480.6" y="215.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="537.0" y="220.0" text-anchor="middle" font-size="14" fill="currentColor">5.2</text>
<text x="607.0" y="220.0" text-anchor="middle" font-size="14" fill="currentColor">4.0</text>
<text x="677.0" y="220.0" text-anchor="middle" font-size="14" fill="currentColor">4.8</text>
<text x="690.6" y="215.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="747.0" y="220.0" text-anchor="middle" font-size="14" fill="currentColor">4.4</text>
<text x="817.0" y="220.0" text-anchor="middle" font-size="14" fill="currentColor">6.6</text>
<text x="887.0" y="220.0" text-anchor="middle" font-size="14" fill="currentColor">6.2</text>
<text x="964.0" y="220.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">8.3</text>
<line x1="4" x2="1006" y1="229.5" y2="229.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="250.0" font-size="13" font-weight="600" fill="currentColor">GPQA-Diamond</text>
<text x="246.0" y="250.0" text-anchor="middle" font-size="14" fill="currentColor">84.4</text>
<text x="327.0" y="250.0" text-anchor="middle" font-size="14" fill="currentColor">84.1</text>
<text x="397.0" y="250.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">84.5</text>
<text x="467.0" y="250.0" text-anchor="middle" font-size="14" fill="currentColor">79.2</text>
<text x="537.0" y="250.0" text-anchor="middle" font-size="14" fill="currentColor">77.1</text>
<text x="607.0" y="250.0" text-anchor="middle" font-size="14" fill="currentColor">72.7</text>
<text x="677.0" y="250.0" text-anchor="middle" font-size="14" fill="currentColor">80.6</text>
<text x="747.0" y="250.0" text-anchor="middle" font-size="14" fill="currentColor">75.3</text>
<text x="817.0" y="250.0" text-anchor="middle" font-size="14" fill="currentColor">84.2</text>
<text x="887.0" y="250.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">85.8</text>
<text x="964.0" y="250.0" text-anchor="middle" font-size="14" fill="currentColor">82.9</text>
<line x1="4" x2="1006" y1="259.5" y2="259.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="280.0" font-size="13" font-weight="600" fill="currentColor">RBench</text>
<text x="246.0" y="280.0" text-anchor="middle" font-size="14" fill="currentColor">76.2</text>
<text x="327.0" y="280.0" text-anchor="middle" font-size="14" fill="currentColor">78.7</text>
<text x="397.0" y="280.0" text-anchor="middle" font-size="14" fill="currentColor">80.1</text>
<text x="467.0" y="280.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">80.8</text>
<text x="537.0" y="280.0" text-anchor="middle" font-size="14" fill="currentColor">69.8</text>
<text x="607.0" y="280.0" text-anchor="middle" font-size="14" fill="currentColor">51.8</text>
<text x="677.0" y="280.0" text-anchor="middle" font-size="14" fill="currentColor">76.2</text>
<text x="747.0" y="280.0" text-anchor="middle" font-size="14" fill="currentColor">75.8</text>
<text x="817.0" y="280.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">82.8</text>
<text x="887.0" y="280.0" text-anchor="middle" font-size="14" fill="currentColor">82.2</text>
<text x="964.0" y="280.0" text-anchor="middle" font-size="14" fill="currentColor">76.4</text>
<line x1="4" x2="1006" y1="289.5" y2="289.5" stroke="#808080" stroke-opacity="0.15"/>
<rect x="4" y="290" width="1002" height="26" fill="#1D6FD0" fill-opacity="0.14"/>
<text x="14" y="307.5" font-size="13" font-weight="600" fill="#1D6FD0">Math</text>
<line x1="4" x2="1006" y1="315.5" y2="315.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="18" y="336.0" font-size="13" font-weight="600" fill="currentColor">AIME 2025</text>
<text x="246.0" y="336.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">97.3</text>
<text x="327.0" y="336.0" text-anchor="middle" font-size="14" fill="currentColor">92.3</text>
<text x="397.0" y="336.0" text-anchor="middle" font-size="14" fill="currentColor">91.9</text>
<text x="467.0" y="336.0" text-anchor="middle" font-size="14" fill="currentColor">88.3</text>
<text x="537.0" y="336.0" text-anchor="middle" font-size="14" fill="currentColor">84.8</text>
<text x="607.0" y="336.0" text-anchor="middle" font-size="14" fill="currentColor">87.1</text>
<text x="677.0" y="336.0" text-anchor="middle" font-size="14" fill="currentColor">86.3</text>
<text x="747.0" y="336.0" text-anchor="middle" font-size="14" fill="currentColor">81.9</text>
<text x="817.0" y="336.0" text-anchor="middle" font-size="14" fill="currentColor">92.9</text>
<text x="887.0" y="336.0" text-anchor="middle" font-size="14" fill="currentColor">92.3</text>
<text x="964.0" y="336.0" text-anchor="middle" font-size="14" fill="currentColor">94.6</text>
<line x1="4" x2="1006" y1="345.5" y2="345.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="366.0" font-size="13" font-weight="600" fill="currentColor">AIME 2026</text>
<text x="246.0" y="366.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">95.8</text>
<text x="327.0" y="366.0" text-anchor="middle" font-size="14" fill="currentColor">89.2</text>
<text x="397.0" y="366.0" text-anchor="middle" font-size="14" fill="currentColor">91.7</text>
<text x="467.0" y="366.0" text-anchor="middle" font-size="14" fill="currentColor">87.5</text>
<text x="537.0" y="366.0" text-anchor="middle" font-size="14" fill="currentColor">82.7</text>
<text x="607.0" y="366.0" text-anchor="middle" font-size="14" fill="currentColor">86.0</text>
<text x="677.0" y="366.0" text-anchor="middle" font-size="14" fill="currentColor">87.9</text>
<text x="747.0" y="366.0" text-anchor="middle" font-size="14" fill="currentColor">82.1</text>
<text x="817.0" y="366.0" text-anchor="middle" font-size="14" fill="currentColor">94.4</text>
<text x="887.0" y="366.0" text-anchor="middle" font-size="14" fill="currentColor">93.1</text>
<text x="964.0" y="366.0" text-anchor="middle" font-size="14" fill="currentColor">93.1</text>
<line x1="4" x2="1006" y1="375.5" y2="375.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="396.0" font-size="13" font-weight="600" fill="currentColor">HMMT Feb 2026</text>
<text x="246.0" y="396.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">90.0</text>
<text x="327.0" y="396.0" text-anchor="middle" font-size="14" fill="currentColor">80.9</text>
<text x="397.0" y="396.0" text-anchor="middle" font-size="14" fill="currentColor">78.0</text>
<text x="467.0" y="396.0" text-anchor="middle" font-size="14" fill="currentColor">76.0</text>
<text x="537.0" y="396.0" text-anchor="middle" font-size="14" fill="currentColor">71.0</text>
<text x="607.0" y="396.0" text-anchor="middle" font-size="14" fill="currentColor">71.6</text>
<text x="677.0" y="396.0" text-anchor="middle" font-size="14" fill="currentColor">71.6</text>
<text x="747.0" y="396.0" text-anchor="middle" font-size="14" fill="currentColor">63.8</text>
<text x="817.0" y="396.0" text-anchor="middle" font-size="14" fill="currentColor">84.5</text>
<text x="887.0" y="396.0" text-anchor="middle" font-size="14" fill="currentColor">81.4</text>
<text x="964.0" y="396.0" text-anchor="middle" font-size="14" fill="currentColor">82.0</text>
<line x1="4" x2="1006" y1="405.5" y2="405.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="426.0" font-size="13" font-weight="600" fill="currentColor">HMMT Nov 2026</text>
<text x="246.0" y="426.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">94.8</text>
<text x="327.0" y="426.0" text-anchor="middle" font-size="14" fill="currentColor">92.5</text>
<text x="397.0" y="426.0" text-anchor="middle" font-size="14" fill="currentColor">90.2</text>
<text x="467.0" y="426.0" text-anchor="middle" font-size="14" fill="currentColor">87.5</text>
<text x="537.0" y="426.0" text-anchor="middle" font-size="14" fill="currentColor">87.3</text>
<text x="607.0" y="426.0" text-anchor="middle" font-size="14" fill="currentColor">86.0</text>
<text x="677.0" y="426.0" text-anchor="middle" font-size="14" fill="currentColor">86.7</text>
<text x="747.0" y="426.0" text-anchor="middle" font-size="14" fill="currentColor">83.8</text>
<text x="817.0" y="426.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">95.0</text>
<text x="887.0" y="426.0" text-anchor="middle" font-size="14" fill="currentColor">91.9</text>
<text x="964.0" y="426.0" text-anchor="middle" font-size="14" fill="currentColor">90.0</text>
<line x1="4" x2="1006" y1="435.5" y2="435.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="456.0" font-size="13" font-weight="600" fill="currentColor">Apex 2025</text>
<text x="246.0" y="456.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">6.8</text>
<text x="327.0" y="456.0" text-anchor="middle" font-size="14" fill="currentColor">4.7</text>
<text x="397.0" y="456.0" text-anchor="middle" font-size="14" fill="currentColor">1.6</text>
<text x="467.0" y="456.0" text-anchor="middle" font-size="14" fill="currentColor">2.1</text>
<text x="537.0" y="456.0" text-anchor="middle" font-size="14" fill="currentColor">0.5</text>
<text x="607.0" y="456.0" text-anchor="middle" font-size="14" fill="currentColor">1.0</text>
<text x="677.0" y="456.0" text-anchor="middle" font-size="14" fill="currentColor">1.6</text>
<text x="747.0" y="456.0" text-anchor="middle" font-size="14" fill="currentColor">1.0</text>
<text x="817.0" y="456.0" text-anchor="middle" font-size="14" fill="currentColor">3.7</text>
<text x="887.0" y="456.0" text-anchor="middle" font-size="14" fill="currentColor">1.0</text>
<text x="964.0" y="456.0" text-anchor="middle" font-size="14" fill="currentColor">3.1</text>
<line x1="4" x2="1006" y1="465.5" y2="465.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="486.0" font-size="13" font-weight="600" fill="currentColor">IMO-AnswerBench</text>
<text x="246.0" y="486.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">88.2</text>
<text x="327.0" y="486.0" text-anchor="middle" font-size="14" fill="currentColor">79.6</text>
<text x="397.0" y="486.0" text-anchor="middle" font-size="14" fill="currentColor">78.9</text>
<text x="467.0" y="486.0" text-anchor="middle" font-size="14" fill="currentColor">74.1</text>
<text x="537.0" y="486.0" text-anchor="middle" font-size="14" fill="currentColor">55.4</text>
<text x="607.0" y="486.0" text-anchor="middle" font-size="14" fill="currentColor">33.8</text>
<text x="677.0" y="486.0" text-anchor="middle" font-size="14" fill="currentColor">71.0</text>
<text x="747.0" y="486.0" text-anchor="middle" font-size="14" fill="currentColor">77.8</text>
<text x="817.0" y="486.0" text-anchor="middle" font-size="14" fill="currentColor">87.3</text>
<text x="887.0" y="486.0" text-anchor="middle" font-size="14" fill="currentColor">84.2</text>
<text x="964.0" y="486.0" text-anchor="middle" font-size="14" fill="currentColor">83.8</text>
<line x1="4" x2="1006" y1="495.5" y2="495.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="516.0" font-size="13" font-weight="600" fill="currentColor">IMO-ProofBench</text>
<text x="246.0" y="516.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">64.1</text>
<text x="327.0" y="516.0" text-anchor="middle" font-size="14" fill="currentColor">28.0</text>
<text x="397.0" y="516.0" text-anchor="middle" font-size="14" fill="currentColor">30.7</text>
<text x="467.0" y="516.0" text-anchor="middle" font-size="14" fill="currentColor">19.5</text>
<text x="537.0" y="516.0" text-anchor="middle" font-size="14" fill="currentColor">32.7</text>
<text x="607.0" y="516.0" text-anchor="middle" font-size="14" fill="currentColor">23.2</text>
<text x="677.0" y="516.0" text-anchor="middle" font-size="14" fill="currentColor">22.7</text>
<text x="747.0" y="516.0" text-anchor="middle" font-size="14" fill="currentColor">21.3</text>
<text x="817.0" y="516.0" text-anchor="middle" font-size="14" fill="currentColor">35.8</text>
<text x="887.0" y="516.0" text-anchor="middle" font-size="14" fill="currentColor">34.1</text>
<text x="964.0" y="516.0" text-anchor="middle" font-size="14" fill="currentColor">35.8</text>
<line x1="4" x2="1006" y1="525.5" y2="525.5" stroke="#808080" stroke-opacity="0.15"/>
<rect x="4" y="526" width="1002" height="26" fill="#1D6FD0" fill-opacity="0.14"/>
<text x="14" y="543.5" font-size="13" font-weight="600" fill="#1D6FD0">Code</text>
<line x1="4" x2="1006" y1="551.5" y2="551.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="18" y="572.0" font-size="13" font-weight="600" fill="currentColor">LCB-Pro 25Q2 (Easy)</text>
<text x="246.0" y="572.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">90.7</text>
<text x="327.0" y="572.0" text-anchor="middle" font-size="14" fill="currentColor">84.5</text>
<text x="397.0" y="572.0" text-anchor="middle" font-size="14" fill="currentColor">82.5</text>
<text x="467.0" y="572.0" text-anchor="middle" font-size="14" fill="currentColor">79.4</text>
<text x="537.0" y="572.0" text-anchor="middle" font-size="14" fill="currentColor">61.9</text>
<text x="607.0" y="572.0" text-anchor="middle" font-size="14" fill="currentColor">62.9</text>
<text x="677.0" y="572.0" text-anchor="middle" font-size="14" fill="currentColor">66.7</text>
<text x="747.0" y="572.0" text-anchor="middle" font-size="14" fill="currentColor">79.4</text>
<text x="817.0" y="572.0" text-anchor="middle" font-size="14" fill="currentColor">87.6</text>
<text x="887.0" y="572.0" text-anchor="middle" font-size="14" fill="currentColor">89.7</text>
<text x="964.0" y="572.0" text-anchor="middle" font-size="14" fill="currentColor">89.7</text>
<line x1="4" x2="1006" y1="581.5" y2="581.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="602.0" font-size="13" font-weight="600" fill="currentColor">LCB-Pro 25Q2 (Medium)</text>
<text x="246.0" y="602.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">43.9</text>
<text x="327.0" y="602.0" text-anchor="middle" font-size="14" fill="currentColor">26.3</text>
<text x="397.0" y="602.0" text-anchor="middle" font-size="14" fill="currentColor">21.1</text>
<text x="467.0" y="602.0" text-anchor="middle" font-size="14" fill="currentColor">26.3</text>
<text x="537.0" y="602.0" text-anchor="middle" font-size="14" fill="currentColor">7.0</text>
<text x="607.0" y="602.0" text-anchor="middle" font-size="14" fill="currentColor">8.8</text>
<text x="677.0" y="602.0" text-anchor="middle" font-size="14" fill="currentColor">10.7</text>
<text x="747.0" y="602.0" text-anchor="middle" font-size="14" fill="currentColor">24.6</text>
<text x="817.0" y="602.0" text-anchor="middle" font-size="14" fill="currentColor">36.8</text>
<text x="887.0" y="602.0" text-anchor="middle" font-size="14" fill="currentColor">31.6</text>
<text x="964.0" y="602.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">47.4</text>
<line x1="4" x2="1006" y1="611.5" y2="611.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="632.0" font-size="13" font-weight="600" fill="currentColor">LiveCodeBench v6</text>
<text x="246.0" y="632.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">82.1</text>
<text x="327.0" y="632.0" text-anchor="middle" font-size="14" fill="currentColor">73.0</text>
<text x="397.0" y="632.0" text-anchor="middle" font-size="14" fill="currentColor">74.5</text>
<text x="467.0" y="632.0" text-anchor="middle" font-size="14" fill="currentColor">76.0</text>
<text x="537.0" y="632.0" text-anchor="middle" font-size="14" fill="currentColor">66.7</text>
<text x="607.0" y="632.0" text-anchor="middle" font-size="14" fill="currentColor">71.4</text>
<text x="677.0" y="632.0" text-anchor="middle" font-size="14" fill="currentColor">65.1</text>
<text x="747.0" y="632.0" text-anchor="middle" font-size="14" fill="currentColor">72.0</text>
<text x="817.0" y="632.0" text-anchor="middle" font-size="14" fill="currentColor">79.4</text>
<text x="887.0" y="632.0" text-anchor="middle" font-size="14" fill="currentColor">81.9</text>
<text x="964.0" y="632.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">83.4</text>
<line x1="4" x2="1006" y1="641.5" y2="641.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="662.0" font-size="13" font-weight="600" fill="currentColor">SciCode (wbg)</text>
<text x="246.0" y="662.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">43.5</text>
<text x="327.0" y="662.0" text-anchor="middle" font-size="14" fill="currentColor">37.4</text>
<text x="397.0" y="662.0" text-anchor="middle" font-size="14" fill="currentColor">37.7</text>
<text x="467.0" y="662.0" text-anchor="middle" font-size="14" fill="currentColor">38.8</text>
<text x="537.0" y="662.0" text-anchor="middle" font-size="14" fill="currentColor">33.3</text>
<text x="607.0" y="662.0" text-anchor="middle" font-size="14" fill="currentColor">30.4</text>
<text x="677.0" y="662.0" text-anchor="middle" font-size="14" fill="currentColor">28.8</text>
<text x="747.0" y="662.0" text-anchor="middle" font-size="14" fill="currentColor">37.7</text>
<text x="817.0" y="662.0" text-anchor="middle" font-size="14" fill="currentColor">41.7</text>
<text x="887.0" y="662.0" text-anchor="middle" font-size="14" fill="currentColor">40.5</text>
<text x="964.0" y="662.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">45.8</text>
<line x1="4" x2="1006" y1="671.5" y2="671.5" stroke="#808080" stroke-opacity="0.15"/>
<rect x="4" y="672" width="1002" height="26" fill="#1D6FD0" fill-opacity="0.14"/>
<text x="14" y="689.5" font-size="13" font-weight="600" fill="#1D6FD0">Instruction Following</text>
<line x1="4" x2="1006" y1="697.5" y2="697.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="18" y="718.0" font-size="13" font-weight="600" fill="currentColor">Multi-IF</text>
<text x="246.0" y="718.0" text-anchor="middle" font-size="14" fill="currentColor">80.7</text>
<text x="327.0" y="718.0" text-anchor="middle" font-size="14" fill="currentColor">79.5</text>
<text x="397.0" y="718.0" text-anchor="middle" font-size="14" fill="currentColor">80.1</text>
<text x="467.0" y="718.0" text-anchor="middle" font-size="14" fill="currentColor">83.2</text>
<text x="537.0" y="718.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">85.0</text>
<text x="607.0" y="718.0" text-anchor="middle" font-size="14" fill="currentColor">72.0</text>
<text x="677.0" y="718.0" text-anchor="middle" font-size="14" fill="currentColor">78.2</text>
<text x="747.0" y="718.0" text-anchor="middle" font-size="14" fill="currentColor">83.8</text>
<text x="817.0" y="718.0" text-anchor="middle" font-size="14" fill="currentColor">81.3</text>
<text x="887.0" y="718.0" text-anchor="middle" font-size="14" fill="currentColor">81.9</text>
<text x="964.0" y="718.0" text-anchor="middle" font-size="14" fill="currentColor">82.2</text>
<line x1="4" x2="1006" y1="727.5" y2="727.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="748.0" font-size="13" font-weight="600" fill="currentColor">MultiChallenge</text>
<text x="246.0" y="748.0" text-anchor="middle" font-size="14" fill="currentColor">53.5</text>
<text x="327.0" y="748.0" text-anchor="middle" font-size="14" fill="currentColor">56.1</text>
<text x="397.0" y="748.0" text-anchor="middle" font-size="14" fill="currentColor">59.4</text>
<text x="467.0" y="748.0" text-anchor="middle" font-size="14" fill="currentColor">58.8</text>
<text x="537.0" y="748.0" text-anchor="middle" font-size="14" fill="currentColor">34.8</text>
<text x="607.0" y="748.0" text-anchor="middle" font-size="14" fill="currentColor">54.7</text>
<text x="677.0" y="748.0" text-anchor="middle" font-size="14" fill="currentColor">56.0</text>
<text x="747.0" y="748.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">61.1</text>
<text x="817.0" y="748.0" text-anchor="middle" font-size="14" fill="currentColor">59.2</text>
<text x="887.0" y="748.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">62.8</text>
<text x="964.0" y="748.0" text-anchor="middle" font-size="14" fill="currentColor">58.5</text>
<line x1="4" x2="1006" y1="757.5" y2="757.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="778.0" font-size="13" font-weight="600" fill="currentColor">IFBench</text>
<text x="246.0" y="778.0" text-anchor="middle" font-size="14" fill="currentColor">64.3</text>
<text x="327.0" y="778.0" text-anchor="middle" font-size="14" fill="currentColor">66.7</text>
<text x="397.0" y="778.0" text-anchor="middle" font-size="14" fill="currentColor">73.0</text>
<text x="467.0" y="778.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">83.7</text>
<text x="537.0" y="778.0" text-anchor="middle" font-size="14" fill="currentColor">75.0</text>
<text x="607.0" y="778.0" text-anchor="middle" font-size="14" fill="currentColor">70.7</text>
<text x="677.0" y="778.0" text-anchor="middle" font-size="14" fill="currentColor">65.3</text>
<text x="747.0" y="778.0" text-anchor="middle" font-size="14" fill="currentColor">76.7</text>
<text x="817.0" y="778.0" text-anchor="middle" font-size="14" fill="currentColor">70.3</text>
<text x="887.0" y="778.0" text-anchor="middle" font-size="14" fill="currentColor">78.3</text>
<text x="964.0" y="778.0" text-anchor="middle" font-size="14" fill="currentColor">75.3</text>
<line x1="4" x2="1006" y1="787.5" y2="787.5" stroke="#808080" stroke-opacity="0.15"/>
<rect x="4" y="788" width="1002" height="26" fill="#1D6FD0" fill-opacity="0.14"/>
<text x="14" y="805.5" font-size="13" font-weight="600" fill="#1D6FD0">Long Context</text>
<line x1="4" x2="1006" y1="813.5" y2="813.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="18" y="834.0" font-size="13" font-weight="600" fill="currentColor">LongBench v2 128K</text>
<text x="246.0" y="834.0" text-anchor="middle" font-size="14" fill="currentColor">51.1</text>
<text x="327.0" y="834.0" text-anchor="middle" font-size="14" fill="currentColor">59.4</text>
<text x="397.0" y="834.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">60.6</text>
<text x="467.0" y="834.0" text-anchor="middle" font-size="14" fill="currentColor">58.5</text>
<text x="537.0" y="834.0" text-anchor="middle" font-size="14" fill="currentColor">38.6</text>
<text x="607.0" y="834.0" text-anchor="middle" font-size="14" fill="currentColor">46.3</text>
<text x="677.0" y="834.0" text-anchor="middle" font-size="14" fill="currentColor">56.1</text>
<text x="747.0" y="834.0" text-anchor="middle" font-size="14" fill="currentColor">60.0</text>
<text x="817.0" y="834.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">61.2</text>
<text x="887.0" y="834.0" text-anchor="middle" font-size="14" fill="currentColor">59.8</text>
<text x="964.0" y="834.0" text-anchor="middle" font-size="14" fill="currentColor">58.9</text>
<line x1="4" x2="1006" y1="843.5" y2="843.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="864.0" font-size="13" font-weight="600" fill="currentColor">AA-LCR v1.1</text>
<text x="246.0" y="864.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">76.0</text>
<text x="327.0" y="864.0" text-anchor="middle" font-size="14" fill="currentColor">71.7</text>
<text x="344.8" y="859.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="397.0" y="864.0" text-anchor="middle" font-size="14" fill="currentColor">72.0</text>
<text x="414.8" y="859.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="467.0" y="864.0" text-anchor="middle" font-size="14" fill="currentColor">65.7</text>
<text x="484.8" y="859.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="537.0" y="864.0" text-anchor="middle" font-size="14" fill="currentColor">32.7</text>
<text x="607.0" y="864.0" text-anchor="middle" font-size="14" fill="currentColor">58.3</text>
<text x="677.0" y="864.0" text-anchor="middle" font-size="14" fill="currentColor">70.0</text>
<text x="694.8" y="859.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="747.0" y="864.0" text-anchor="middle" font-size="14" fill="currentColor">63.7</text>
<text x="764.8" y="859.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="817.0" y="864.0" text-anchor="middle" font-size="14" fill="currentColor">77.3</text>
<text x="834.8" y="859.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="887.0" y="864.0" text-anchor="middle" font-size="14" fill="currentColor">77.7</text>
<text x="904.8" y="859.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="964.0" y="864.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">82.3</text>
<line x1="4" x2="1006" y1="873.5" y2="873.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="894.0" font-size="13" font-weight="600" fill="currentColor">GraphWalks 128K</text>
<text x="246.0" y="894.0" text-anchor="middle" font-size="14" fill="currentColor">92.3</text>
<text x="327.0" y="894.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">96.0</text>
<text x="397.0" y="894.0" text-anchor="middle" font-size="14" fill="currentColor">95.4</text>
<text x="467.0" y="894.0" text-anchor="middle" font-size="14" fill="currentColor">68.9</text>
<text x="537.0" y="894.0" text-anchor="middle" font-size="14" fill="currentColor">40.6</text>
<text x="607.0" y="894.0" text-anchor="middle" font-size="14" fill="currentColor">57.6</text>
<text x="677.0" y="894.0" text-anchor="middle" font-size="14" fill="currentColor">93.5</text>
<text x="747.0" y="894.0" text-anchor="middle" font-size="14" fill="currentColor">67.1</text>
<text x="817.0" y="894.0" text-anchor="middle" font-size="14" fill="currentColor">96.8</text>
<text x="887.0" y="894.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">97.0</text>
<text x="964.0" y="894.0" text-anchor="middle" font-size="14" fill="currentColor">81.9</text>
<line x1="4" x2="1006" y1="903.5" y2="903.5" stroke="#808080" stroke-opacity="0.15"/>
<rect x="4" y="904" width="1002" height="26" fill="#1D6FD0" fill-opacity="0.14"/>
<text x="14" y="921.5" font-size="13" font-weight="600" fill="#1D6FD0">Tool Use</text>
<line x1="4" x2="1006" y1="929.5" y2="929.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="18" y="950.0" font-size="13" font-weight="600" fill="currentColor">BFCL v4</text>
<text x="246.0" y="950.0" text-anchor="middle" font-size="14" fill="currentColor">65.1</text>
<text x="327.0" y="950.0" text-anchor="middle" font-size="14" fill="currentColor">64.4</text>
<text x="397.0" y="950.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">67.3</text>
<text x="467.0" y="950.0" text-anchor="middle" font-size="14" fill="currentColor">62.8</text>
<text x="537.0" y="950.0" text-anchor="middle" font-size="14" fill="currentColor">56.6</text>
<text x="607.0" y="950.0" text-anchor="middle" font-size="14" fill="currentColor">56.1</text>
<text x="677.0" y="950.0" text-anchor="middle" font-size="14" fill="currentColor">66.1</text>
<text x="747.0" y="950.0" text-anchor="middle" font-size="14" fill="currentColor">37.4</text>
<text x="817.0" y="950.0" text-anchor="middle" font-size="14" fill="currentColor">65.6</text>
<text x="887.0" y="950.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">68.5</text>
<text x="964.0" y="950.0" text-anchor="middle" font-size="14" fill="currentColor">60.9</text>
<line x1="4" x2="1006" y1="959.5" y2="959.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="980.0" font-size="13" font-weight="600" fill="currentColor">AutomationBench (v1.0.6)</text>
<text x="246.0" y="980.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">26.2</text>
<text x="327.0" y="980.0" text-anchor="middle" font-size="14" fill="currentColor">8.3</text>
<text x="397.0" y="980.0" text-anchor="middle" font-size="14" fill="currentColor">2.8</text>
<text x="467.0" y="980.0" text-anchor="middle" font-size="14" fill="currentColor">13.8</text>
<text x="537.0" y="980.0" text-anchor="middle" font-size="14" fill="currentColor">9.5</text>
<text x="607.0" y="980.0" text-anchor="middle" font-size="14" fill="currentColor">0.0</text>
<text x="677.0" y="980.0" text-anchor="middle" font-size="14" fill="currentColor">4.3</text>
<text x="747.0" y="980.0" text-anchor="middle" font-size="14" fill="currentColor">8.2</text>
<text x="817.0" y="980.0" text-anchor="middle" font-size="14" fill="currentColor">14.5</text>
<text x="887.0" y="980.0" text-anchor="middle" font-size="14" fill="currentColor">8.2</text>
<text x="964.0" y="980.0" text-anchor="middle" font-size="14" fill="currentColor">14.3</text>
<line x1="4" x2="1006" y1="989.5" y2="989.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="1010.0" font-size="13" font-weight="600" fill="currentColor">τ³-Bench Banking</text>
<text x="246.0" y="1010.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">27.6</text>
<text x="327.0" y="1010.0" text-anchor="middle" font-size="14" fill="currentColor">8.8</text>
<text x="397.0" y="1010.0" text-anchor="middle" font-size="14" fill="currentColor">9.3</text>
<text x="467.0" y="1010.0" text-anchor="middle" font-size="14" fill="currentColor">12.9</text>
<text x="537.0" y="1010.0" text-anchor="middle" font-size="14" fill="currentColor">9.6</text>
<text x="607.0" y="1010.0" text-anchor="middle" font-size="14" fill="currentColor">7.2</text>
<text x="677.0" y="1010.0" text-anchor="middle" font-size="14" fill="currentColor">7.2</text>
<text x="747.0" y="1010.0" text-anchor="middle" font-size="14" fill="currentColor">7.2</text>
<text x="817.0" y="1010.0" text-anchor="middle" font-size="14" fill="currentColor">11.1</text>
<text x="887.0" y="1010.0" text-anchor="middle" font-size="14" fill="currentColor">9.0</text>
<text x="964.0" y="1010.0" text-anchor="middle" font-size="14" fill="currentColor">22.9</text>
<line x1="4" x2="1006" y1="1019.5" y2="1019.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="1040.0" font-size="13" font-weight="600" fill="currentColor">τ³-Bench Telecom</text>
<text x="246.0" y="1040.0" text-anchor="middle" font-size="14" fill="currentColor">96.9</text>
<text x="327.0" y="1040.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">97.4</text>
<text x="397.0" y="1040.0" text-anchor="middle" font-size="14" fill="currentColor">84.0</text>
<text x="467.0" y="1040.0" text-anchor="middle" font-size="14" fill="currentColor">39.5</text>
<text x="537.0" y="1040.0" text-anchor="middle" font-size="14" fill="currentColor">76.8</text>
<text x="607.0" y="1040.0" text-anchor="middle" font-size="14" fill="currentColor">59.2</text>
<text x="677.0" y="1040.0" text-anchor="middle" font-size="14" fill="currentColor">90.4</text>
<text x="747.0" y="1040.0" text-anchor="middle" font-size="14" fill="currentColor">37.3</text>
<text x="817.0" y="1040.0" text-anchor="middle" font-size="14" fill="currentColor">92.3</text>
<text x="887.0" y="1040.0" text-anchor="middle" font-size="14" fill="currentColor">91.2</text>
<text x="964.0" y="1040.0" text-anchor="middle" font-size="14" fill="currentColor">75.2</text>
<line x1="4" x2="1006" y1="1049.5" y2="1049.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="1070.0" font-size="13" font-weight="600" fill="currentColor">τ³-Bench Airline</text>
<text x="246.0" y="1070.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">86.0</text>
<text x="327.0" y="1070.0" text-anchor="middle" font-size="14" fill="currentColor">80.5</text>
<text x="397.0" y="1070.0" text-anchor="middle" font-size="14" fill="currentColor">80.5</text>
<text x="467.0" y="1070.0" text-anchor="middle" font-size="14" fill="currentColor">80.0</text>
<text x="537.0" y="1070.0" text-anchor="middle" font-size="14" fill="currentColor">77.5</text>
<text x="607.0" y="1070.0" text-anchor="middle" font-size="14" fill="currentColor">74.5</text>
<text x="677.0" y="1070.0" text-anchor="middle" font-size="14" fill="currentColor">80.5</text>
<text x="747.0" y="1070.0" text-anchor="middle" font-size="14" fill="currentColor">71.0</text>
<text x="817.0" y="1070.0" text-anchor="middle" font-size="14" fill="currentColor">83.5</text>
<text x="887.0" y="1070.0" text-anchor="middle" font-size="14" fill="currentColor">84.5</text>
<text x="964.0" y="1070.0" text-anchor="middle" font-size="14" fill="currentColor">85.5</text>
<line x1="4" x2="1006" y1="1079.5" y2="1079.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="1100.0" font-size="13" font-weight="600" fill="currentColor">τ³-Bench Retail</text>
<text x="246.0" y="1100.0" text-anchor="middle" font-size="14" fill="currentColor">81.6</text>
<text x="327.0" y="1100.0" text-anchor="middle" font-size="14" fill="currentColor">82.2</text>
<text x="397.0" y="1100.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">83.3</text>
<text x="467.0" y="1100.0" text-anchor="middle" font-size="14" fill="currentColor">75.4</text>
<text x="537.0" y="1100.0" text-anchor="middle" font-size="14" fill="currentColor">73.7</text>
<text x="607.0" y="1100.0" text-anchor="middle" font-size="14" fill="currentColor">79.8</text>
<text x="677.0" y="1100.0" text-anchor="middle" font-size="14" fill="currentColor">79.6</text>
<text x="747.0" y="1100.0" text-anchor="middle" font-size="14" fill="currentColor">73.7</text>
<text x="817.0" y="1100.0" text-anchor="middle" font-size="14" fill="currentColor">83.8</text>
<text x="887.0" y="1100.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">85.3</text>
<text x="964.0" y="1100.0" text-anchor="middle" font-size="14" fill="currentColor">84.0</text>
<line x1="4" x2="1006" y1="1109.5" y2="1109.5" stroke="#808080" stroke-opacity="0.15"/>
<rect x="4" y="1110" width="1002" height="26" fill="#1D6FD0" fill-opacity="0.14"/>
<text x="14" y="1127.5" font-size="13" font-weight="600" fill="#1D6FD0">Coding Agent</text>
<line x1="4" x2="1006" y1="1135.5" y2="1135.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="18" y="1156.0" font-size="13" font-weight="600" fill="currentColor">NL2Repo</text>
<text x="246.0" y="1156.0" text-anchor="middle" font-size="14" fill="currentColor">27.3</text>
<text x="327.0" y="1156.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">29.2</text>
<text x="397.0" y="1156.0" text-anchor="middle" font-size="14" fill="currentColor">25.9</text>
<text x="467.0" y="1156.0" text-anchor="middle" font-size="14" fill="currentColor">22.2</text>
<text x="537.0" y="1156.0" text-anchor="middle" font-size="14" fill="currentColor">14.3</text>
<text x="607.0" y="1156.0" text-anchor="middle" font-size="14" fill="currentColor">16.7</text>
<text x="677.0" y="1156.0" text-anchor="middle" font-size="14" fill="currentColor">15.8</text>
<text x="747.0" y="1156.0" text-anchor="middle" font-size="14" fill="currentColor">13.5</text>
<text x="817.0" y="1156.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">29.3</text>
<text x="887.0" y="1156.0" text-anchor="middle" font-size="14" fill="currentColor">26.2</text>
<text x="964.0" y="1156.0" text-anchor="middle" font-size="14" fill="currentColor">26.5</text>
<line x1="4" x2="1006" y1="1165.5" y2="1165.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="1186.0" font-size="13" font-weight="600" fill="currentColor">SWE-Bench Verified</text>
<text x="246.0" y="1186.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">68.4</text>
<text x="327.0" y="1186.0" text-anchor="middle" font-size="14" fill="currentColor">67.8</text>
<text x="397.0" y="1186.0" text-anchor="middle" font-size="14" fill="currentColor">66.4</text>
<text x="467.0" y="1186.0" text-anchor="middle" font-size="14" fill="currentColor">58.4</text>
<text x="537.0" y="1186.0" text-anchor="middle" font-size="14" fill="currentColor">47.4</text>
<text x="607.0" y="1186.0" text-anchor="middle" font-size="14" fill="currentColor">53.2</text>
<text x="677.0" y="1186.0" text-anchor="middle" font-size="14" fill="currentColor">59.8</text>
<text x="747.0" y="1186.0" text-anchor="middle" font-size="14" fill="currentColor">44.2</text>
<text x="817.0" y="1186.0" text-anchor="middle" font-size="14" fill="currentColor">70.7</text>
<text x="887.0" y="1186.0" text-anchor="middle" font-size="14" fill="currentColor">70.2</text>
<text x="964.0" y="1186.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">72.0</text>
<line x1="4" x2="1006" y1="1195.5" y2="1195.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="1216.0" font-size="13" font-weight="600" fill="currentColor">SWE-Bench Pro Verified</text>
<text x="246.0" y="1216.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">52.2</text>
<text x="327.0" y="1216.0" text-anchor="middle" font-size="14" fill="currentColor">47.3</text>
<text x="397.0" y="1216.0" text-anchor="middle" font-size="14" fill="currentColor">41.7</text>
<text x="467.0" y="1216.0" text-anchor="middle" font-size="14" fill="currentColor">20.9</text>
<text x="537.0" y="1216.0" text-anchor="middle" font-size="14" fill="currentColor">20.4</text>
<text x="607.0" y="1216.0" text-anchor="middle" font-size="14" fill="currentColor">27.2</text>
<text x="677.0" y="1216.0" text-anchor="middle" font-size="14" fill="currentColor">35.2</text>
<text x="747.0" y="1216.0" text-anchor="middle" font-size="14" fill="currentColor">21.9</text>
<text x="817.0" y="1216.0" text-anchor="middle" font-size="14" fill="currentColor">50.6</text>
<text x="887.0" y="1216.0" text-anchor="middle" font-size="14" fill="currentColor">46.7</text>
<text x="964.0" y="1216.0" text-anchor="middle" font-size="14" fill="currentColor">44.9</text>
<line x1="4" x2="1006" y1="1225.5" y2="1225.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="1246.0" font-size="13" font-weight="600" fill="currentColor">Terminal-Bench v2.1</text>
<text x="246.0" y="1246.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">50.2</text>
<text x="327.0" y="1246.0" text-anchor="middle" font-size="14" fill="currentColor">44.9</text>
<text x="397.0" y="1246.0" text-anchor="middle" font-size="14" fill="currentColor">40.5</text>
<text x="467.0" y="1246.0" text-anchor="middle" font-size="14" fill="currentColor">39.0</text>
<text x="537.0" y="1246.0" text-anchor="middle" font-size="14" fill="currentColor">32.2</text>
<text x="607.0" y="1246.0" text-anchor="middle" font-size="14" fill="currentColor">33.7</text>
<text x="677.0" y="1246.0" text-anchor="middle" font-size="14" fill="currentColor">29.2</text>
<text x="747.0" y="1246.0" text-anchor="middle" font-size="14" fill="currentColor">27.3</text>
<text x="817.0" y="1246.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">60.7</text>
<text x="887.0" y="1246.0" text-anchor="middle" font-size="14" fill="currentColor">41.6</text>
<text x="964.0" y="1246.0" text-anchor="middle" font-size="14" fill="currentColor">50.2</text>
<line x1="4" x2="1006" y1="1255.5" y2="1255.5" stroke="#808080" stroke-opacity="0.15"/>
<rect x="4" y="1256" width="1002" height="26" fill="#1D6FD0" fill-opacity="0.14"/>
<text x="14" y="1273.5" font-size="13" font-weight="600" fill="#1D6FD0">General Agent</text>
<line x1="4" x2="1006" y1="1281.5" y2="1281.5" stroke="#1D6FD0" stroke-opacity="0.2"/>
<text x="18" y="1302.0" font-size="13" font-weight="600" fill="currentColor">Claw-Gym</text>
<text x="246.0" y="1302.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">73.2</text>
<text x="327.0" y="1302.0" text-anchor="middle" font-size="14" fill="currentColor">64.5</text>
<text x="397.0" y="1302.0" text-anchor="middle" font-size="14" fill="currentColor">62.9</text>
<text x="467.0" y="1302.0" text-anchor="middle" font-size="14" fill="currentColor">72.0</text>
<text x="537.0" y="1302.0" text-anchor="middle" font-size="14" fill="currentColor">49.7</text>
<text x="607.0" y="1302.0" text-anchor="middle" font-size="14" fill="currentColor">68.5</text>
<text x="677.0" y="1302.0" text-anchor="middle" font-size="14" fill="currentColor">56.5</text>
<text x="747.0" y="1302.0" text-anchor="middle" font-size="14" fill="currentColor">69.4</text>
<text x="817.0" y="1302.0" text-anchor="middle" font-size="14" fill="currentColor">65.1</text>
<text x="887.0" y="1302.0" text-anchor="middle" font-size="14" fill="currentColor">63.6</text>
<text x="964.0" y="1302.0" text-anchor="middle" font-size="14" fill="currentColor">65.1</text>
<line x1="4" x2="1006" y1="1311.5" y2="1311.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="1332.0" font-size="13" font-weight="600" fill="currentColor">QwenClaw</text>
<text x="246.0" y="1332.0" text-anchor="middle" font-size="14" fill="currentColor">52.0</text>
<text x="327.0" y="1332.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">53.4</text>
<text x="397.0" y="1332.0" text-anchor="middle" font-size="14" fill="currentColor">47.3</text>
<text x="467.0" y="1332.0" text-anchor="middle" font-size="14" fill="currentColor">39.1</text>
<text x="537.0" y="1332.0" text-anchor="middle" font-size="14" fill="currentColor">47.6</text>
<text x="607.0" y="1332.0" text-anchor="middle" font-size="14" fill="currentColor">47.9</text>
<text x="677.0" y="1332.0" text-anchor="middle" font-size="14" fill="currentColor">44.2</text>
<text x="747.0" y="1332.0" text-anchor="middle" font-size="14" fill="currentColor">37.2</text>
<text x="817.0" y="1332.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">54.9</text>
<text x="887.0" y="1332.0" text-anchor="middle" font-size="14" fill="currentColor">51.0</text>
<text x="964.0" y="1332.0" text-anchor="middle" font-size="14" fill="currentColor">53.1</text>
<line x1="4" x2="1006" y1="1341.5" y2="1341.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="1362.0" font-size="13" font-weight="600" fill="currentColor">AA-Briefcase v1.1</text>
<text x="246.0" y="1362.0" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">14.6</text>
<text x="263.8" y="1357.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="327.0" y="1362.0" text-anchor="middle" font-size="14" fill="currentColor">10.7</text>
<text x="344.8" y="1357.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="397.0" y="1362.0" text-anchor="middle" font-size="14" fill="currentColor">2.8</text>
<text x="410.6" y="1357.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="467.0" y="1362.0" text-anchor="middle" font-size="14" fill="currentColor">0.0</text>
<text x="480.6" y="1357.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="537.0" y="1362.0" text-anchor="middle" font-size="14" fill="currentColor">--</text>
<text x="607.0" y="1362.0" text-anchor="middle" font-size="14" fill="currentColor">3.6</text>
<text x="620.6" y="1357.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="677.0" y="1362.0" text-anchor="middle" font-size="14" fill="currentColor">0.0</text>
<text x="690.6" y="1357.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="747.0" y="1362.0" text-anchor="middle" font-size="14" fill="currentColor">--</text>
<text x="817.0" y="1362.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">15.9</text>
<text x="834.8" y="1357.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<text x="887.0" y="1362.0" text-anchor="middle" font-size="14" fill="currentColor">--</text>
<text x="964.0" y="1362.0" text-anchor="middle" font-size="14" fill="currentColor">0.0</text>
<text x="977.6" y="1357.0" font-size="10" fill="currentColor" fill-opacity="0.7">*</text>
<line x1="4" x2="1006" y1="1371.5" y2="1371.5" stroke="#808080" stroke-opacity="0.15"/>
<text x="18" y="1392.0" font-size="13" font-weight="600" fill="currentColor">GDPval-AA v2.1</text>
<text x="246.0" y="1392.0" text-anchor="middle" font-size="14" font-weight="700" fill="#1D6FD0">36.7</text>
<text x="327.0" y="1392.0" text-anchor="middle" font-size="14" fill="currentColor">32.6</text>
<text x="397.0" y="1392.0" text-anchor="middle" font-size="14" fill="currentColor">30.8</text>
<text x="467.0" y="1392.0" text-anchor="middle" font-size="14" fill="currentColor">30.4</text>
<text x="537.0" y="1392.0" text-anchor="middle" font-size="14" fill="currentColor">10.0</text>
<text x="607.0" y="1392.0" text-anchor="middle" font-size="14" fill="currentColor">26.9</text>
<text x="677.0" y="1392.0" text-anchor="middle" font-size="14" fill="currentColor">11.3</text>
<text x="747.0" y="1392.0" text-anchor="middle" font-size="14" fill="currentColor">6.3</text>
<text x="817.0" y="1392.0" text-anchor="middle" font-size="14" fill="currentColor">33.6</text>
<text x="887.0" y="1392.0" text-anchor="middle" font-size="14" fill="currentColor">28.0</text>
<text x="964.0" y="1392.0" text-anchor="middle" font-size="14" fill="currentColor">35.0</text>
<line x1="4" x2="1006" y1="1401.5" y2="1401.5" stroke="#808080" stroke-opacity="0.15"/>
<line x1="292" x2="292" y1="4" y2="1402" stroke="#1D6FD0" stroke-opacity="0.25"/>
<line x1="642" x2="642" y1="4" y2="1402" stroke="#1D6FD0" stroke-opacity="0.25"/>
<line x1="782" x2="782" y1="4" y2="1402" stroke="#1D6FD0" stroke-opacity="0.25"/>
</g>
<text x="4.0" y="1476.0" xml:space="preserve" font-size="13" fill="currentColor" fill-opacity="0.75">1. <tspan font-weight="700" fill="#1D6FD0" fill-opacity="1">Blue bold</tspan> marks the best result in the row (including 30B-class Dense models); <tspan font-weight="700">black bold</tspan> marks the best among MoE and 10B-class Dense models.</text>
<text x="4.0" y="1496.0" xml:space="preserve" font-size="13" fill="currentColor" fill-opacity="0.75">2. Except where marked with *, all scores are internal evaluations (think mode). Coding agents: NL2Repo runs on codex-0.142.1; SWE-Bench series and</text>
<text x="19.3" y="1516.0" xml:space="preserve" font-size="13" fill="currentColor" fill-opacity="0.75">Terminal-Bench v2.1 on mswe-2.4.6; τ³-Bench domain tasks use v1.0.1; IFBench is the 0830 build; AA-HLE-Diamond, AA-LCR v1.1 and AA-Briefcase v1.1</text>
<text x="19.3" y="1536.0" xml:space="preserve" font-size="13" fill="currentColor" fill-opacity="0.75">are Artificial Analysis-aligned benchmarks; GDPval-AA v2.1 is an internal AA-aligned run (official AA values for these models are not published).</text>
<text x="4.0" y="1556.0" xml:space="preserve" font-size="13" fill="currentColor" fill-opacity="0.75">3. * = official Artificial Analysis value; &quot;--&quot; in AA-Briefcase v1.1 means the model is not covered by AA, and models below the 500-Elo floor are shown as 0.0.</text>
</svg>
</div>

See [`eval/imo-harness`](https://github.com/OpenBMB/MiniCPM/blob/main/eval/imo-harness/README.md) for the code and instructions to reproduce the IMO 2026 evaluation.

## Training Recipe

The training of MiniCPM5-15B-A2.5B is a practice of **[UltraData Tiered Data Management](https://arxiv.org/pdf/2602.09003)**, covering three stages: pre-training, mid-training, and large-scale post-training.

During **pre-training**, the model goes through stable training and decay training to build core language capability. It then enters **mid-training** to further strengthen target capabilities and adapt to the target data distribution. Parts of the training corpus are released alongside the model as [Ultra-FineWeb](https://huggingface.co/datasets/openbmb/Ultra-FineWeb), [Ultra-FineWeb-L3](https://huggingface.co/datasets/openbmb/Ultra-FineWeb-L3), [UltraX](https://huggingface.co/datasets/openbmb/UltraX-Preview), [UltraData-Code](https://huggingface.co/datasets/openbmb/UltraData-Code) and [UltraData-Math](https://huggingface.co/datasets/openbmb/UltraData-Math).

We conducted large-scale post-training to strengthen the model's agentic and general-purpose capabilities. We synthesized millions of interactive environments with complex tasks and used JustRL-II for stable long-horizon reinforcement learning. We then used large-scale multi-teacher on-policy distillation (MOPD) to consolidate the capabilities of 22 specialized teachers into a single release model. Parts of our post-training data are released as [UltraData-SFT-2605](https://huggingface.co/datasets/openbmb/UltraData-SFT-2605) and [UltraData-SFT-Agent-2609](https://huggingface.co/datasets/openbmb/UltraData-SFT-Agent-2609).

![MiniCPM5-15B-A2.5B Training Recipe](https://raw.githubusercontent.com/OpenBMB/MiniCPM/main/assets/minicpm5/minicpm5-15b-a2.5b/training_recipe.jpg)

### What does RL + OPD bring?

**RL + OPD** is a key part of MiniCPM5-15B-A2.5B post-training.

During the **RL** stage, we use [JustRL II](https://panhaoxuan.notion.site/justrl-ii-scaling-small-llms-to-128k-reasoning-with-a-critic) for large-scale reinforcement learning, enabling the model to continuously explore and iterate its policy across diverse environments and tasks. We train dedicated RL teachers for agentic, mathematical, coding, writing, and other domains to expand the model's capability frontier.

During the **OPD** stage, we merge 22 expert models produced by RL training into a unified general-purpose model. By incorporating an offline data-generation strategy, we significantly improve the training efficiency of multi-teacher on-policy distillation (MOPD). At each response position, we compute the reverse KL divergence between student and teacher full-vocabulary probability distributions as the advantage estimate, replacing the original verification-based advantage. OPD directly reuses the prompts used to train each RL teacher as distillation data, so no additional corpus construction is required.

On the agent benchmarks shown below, RL + OPD improves scores by an average of **↑7.85 points** over the SFT baseline.

![MiniCPM5-15B-A2.5B RL + OPD Gains](https://raw.githubusercontent.com/OpenBMB/MiniCPM/main/assets/minicpm5/minicpm5-15b-a2.5b/rl_opd_gain.png)

## Quickstart

> [!Tip]
> We recommend using the following sets of sampling parameters for generation:
>
> - General tasks:
>   - Thinking mode: `temperature=1.0, top_p=0.95, min_p=0.0`. If you encounter repetitive outputs, try: `temperature=1.0, top_p=0.95, min_p=0.0, repetition_penalty=1.05`.
>   - Non-thinking mode: `temperature=0.7, top_p=0.80, top_k=20, min_p=0.0, presence_penalty=1.5, repetition_penalty=1.0`.
> - Creative writing tasks:
>   - Thinking mode: `temperature=0.7, top_p=0.95, min_p=0.0, repetition_penalty=1.05`.
>   - Non-thinking mode: `temperature=0.7, top_p=0.80, top_k=20, min_p=0.0, presence_penalty=0.5, repetition_penalty=1.0`.
>
> Please note that the support for sampling parameters varies across inference frameworks.

### vLLM

**Install**:

MiniCPM5-15B-A2.5B can be used directly with [vLLM](https://github.com/vllm-project/vllm). Please use the latest main branch that includes [PR #69127](https://github.com/vllm-project/vllm/pull/69127) and [PR #69128](https://github.com/vllm-project/vllm/pull/69128):

```bash
git clone https://github.com/vllm-project/vllm.git
cd vllm
pip install -e .
```

Or use the latest nightly wheel:

```bash
uv pip install -U vllm --torch-backend=auto --extra-index-url https://wheels.vllm.ai/nightly
```

**Standard mode**: the following command starts an OpenAI-compatible API server with a default context length of 524,288 tokens. If you run out of GPU memory, increase `--tensor-parallel-size` or reduce `--max-model-len`:

```bash
vllm serve openbmb/MiniCPM5-15B-A2.5B --served-model-name MiniCPM5-15B-A2.5B --port 8000
```

You can also use the 4-bit quantized [MiniCPM5-15B-A2.5B-GPTQ](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-GPTQ) by simply replacing the model path.


**Tool-calling mode:** enable tool calling with the arguments `--enable-auto-tool-choice --tool-call-parser minicpm5 --reasoning-parser qwen3`:

```bash
vllm serve openbmb/MiniCPM5-15B-A2.5B --served-model-name MiniCPM5-15B-A2.5B --port 8000 \
  --enable-auto-tool-choice --tool-call-parser minicpm5 --reasoning-parser qwen3
```

**Request example**:

```bash
curl http://localhost:8000/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "model": "MiniCPM5-15B-A2.5B",
    "messages": [{"role": "user", "content": "Who are you? Please briefly introduce yourself."}],
    "max_tokens": 512, "temperature": 1.0, "top_p": 0.95
  }'
```

See [Tool Usage & Agentic Integration](#tool-usage--agentic-integration) below for a tool-calling request example and agent harness integration guides.

### SGLang

**Install**:

MiniCPM5-15B-A2.5B can be used directly with [SGLang](https://github.com/sgl-project/sglang). Please use the latest main branch that includes [PR #52071](https://github.com/sgl-project/sglang/pull/52071) and [PR #52072](https://github.com/sgl-project/sglang/pull/52072):

```bash
git clone https://github.com/sgl-project/sglang.git
cd sglang
pip install -e "python[all]"
```

**Standard mode**: the following command starts an OpenAI-compatible API server with a default context length of 524,288 tokens. If you run out of GPU memory, increase `--tp-size` or reduce `--context-length`:

```bash
python -m sglang.launch_server --model-path openbmb/MiniCPM5-15B-A2.5B --served-model-name MiniCPM5-15B-A2.5B --port 8000
```

You can also use the 4-bit quantized [MiniCPM5-15B-A2.5B-GPTQ](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-GPTQ) by simply replacing the model path.


**Tool-calling mode:** enable tool calling with the arguments `--tool-call-parser minicpm5 --reasoning-parser qwen3`:

```bash
python -m sglang.launch_server --model-path openbmb/MiniCPM5-15B-A2.5B --served-model-name MiniCPM5-15B-A2.5B --port 8000 \
  --tool-call-parser minicpm5 --reasoning-parser qwen3
```

**Request example**:

```bash
curl http://localhost:8000/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "model": "MiniCPM5-15B-A2.5B",
    "messages": [{"role": "user", "content": "Who are you? Please briefly introduce yourself."}],
    "max_tokens": 512, "temperature": 1.0, "top_p": 0.95
  }'
```

See [Tool Usage & Agentic Integration](#tool-usage--agentic-integration) below for a tool-calling request example and agent harness integration guides.

### Llama.cpp

**Install**:

Use official [llama.cpp b12847](https://github.com/ggml-org/llama.cpp/releases/tag/b12847) or later to run the GGUF model. The following commands build `llama-server` from upstream source.

```bash
git clone https://github.com/ggml-org/llama.cpp.git
cd llama.cpp
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release -DGGML_CUDA=ON
cmake --build build --config Release --target llama-server -j
```

For CPU-only builds, omit `-DGGML_CUDA=ON`. The built binaries are located in `./build/bin/`; change to that directory before running the commands below:

**Run Server**: The following command starts an OpenAI-compatible API server with the Q4_K_M quantized weights:

```bash
./llama-server -m MiniCPM5-15B-A2.5B-Q4_K_M.gguf -a MiniCPM5-15B-A2.5B --port 8080 -ngl 99 -fa on --min-p 0 -c 8192 --jinja
```

Here `-c 8192` sets the context length to 8192 (adjust as needed). llama.cpp sets `min_p=0.05` by default, which discards tokens whose probability falls below 5% of the highest-probability token. This can actually trigger repetition — the discarded tokens are often exactly the ones the model needs to break out of a repetition loop, so we explicitly set `--min-p 0` in the command to disable this filtering.

<details>
<summary>Other weights</summary>

If you have enough GPU memory, swap `-m` to the unquantized `MiniCPM5-15B-A2.5B-BF16.gguf`:

```bash
./llama-server -m MiniCPM5-15B-A2.5B-BF16.gguf -a MiniCPM5-15B-A2.5B --port 8080 -ngl 99 -fa on --min-p 0 -c 8192 --jinja
```

Or use the higher-precision quantized [MiniCPM5-15B-A2.5B-Q8_0.gguf](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-GGUF/blob/main/MiniCPM5-15B-A2.5B-Q8_0.gguf):

```bash
./llama-server -m MiniCPM5-15B-A2.5B-Q8_0.gguf -a MiniCPM5-15B-A2.5B --port 8080 -ngl 99 -fa on --min-p 0 -c 8192 --jinja
```

</details>


**Request example**:

```bash
curl http://localhost:8080/v1/chat/completions \
    -H "Content-Type: application/json" \
    -d '{
        "model": "MiniCPM5-15B-A2.5B",
        "messages": [{"role": "user", "content": "Who are you? Please briefly introduce yourself."}],
        "temperature": 1.0, "top_p": 0.95, "min_p": 0.0, "max_tokens": 512
    }'
```

For Llama.cpp tool calling, see the [tool-calling section of the Llama.cpp guide](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/llama_cpp.md#tool-calling).

### Transformers

```bash
# MiniCPM5 support is in Transformers 5.25.0 and newer
pip install -U "transformers>=5.25.0" accelerate torch
```

```python
from transformers import AutoModelForCausalLM, AutoTokenizer
model_id = "openbmb/MiniCPM5-15B-A2.5B"
tokenizer = AutoTokenizer.from_pretrained(model_id)
model = AutoModelForCausalLM.from_pretrained(model_id, dtype="auto", device_map="auto")
messages = [{"role": "user", "content": "Who are you? Please briefly introduce yourself."}]
inputs = tokenizer.apply_chat_template(
    messages,
    tokenize=True,
    add_generation_prompt=True,
    enable_thinking=True, # Set to False to disable thinking mode
    return_dict=True,
    return_tensors="pt",
).to(model.device)
outputs = model.generate(**inputs, max_new_tokens=512)
print(tokenizer.decode(outputs[0][inputs["input_ids"].shape[-1]:], skip_special_tokens=True))
```

## Tool Usage & Agentic Integration

MiniCPM5-15B-A2.5B natively supports thinking mode, single-turn parallel multi-tool calling, and long-horizon multi-turn agentic workflows.

### Quick Example (Thinking On by Default / Disabling Thinking)

> **Notes**:
>
> - Thinking mode is **enabled by default** (`<think>...</think>` precedes tool calls or responses). To disable thinking for lower latency, explicitly pass `enable_thinking: false` (`chat_template_kwargs: {"enable_thinking": false}` for Chat Completions, `reasoning: {"effort": "none"}` for Responses, or `thinking: {"type": "disabled"}` for Anthropic Messages).
> - The current `chat_template.jinja` **does not strip historical thinking**. In multi-step tool-calling loops and agent trajectories, **passing back prior thinking** (`reasoning_content` / `reasoning` / `thinking`) is strongly recommended to preserve chain-of-thought continuity and maximize Prefix KV Cache hit rates.

```python
from openai import OpenAI

client = OpenAI(base_url="http://localhost:8000/v1", api_key="EMPTY")

tools = [{
    "type": "function",
    "function": {
        "name": "get_weather",
        "description": "Get current weather for a city.",
        "parameters": {
            "type": "object",
            "properties": {
                "city": {"type": "string", "description": "City name"},
                "unit": {"type": "string", "enum": ["celsius", "fahrenheit"]},
            },
            "required": ["city"],
        },
    },
}]

resp = client.chat.completions.create(
    model="MiniCPM5-15B-A2.5B",
    messages=[{"role": "user", "content": "Check today's weather in Beijing and Shanghai in celsius."}],
    tools=tools,
    temperature=1.0, top_p=0.95,
    max_tokens=2048,
    # Uncomment to disable thinking mode:
    # extra_body={"chat_template_kwargs": {"enable_thinking": False}},
)
print(resp.choices[0].message.tool_calls)
```

### Agent Harness Integration

Verified to work smoothly via the open-source manager [**CC Switch**](https://github.com/farion1231/cc-switch):

- **Claude Code** (Anthropic Messages protocol)

- **Codex CLI / Desktop** (OpenAI Responses protocol, with `namespace` multi-agent tool passthrough)

- **DeepSeek Harness** (OpenAI Chat Completions, Responses, or Anthropic Messages)

- **WorkBuddy** (OpenAI Chat Completions protocol)

For the full specification of request, parameter, response, and error formats, multi-turn parallel calling and historical thinking retention, local `transformers` usage, step-by-step harness setup, and FAQs, see [Tool Usage Guide](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/tool_usage.md).

## API Platform

MiniCPM5-15B-A2.5B is also available on the [MiniCPM Open Platform for On-Device Open-Source Models](https://platform.modelbest.cn/). The platform offers an online playground and hosted API access to the MiniCPM family of on-device open-source models, covering text, multimodal, speech synthesis, real-time conversation, and document parsing, and is compatible with the OpenAI API specification.

After creating an API key in the console, set the base URL to `https://api.modelbest.cn/v1`, the model name to `MiniCPM5-15B-A2.5B`, and fill in your API key, and you can call it directly. See the [API documentation](https://platform.modelbest.cn/console/docs) for API key application and full usage details.

For questions, issues, or feedback, please reach us on [Discord](https://discord.gg/3cGQn9b3YM) or our [Feishu group](https://applink.feishu.cn/client/chat/chatter/add_by_link?link_token=559o65ab-9086-442a-96c9-cf382e80b22d).

## Running on iOS

MiniCPM5-15B-A2.5B runs on iOS through MiniCPM-V-Apps:

1. Install [MiniCPM-V-Apps](https://testflight.apple.com/join/yNKyFZwW) via TestFlight.

2. In the app's model list, select MiniCPM5-15B-A2.5B and download it.

For faster inference, we recommend the quantized version: [`MiniCPM5-15B-A2.5B-Q3_gud-LCO-GGUF`](https://huggingface.co/openbmb/MiniCPM5-15B-A2.5B-Q3_gud-LCO-GGUF).
See [MiniCPM-V-Apps repository](https://github.com/OpenBMB/MiniCPM-V-Apps) for the app and source code. For detailed installation instructions and frequently asked questions, see [run MiniCPM5-15B-A2.5B on iOS](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/minicpm5_on_ios.md).

## GitHub Cookbooks and Agent Skills

MiniCPM5-15B-A2.5B uses the MiniCPM5 MoE architecture (`MiniCPM5MoEForCausalLM`), natively supported in Hugging Face Transformers (`minicpm5_moe`), so no `trust_remote_code` is needed. Step-by-step deployment and fine-tuning instructions are available in the GitHub cookbooks below. Agent Skills are provided as GitHub resources for coding agents such as Cursor and Claude Code to follow through deployment and validation.

### Deployment

| Backend         | Model format / use case                                                 | Cookbook                                                                                                           | Agent Skill                                                                                                     |
| --------------- | ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| HF Transformers | BF16 / FP16 local Python inference, GPU + CPU                           | [transformers.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/transformers.md) | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-deploy-transformers/SKILL.md) |
| vLLM            | BF16 / FP16 OpenAI server                                               | [vllm.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/vllm.md)                 | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-deploy-vllm/SKILL.md)         |
| SGLang          | BF16 / FP16 OpenAI server, recommended for tool calling                 | [sglang.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/sglang.md)             | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-deploy-sglang/SKILL.md)       |
| llama.cpp       | GGUF local inference, CPU/GPU                                           | [llama_cpp.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/llama_cpp.md)       | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-deploy-llama-cpp/SKILL.md)    |
| Ollama          | GGUF local on-device runtime                                            | [ollama.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/ollama.md)             | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-deploy-ollama/SKILL.md)       |
| LM Studio       | GGUF desktop app and OpenAI server                                  | [lmstudio.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/lmstudio.md)         | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-deploy-lmstudio/SKILL.md)     |
| MLX-VLM             | MLX affine 4-bit inference on Apple Silicon                             | [mlx.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/mlx.md)                   | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-deploy-mlx/SKILL.md)          |
| vLLM Ascend     | BF16 / FP16 OpenAI server                                               | [vllm_ascend.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/vllm_ascend.md)   | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-deploy-vllm-ascend/SKILL.md)  |
| LiteRT-LM       | `.litertlm` on-device runtime: desktop / server, CPU + GPU  | [litert.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/deployment/minicpm5-15b-a2.5b/litert.md)             | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-deploy-litert/SKILL.md)       |

### Fine-tuning

| Framework     | Use case               | Cookbook                                                                                                         | Agent Skill                                                                                                       |
| ------------- | ---------------------- | ---------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| TRL + PEFT    | LoRA / SFT fine-tuning | [trl.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/finetune/minicpm5-15b-a2.5b/trl.md)                   | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-finetune-trl/SKILL.md)          |
| LLaMA-Factory | Fine-tuning            | [llamafactory.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/finetune/minicpm5-15b-a2.5b/llamafactory.md) | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-finetune-llamafactory/SKILL.md) |
| ms-swift      | Fine-tuning            | [ms_swift.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/finetune/minicpm5-15b-a2.5b/ms_swift.md)         | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-finetune-ms-swift/SKILL.md)     |
| unsloth       | Fine-tuning            | [unsloth.md](https://github.com/OpenBMB/MiniCPM/blob/main/docs/finetune/minicpm5-15b-a2.5b/unsloth.md)           | [SKILL.md](https://github.com/OpenBMB/MiniCPM/blob/main/skills/minicpm5-15b-a2p5b-finetune-unsloth/SKILL.md)      |

### Other Supported Frameworks

In addition to the deployment and fine-tuning frameworks listed above, MiniCPM5-15B-A2.5B is also supported by FlagOS for multi-chip deployment, including **BF16 releases for T-Head, NVIDIA, Huawei Ascend, Hygon, Kunlunxin, MetaX, Moore Threads, and Iluvatar**, plus a **W4A8 release for ARM CPUs**.

#### FlagOS Overview

FlagOS is a fully open-source system software stack designed to unify the model–system–chip layers and foster an open, collaborative ecosystem. It enables a “develop once, run anywhere” workflow across diverse AI accelerators, unlocking hardware performance, eliminating fragmentation among vendor-specific software stacks, and substantially lowering the cost of porting and maintaining AI workloads. The mission of FlagOS is to enable open AI computation and lower the barrier to AI usage and innovation worldwide.

Official website: [flagos.io](https://flagos.io/) · Developer documentation: [docs.flagos.io](https://docs.flagos.io/en/latest/)

<details>
<summary>FlagOS multi-chip support and usage</summary>

#### FlagOS Multi-Chip Support and Downloads

FlagRelease provides tools for model migration, adaptation, evaluation, and release across AI chip architectures. Select the version for your target hardware from the repositories below.

| Chip / Platform | Precision | MiniCPM5-15B-A2.5B                                                                                                                                                                            |
| --------------- | --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T-Head          | BF16      | [ModelScope](https://modelscope.cn/models/FlagRelease/MiniCPM5-15B-A2.5B-BF16-zhenwu-FlagOS) / [Hugging Face](https://huggingface.co/FlagRelease/MiniCPM5-15B-A2.5B-BF16-zhenwu-FlagOS)       |
| NVIDIA          | BF16      | [ModelScope](https://modelscope.cn/models/FlagRelease/MiniCPM5-15B-A2.5B-BF16-nvidia-FlagOS) / [Hugging Face](https://huggingface.co/FlagRelease/MiniCPM5-15B-A2.5B-BF16-nvidia-FlagOS)       |
| Huawei Ascend   | BF16      | [ModelScope](https://modelscope.cn/models/FlagRelease/MiniCPM5-15B-A2.5B-BF16-ascend-FlagOS) / [Hugging Face](https://huggingface.co/FlagRelease/MiniCPM5-15B-A2.5B-BF16-ascend-FlagOS)       |
| Hygon           | BF16      | [ModelScope](https://modelscope.cn/models/FlagRelease/MiniCPM5-15B-A2.5B-BF16-hygon-FlagOS) / [Hugging Face](https://huggingface.co/FlagRelease/MiniCPM5-15B-A2.5B-BF16-hygon-FlagOS)         |
| Kunlunxin       | BF16      | [ModelScope](https://modelscope.cn/models/FlagRelease/MiniCPM5-15B-A2.5B-BF16-kunlunxin-FlagOS) / [Hugging Face](https://huggingface.co/FlagRelease/MiniCPM5-15B-A2.5B-BF16-kunlunxin-FlagOS) |
| MetaX           | BF16      | [ModelScope](https://modelscope.cn/models/FlagRelease/MiniCPM5-15B-A2.5B-BF16-metax-FlagOS) / [Hugging Face](https://huggingface.co/FlagRelease/MiniCPM5-15B-A2.5B-BF16-metax-FlagOS)         |
| Moore Threads   | BF16      | [ModelScope](https://modelscope.cn/models/FlagRelease/MiniCPM5-15B-A2.5B-BF16-mthreads-FlagOS) / [Hugging Face](https://huggingface.co/FlagRelease/MiniCPM5-15B-A2.5B-BF16-mthreads-FlagOS)   |
| Iluvatar        | BF16      | [ModelScope](https://modelscope.cn/models/FlagRelease/MiniCPM5-15B-A2.5B-BF16-iluvatar-FlagOS) / [Hugging Face](https://huggingface.co/FlagRelease/MiniCPM5-15B-A2.5B-BF16-iluvatar-FlagOS)   |
| ARM CPU         | W4A8      | [ModelScope](https://modelscope.cn/models/FlagRelease/MiniCPM5-15B-A2.5B-W4A8-arm-FlagOS) / [Hugging Face](https://huggingface.co/FlagRelease/MiniCPM5-15B-A2.5B-W4A8-arm-FlagOS)             |

The ARM W4A8 release has its own deployment procedure. Refer to its model card for supported devices, operating systems, and inference commands.

#### FlagOS Installation and Usage

Prepare the drivers and runtime required by your platform's model card, and download the corresponding model files. The example below downloads the **T-Head BF16 version**:

```bash
python -m pip install --upgrade huggingface_hub
hf download FlagRelease/MiniCPM5-15B-A2.5B-BF16-zhenwu-FlagOS \
  --local-dir ./models/MiniCPM5-15B-A2.5B-BF16-zhenwu-FlagOS
```

For another platform, use its repository from the table above. Model files are also available through ModelScope.

##### Option 1: Use a FlagRelease Image

If the selected model card provides a container image:

1. Pull the image specified for your platform.
2. Start the container with the required device mappings and model directory mounts.
3. Run the inference example or start the service using the model card's commands and hardware settings.

##### Option 2: Install from Source

For source deployment, use the inference framework and component revisions specified by the selected model card. FlagOS provides installation guides for its inference plugins:

- **vLLM-plugin-FL**: [GitHub](https://github.com/flagos-ai/vllm-plugin-FL/blob/main/README.md)
- **SGLang-plugin-FL**: [GitHub](https://github.com/flagos-ai/sglang-plugin-FL/blob/main/README.md)

The following installation sequence is for **T-Head with vLLM-plugin-FL**. Prepare a compatible PyTorch build and the required build tools, then set `MINICPM5_VLLM_REF`, `MINICPM5_PLUGIN_REF`, and `MINICPM5_GEMS_REF` to the tags or commit IDs specified in the T-Head model card.

```bash
: "${MINICPM5_VLLM_REF:?Set the vLLM revision required by the model card}"
: "${MINICPM5_PLUGIN_REF:?Set the vLLM-plugin-FL revision required by the model card}"
: "${MINICPM5_GEMS_REF:?Set the FlagGems revision required by the model card}"

# 1. Install vLLM for the T-Head backend.
git clone https://github.com/vllm-project/vllm.git
cd vllm
git checkout "$MINICPM5_VLLM_REF"
VLLM_TARGET_DEVICE=empty python -m pip install -v --no-build-isolation --no-deps .
cd ..

# 2. Install vLLM-plugin-FL.
git clone https://github.com/flagos-ai/vllm-plugin-FL.git
cd vllm-plugin-FL
git checkout "$MINICPM5_PLUGIN_REF"
python -m pip install --no-build-isolation -e .
cd ..

# 3. Install FlagGems.
git clone https://github.com/flagos-ai/FlagGems.git
cd FlagGems
git checkout "$MINICPM5_GEMS_REF"
python -m pip install --no-build-isolation -e .
cd ..
```

Install the [FlagTree compiler](https://github.com/flagos-ai/FlagTree) and [FlagCX communication library](https://github.com/flagos-ai/FlagCX) as required by your platform. Apply any model-specific patches and environment settings before running inference.

##### Run Inference

The following text-generation example uses the downloaded BF16 model files in a configured **T-Head vLLM-plugin-FL environment** with MiniCPM5-15B-A2.5B support. Save it as `inference.py`. Set `tensor_parallel_size` and other runtime parameters in the `LLM` call as required by your hardware and model card.

```python
from vllm import LLM, SamplingParams


if __name__ == "__main__":
    prompts = ["Explain why the sky appears blue."]
    sampling_params = SamplingParams(max_tokens=512, temperature=0.0)

    llm = LLM(
        model="./models/MiniCPM5-15B-A2.5B-BF16-zhenwu-FlagOS",
        trust_remote_code=True,
    )
    outputs = llm.generate(prompts, sampling_params)
    for output in outputs:
        print(f"Prompt: {output.prompt!r}")
        print(f"Generated: {output.outputs[0].text!r}")
```

```bash
VLLM_PLUGINS=fl python inference.py
```

</details>

## Limitations and Disclaimer

This model has no autonomous intent or legal personhood; its outputs are text generated from statistical patterns and may be inaccurate, biased, or offensive, and may be manipulated by carefully crafted prompts ("jailbreaks") into producing unintended content. Its responses on sensitive topics such as politics, health, finance, and law are not reviewed by experts and should not be treated as professional advice.

This model is provided "**AS IS**", without warranty of any kind, express or implied, and the developers are not liable for any damages arising from its use. Users must employ the model only for lawful, compliant, and ethical purposes, configure their own safeguards, and label AI-generated content where required; deliberate jailbreaking, injection attacks, or inducing harmful output is prohibited, and any such testing is at the user's own risk.

## License

This repository and MiniCPM model weights are released under the [Apache-2.0](https://github.com/OpenBMB/MiniCPM/blob/main/LICENSE) License.

## Citation

Please cite our paper if you find our work valuable:

```bibtex
@article{minicpm4,
  title={Minicpm4: Ultra-efficient llms on end devices},
  author={MiniCPM, Team},
  journal={arXiv preprint arXiv:2506.07900},
  year={2025}
}
```
<!-- /verbatim -->
