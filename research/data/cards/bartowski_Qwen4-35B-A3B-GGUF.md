---
quantized_by: bartowski
pipeline_tag: text-generation
license: apache-2.0
base_model: Qwen/Qwen4-35B-A3B
base_model_relation: quantized
---

## Llamacpp imatrix Quantizations of Qwen4-35B-A3B by Qwen

Using <a href="https://github.com/ggml-org/llama.cpp/">llama.cpp</a> release <a href="https://github.com/ggml-org/llama.cpp/releases/tag/b12969">b12969</a> for quantization.

Original model: https://huggingface.co/Qwen/Qwen4-35B-A3B

<p>A vision-language chat model built on the Qwen4 architecture, a hybrid of linear and sparse attention with a mixture-of-experts language backbone, for general chat, image understanding and long-horizon agentic work with optional step-by-step reasoning. <em>(AI generated)</em></p>

**Model details:**
- Parameter count: 57B (source checkpoint)
- Input support: text
- Speculative decoding: yes (MTP) - [details](#mtp)
- imatrix: yes - [details](#imatrix)
- Perplexity/KLD measured: yes - [details](#perplexity)

[How to run](#how-to-run)

## Prompt format

No prompt format found, check original model page

**Don't know which to choose?** Grab [Q4_K_M](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q4_K_M.gguf) (37.31GB) - usually a good mix of size and performance. Download instructions available [here](#downloading-using-the-hugging-face-cli)

## Available files:

| Filename | Quant type | File Size | Split | bpw | PPL | Mean KLD | Same top-p | Notes |
| -------- | ---------- | --------- | ----- | --- | --- | -------- | ---------- | ----- |
| [Qwen4-35B-A3B-bf16.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/tree/main/Qwen4-35B-A3B-bf16) | bf16 | 112.81GB | true | 16.01 | - | - | - |  |
| [Qwen4-35B-A3B-Q8_0.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/tree/main/Qwen4-35B-A3B-Q8_0) | Q8_0 | 60.00GB | true | 8.51 | 7.54 | 0.0287 | 93.2% |  |
| [Qwen4-35B-A3B-Q6_K_L.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/tree/main/Qwen4-35B-A3B-Q6_K_L) | Q6_K_L | 54.90GB | true | 7.79 | 7.55 | 0.0304 | 92.9% | *recommended* |
| [Qwen4-35B-A3B-Q6_K.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q6_K.gguf) | Q6_K | 53.34GB | false | 7.57 | 7.53 | 0.0310 | 93.0% | *recommended* |
| [Qwen4-35B-A3B-Q6_K_S.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q6_K_S.gguf) | Q6_K_S | 51.97GB | false | 7.38 | 7.55 | 0.0329 | 92.9% | *recommended* |
| [Qwen4-35B-A3B-Q5_K_M.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q5_K_M.gguf) | Q5_K_M | 43.15GB | false | 6.12 | 7.53 | 0.0381 | 92.3% | *recommended* |
| [Qwen4-35B-A3B-Q5_K_S.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q5_K_S.gguf) | Q5_K_S | 41.24GB | false | 5.85 | 7.54 | 0.0391 | 92.0% | *recommended* |
| [Qwen4-35B-A3B-Q4_K_L.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q4_K_L.gguf) | Q4_K_L | 39.03GB | false | 5.54 | 7.52 | 0.0531 | 90.7% | *recommended* |
| [Qwen4-35B-A3B-Q4_K_M.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q4_K_M.gguf) | Q4_K_M | 37.31GB | false | 5.29 | 7.52 | 0.0586 | 90.4% | *recommended* |
| [Qwen4-35B-A3B-Q4_K_S.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q4_K_S.gguf) | Q4_K_S | 35.79GB | false | 5.08 | 7.55 | 0.0630 | 90.0% | *recommended* |
| [Qwen4-35B-A3B-Q4_1.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q4_1.gguf) | Q4_1 | 35.51GB | false | 5.04 | 7.55 | 0.0994 | 87.3% |  |
| [Qwen4-35B-A3B-IQ4_NL.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-IQ4_NL.gguf) | IQ4_NL | 34.75GB | false | 4.93 | 7.57 | 0.0635 | 90.1% |  |
| [Qwen4-35B-A3B-IQ4_XS.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-IQ4_XS.gguf) | IQ4_XS | 32.23GB | false | 4.57 | 7.58 | 0.0661 | 89.8% | *recommended* |
| [Qwen4-35B-A3B-Q4_0.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q4_0.gguf) | Q4_0 | 32.17GB | false | 4.57 | 7.80 | 0.1533 | 84.5% |  |
| [Qwen4-35B-A3B-IQ3_M.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-IQ3_M.gguf) | IQ3_M | 31.46GB | false | 4.46 | 7.82 | 0.1133 | 87.1% |  |
| [Qwen4-35B-A3B-Q3_K_L.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q3_K_L.gguf) | Q3_K_L | 30.54GB | false | 4.33 | 7.66 | 0.1123 | 86.8% |  |
| [Qwen4-35B-A3B-Q3_K_M.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q3_K_M.gguf) | Q3_K_M | 29.72GB | false | 4.22 | 7.68 | 0.1291 | 85.9% |  |
| [Qwen4-35B-A3B-IQ3_XS.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-IQ3_XS.gguf) | IQ3_XS | 28.62GB | false | 4.06 | 7.98 | 0.1436 | 85.2% |  |
| [Qwen4-35B-A3B-Q3_K_S.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q3_K_S.gguf) | Q3_K_S | 28.62GB | false | 4.06 | 7.70 | 0.1440 | 85.1% | *not recommended* |
| [Qwen4-35B-A3B-IQ3_XXS.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-IQ3_XXS.gguf) | IQ3_XXS | 27.92GB | false | 3.96 | 7.79 | 0.1705 | 84.4% |  |
| [Qwen4-35B-A3B-Q2_K.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-Q2_K.gguf) | Q2_K | 26.32GB | false | 3.74 | 7.97 | 0.2840 | 79.3% |  |
| [Qwen4-35B-A3B-IQ2_M.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-IQ2_M.gguf) | IQ2_M | 25.52GB | false | 3.62 | 8.26 | 0.2832 | 79.7% |  |
| [Qwen4-35B-A3B-IQ2_S.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-IQ2_S.gguf) | IQ2_S | 24.55GB | false | 3.48 | 8.40 | 0.3574 | 77.1% |  |
| [Qwen4-35B-A3B-IQ2_XS.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-IQ2_XS.gguf) | IQ2_XS | 23.59GB | false | 3.35 | 8.46 | 0.3960 | 76.1% |  |
| [Qwen4-35B-A3B-IQ1_M.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-IQ1_M.gguf) | IQ1_M | 21.80GB | false | 3.09 | 10.27 | 0.6980 | 68.0% | *not recommended* |

**About these sizes:** 36.4 % of this model's weights (`per_layer_token_embd` (128 wide)) have row widths that llama.cpp's 256-wide K and IQ block types cannot use, so each size gives them one of the 32-wide types instead (Q4_0 to Q8_0, or IQ4_NL), whatever type its name asks for, and the files above are closer together in size than usual. IQ2_XXS was not made: it would have come out within 0.7 % of the size of IQ2_XS, the same kind of file.

Download a specific file:

```
hf download bartowski/Qwen4-35B-A3B-GGUF --include "Qwen4-35B-A3B-Q4_K_M.gguf" --local-dir ./
```

## Downloading using the Hugging Face CLI

<details>
  <summary>Click to view download instructions</summary>

First, make sure you have the Hugging Face CLI installed:

```
pip install -U "huggingface_hub[cli]"
```

Download a specific file:

```
hf download bartowski/Qwen4-35B-A3B-GGUF --include "Qwen4-35B-A3B-Q4_K_M.gguf" --local-dir ./
```

The files marked `true` in the Split column above are stored as multiple parts in a folder. To download all the parts to a local folder, run:

```
hf download bartowski/Qwen4-35B-A3B-GGUF --include "Qwen4-35B-A3B-Q8_0/*" --local-dir ./
```

You can either specify a new local-dir (Qwen4-35B-A3B-Q8_0) or download them all in place (./)

</details>

## How to run

These quants run with [llama.cpp](https://github.com/ggml-org/llama.cpp) - installable in one line via [llama.app](https://llama.app/):

```
curl -LsSf https://llama.app/install.sh | sh
llama-server -hf bartowski/Qwen4-35B-A3B-GGUF:Q4_K_M
```

llama-server includes a built-in chat web UI, served at http://localhost:8080 by default.

These quants were made with llama.cpp release b12969 - if this model's architecture is newly supported, you'll need that release or newer to run them.

They also work in: [LM Studio](https://lmstudio.ai/) · [koboldcpp](https://github.com/LostRuins/koboldcpp) · [ramalama](https://github.com/containers/ramalama) · [Jan AI](https://www.jan.ai/) · [Text Generation Web UI](https://github.com/oobabooga/text-generation-webui) · [LoLLMs](https://github.com/ParisNeo/lollms) · [Atomic Chat](https://atomic.chat/)

## MTP

This model has MTP (Multi-Token Prediction) layers, and they are included in these quants

MTP layers act as a built-in draft model, letting llama.cpp run speculative decoding for faster generation. To use them, add the following flag to your llama.cpp command:

```
--spec-type draft-mtp
```

Note: the MTP layers are stored at Q4_0 in every quant except Q8_0. Imatrix calibration does not exercise them, so the imatrix has nothing to offer these layers, and Q4_0 is chosen for its speed, which massively benefits MTP performance.

## Per-tensor layouts

Some of these files were built with a layout computed for this model instead of llama.cpp's standard one-size-fits-all rules. A Q4_K_M is still mostly Q4_K; the extra precision goes to the weights this particular model is most sensitive to. The S, M or L in a name says how much of the model stays at the base precision: about 90 % for S, 70 % for M and 50 % for L. An `_L` name is simply the large size of its family. Q4_K_L is to Q4_K_M what Q4_K_M is to Q4_K_S; Q6_K_S, Q6_K and Q6_K_L are the small, medium and large sizes of Q6_K, with Q6_K_L about halfway to Q8_0. In earlier releases an `_L` name meant the embedding and output weights were kept at Q8_0; in these files it means the larger size of the base type. There is no size target, so each file's bits per weight is reported rather than promised.

The layout each of these files was built with is published in the [`layouts/`](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/tree/main/layouts) folder: `<file>.tensor-types.txt` is the exact `--tensor-type-file` given to `llama-quantize`, and `<file>.layout.json` records how it was computed, including the generator version, the llama.cpp release and the commit, so any of them can be rebuilt. The code that computed them is public at [`quantization-config`](https://github.com/bartowski1182/quantization-config); its tag `key-e91381584eebe40f` is the exact snapshot these files record. The method is described in [this write-up](https://huggingface.co/blog/bartowski/per-tensor-layout-maps-for-gguf-quantization).

Checked on this model before any of these files were released: Q4_K_M reached 0.87×, Q3_K_M 0.28× and IQ1_M 0.80× the KL divergence of the standard layout at the same file size.

<details>
<summary>Layout details</summary>

Files built from a computed layout:

| Quant | Size | Body bits/weight | File bits/weight | Body kept at base type |
| ----- | ---- | ---------------- | ---------------- | ---------------------- |
| Q6_K_L | 54.90GB | 7.40 | 7.79 | 50 % |
| Q6_K | 53.34GB | 7.03 | 7.57 | 71 % |
| Q6_K_S | 51.97GB | 6.71 | 7.38 | 90 % |
| Q5_K_M | 43.15GB | 6.14 | 6.12 | 70 % |
| Q5_K_S | 41.24GB | 5.69 | 5.85 | 90 % |
| Q4_K_L | 39.03GB | 5.47 | 5.54 | 50 % |
| Q4_K_M | 37.31GB | 5.06 | 5.29 | 70 % |
| Q4_K_S | 35.79GB | 4.71 | 5.08 | 91 % |
| IQ4_NL | 34.75GB | 5.06 | 4.93 | 70 % |
| IQ4_XS | 32.23GB | 4.47 | 4.57 | 90 % |
| IQ3_M | 31.46GB | 4.29 | 4.46 | 50 % |
| Q3_K_L | 30.54GB | 4.07 | 4.33 | 50 % |
| Q3_K_M | 29.72GB | 3.88 | 4.22 | 70 % |
| IQ3_XS | 28.62GB | 3.62 | 4.06 | 90 % |
| Q3_K_S | 28.62GB | 3.62 | 4.06 | 90 % |
| IQ3_XXS | 27.92GB | 3.46 | 3.96 | 70 % |
| Q2_K | 26.32GB | 3.08 | 3.74 | 70 % |
| IQ2_M | 25.52GB | 2.89 | 3.62 | 70 % |
| IQ2_S | 24.55GB | 2.66 | 3.48 | 70 % |
| IQ2_XS | 23.59GB | 2.44 | 3.35 | 90 % |
| IQ1_M | 21.80GB | 2.02 | 3.09 | 70 % |

Checked on this model: the computed layout against the standard one, measured by KL divergence against the unquantized model. The ratio compares each computed file with the standard ladder read at that file's own size, so it can differ from the two KLD columns when the two files differ in size.

| Quant | Computed layout KLD | Standard layout KLD | Ratio at equal size | Size vs standard file |
| ----- | ------------------- | ------------------- | ------------------- | --------------------- |
| Q4_K_M | 0.0586 ± 0.0010 | 0.0884 ± 0.0013 | 0.87× | +2.9 % |
| Q3_K_M | 0.1291 ± 0.0020 | 0.6377 ± 0.0057 | 0.28× | +4.3 % |
| IQ1_M | 0.6980 ± 0.0072 | 0.9133 ± 0.0082 | 0.80× | +4.7 % |

How it works: the base type is a floor for every body tensor and a fixed share of the body bytes stays at it (90 % for S, 70 % for M, 50 % for L); the remaining bytes go where a cross-model sensitivity prior, measured by KL divergence against the unquantized model, says they buy the most quality. The embedding and output tensors are sized by their share of the file: a small table is kept at Q8_0, a large one follows the file's bitrate. A K-quant and the IQ quant with the same base bitrate (Q3_K_S and IQ3_XS, Q3_K_M and IQ3_S, Q3_K_L and IQ3_M) come out at about the same size; the IQ file is the GPU-oriented twin.

</details>

## Perplexity

Perplexity and KL divergence measured against the bf16 model on `wiki.test.raw` over 100 chunks.

<details>
<summary>Click to view full KL-divergence statistics</summary>

- Reference model: bf16
- Dataset: wiki.test.raw
- Chunks: 100
- Base PPL: 7.5358 ± 0.12713
- llama.cpp build: b12969

### Summary

| Quant | PPL(Q) | PPL(Q)/PPL(base) | PPL(Q)-PPL(base) | Mean KLD | Mean Δp | RMS Δp | Same top-p |
| ----- | ----- | ----- | ----- | ----- | ----- | ----- | ----- |
| Q8_0 | 7.5381 ± 0.127061 | 1.00157 ± 0.001906 | 0.011829 ± 0.014338 | 0.028685 ± 0.000519 | -0.068 ± 0.029% | 4.685 ± 0.101% | 93.227 ± 0.157% |
| Q6_K_L | 7.54659 ± 0.127292 | 1.0027 ± 0.002002 | 0.020326 ± 0.015061 | 0.030436 ± 0.000539 | -0.078 ± 0.03% | 4.86 ± 0.112% | 92.937 ± 0.16% |
| Q6_K | 7.53138 ± 0.126982 | 1.00068 ± 0.002036 | 0.005113 ± 0.015322 | 0.03104 ± 0.000546 | -0.055 ± 0.03% | 4.857 ± 0.109% | 93.008 ± 0.16% |
| Q6_K_S | 7.54599 ± 0.127433 | 1.00262 ± 0.002067 | 0.019726 ± 0.015547 | 0.032902 ± 0.000598 | -0.03 ± 0.031% | 4.921 ± 0.112% | 92.902 ± 0.161% |
| Q5_K_M | 7.53045 ± 0.126913 | 1.00056 ± 0.002219 | 0.004185 ± 0.016694 | 0.038125 ± 0.000711 | -0.065 ± 0.034% | 5.377 ± 0.108% | 92.255 ± 0.167% |
| Q5_K_S | 7.53755 ± 0.127133 | 1.0015 ± 0.002291 | 0.011279 ± 0.017232 | 0.039134 ± 0.00068 | -0.096 ± 0.034% | 5.422 ± 0.112% | 92.039 ± 0.17% |
| Q4_K_L | 7.52156 ± 0.126605 | 0.999375 ± 0.002654 | -0.004705 ± 0.019979 | 0.053136 ± 0.000917 | -0.073 ± 0.039% | 6.191 ± 0.119% | 90.729 ± 0.182% |
| Q4_K_M | 7.5188 ± 0.126557 | 0.999008 ± 0.00274 | -0.007465 ± 0.02063 | 0.058592 ± 0.001023 | -0.07 ± 0.041% | 6.606 ± 0.122% | 90.435 ± 0.184% |
| Q4_K_S | 7.55424 ± 0.127345 | 1.00372 ± 0.002854 | 0.027966 ± 0.021449 | 0.063011 ± 0.001143 | -0.092 ± 0.042% | 6.683 ± 0.127% | 90.027 ± 0.188% |
| Q4_1 | 7.55174 ± 0.126299 | 1.00338 ± 0.0036 | 0.025473 ± 0.027039 | 0.099404 ± 0.001461 | -0.401 ± 0.052% | 8.254 ± 0.128% | 87.345 ± 0.208% |
| IQ4_NL | 7.57289 ± 0.127658 | 1.00619 ± 0.002923 | 0.046627 ± 0.021953 | 0.063513 ± 0.001115 | -0.24 ± 0.044% | 6.988 ± 0.137% | 90.145 ± 0.187% |
| IQ4_XS | 7.58187 ± 0.12791 | 1.00739 ± 0.002982 | 0.0556 ± 0.022394 | 0.066093 ± 0.001081 | -0.206 ± 0.044% | 7.006 ± 0.132% | 89.839 ± 0.189% |
| Q4_0 | 7.79797 ± 0.132913 | 1.0361 ± 0.0046 | 0.271699 ± 0.034546 | 0.153278 ± 0.002065 | -0.449 ± 0.063% | 10.141 ± 0.142% | 84.498 ± 0.227% |
| IQ3_M | 7.81624 ± 0.13311 | 1.03853 ± 0.004006 | 0.289968 ± 0.030248 | 0.113261 ± 0.001834 | -0.64 ± 0.056% | 8.948 ± 0.146% | 87.129 ± 0.21% |
| Q3_K_L | 7.65839 ± 0.129213 | 1.01755 ± 0.003893 | 0.13212 ± 0.029158 | 0.112323 ± 0.001753 | -0.377 ± 0.056% | 8.947 ± 0.142% | 86.816 ± 0.212% |
| Q3_K_M | 7.67913 ± 0.129367 | 1.02031 ± 0.004182 | 0.152863 ± 0.031277 | 0.129082 ± 0.001991 | -0.559 ± 0.06% | 9.619 ± 0.152% | 85.867 ± 0.218% |
| IQ3_XS | 7.97659 ± 0.136557 | 1.05983 ± 0.00462 | 0.450325 ± 0.035132 | 0.143636 ± 0.002225 | -1.061 ± 0.063% | 10.171 ± 0.156% | 85.235 ± 0.222% |
| Q3_K_S | 7.6982 ± 0.130087 | 1.02284 ± 0.004477 | 0.171926 ± 0.033495 | 0.143998 ± 0.002235 | -0.54 ± 0.063% | 10.055 ± 0.153% | 85.114 ± 0.223% |
| IQ3_XXS | 7.79373 ± 0.131827 | 1.03554 ± 0.004854 | 0.267463 ± 0.036269 | 0.170494 ± 0.002607 | -0.74 ± 0.068% | 10.841 ± 0.161% | 84.416 ± 0.227% |
| Q2_K | 7.97429 ± 0.134273 | 1.05953 ± 0.00643 | 0.448017 ± 0.047632 | 0.284003 ± 0.003759 | -1.556 ± 0.086% | 13.836 ± 0.174% | 79.255 ± 0.254% |
| IQ2_M | 8.25621 ± 0.141124 | 1.09699 ± 0.006751 | 0.729942 ± 0.050593 | 0.283193 ± 0.003799 | -1.918 ± 0.086% | 13.856 ± 0.172% | 79.718 ± 0.252% |
| IQ2_S | 8.40296 ± 0.143035 | 1.11648 ± 0.007509 | 0.87669 ± 0.055927 | 0.357428 ± 0.004526 | -2.61 ± 0.096% | 15.571 ± 0.179% | 77.071 ± 0.263% |
| IQ2_XS | 8.45747 ± 0.142517 | 1.12373 ± 0.007871 | 0.9312 ± 0.0581 | 0.396011 ± 0.004829 | -3.154 ± 0.101% | 16.428 ± 0.181% | 76.149 ± 0.267% |
| IQ1_M | 10.2723 ± 0.176577 | 1.36485 ± 0.012886 | 2.74599 ± 0.096836 | 0.698028 ± 0.007165 | -7.087 ± 0.133% | 22.329 ± 0.198% | 68.027 ± 0.292% |

### KLD percentile ladder

| Quant | Max | 99.9% | 99% | 95% | 90% | Median | 10% | 5% | 1% | 0.1% | Min |
| ----- | ----- | ----- | ----- | ----- | ----- | ----- | ----- | ----- | ----- | ----- | ----- |
| Q8_0 | 2.7213 | 1.13909 | 0.316307 | 0.106155 | 0.062137 | 0.009748 | 8.6e-05 | 1.5e-05 | 1e-06 | -1e-05 | -0.000158 |
| Q6_K_L | 3.10709 | 1.01717 | 0.339891 | 0.11516 | 0.067249 | 0.010328 | 9.1e-05 | 1.5e-05 | 0 | -1.3e-05 | -0.000181 |
| Q6_K | 2.7172 | 1.20259 | 0.344823 | 0.116754 | 0.067206 | 0.010374 | 9.1e-05 | 1.6e-05 | 1e-06 | -1.3e-05 | -0.000165 |
| Q6_K_S | 2.91256 | 1.35049 | 0.350769 | 0.120981 | 0.071758 | 0.010844 | 9.1e-05 | 1.7e-05 | 1e-06 | -9e-06 | -0.000208 |
| Q5_K_M | 4.37523 | 1.33595 | 0.416399 | 0.142003 | 0.083165 | 0.012759 | 0.000114 | 2.1e-05 | 1e-06 | -9e-06 | -0.000165 |
| Q5_K_S | 3.73205 | 1.38881 | 0.425027 | 0.148199 | 0.085886 | 0.013637 | 0.00012 | 2.1e-05 | 1e-06 | -7e-06 | -0.000193 |
| Q4_K_L | 6.00326 | 1.6975 | 0.583557 | 0.201719 | 0.114698 | 0.018372 | 0.00016 | 2.9e-05 | 2e-06 | -6e-06 | -0.000174 |
| Q4_K_M | 6.00723 | 2.0911 | 0.653591 | 0.220533 | 0.125851 | 0.020056 | 0.000181 | 3.3e-05 | 2e-06 | -7e-06 | -0.00018 |
| Q4_K_S | 8.2339 | 2.324 | 0.723422 | 0.232061 | 0.134842 | 0.021579 | 0.000185 | 3.4e-05 | 2e-06 | -4e-06 | -0.000189 |
| Q4_1 | 6.84571 | 2.73931 | 1.06743 | 0.37372 | 0.219715 | 0.038576 | 0.000337 | 6.5e-05 | 4e-06 | -2e-06 | -0.000172 |
| IQ4_NL | 6.48591 | 2.37891 | 0.720653 | 0.2384 | 0.135405 | 0.021476 | 0.000193 | 3.4e-05 | 2e-06 | -8e-06 | -0.000169 |
| IQ4_XS | 6.3101 | 2.17261 | 0.734668 | 0.250627 | 0.143679 | 0.023428 | 0.000222 | 4.1e-05 | 2e-06 | -4e-06 | -0.000114 |
| Q4_0 | 9.10779 | 3.86258 | 1.54886 | 0.58826 | 0.353461 | 0.061996 | 0.000517 | 9.7e-05 | 7e-06 | -0 | -0.000153 |
| IQ3_M | 8.37351 | 3.80912 | 1.29075 | 0.427847 | 0.24737 | 0.040303 | 0.000377 | 6.8e-05 | 5e-06 | -5e-06 | -0.000115 |
| Q3_K_L | 7.03787 | 3.22523 | 1.29451 | 0.427002 | 0.243124 | 0.040291 | 0.000341 | 6.2e-05 | 3e-06 | -5e-06 | -0.000184 |
| Q3_K_M | 7.50166 | 3.8281 | 1.54572 | 0.492882 | 0.280292 | 0.045693 | 0.000427 | 7.6e-05 | 4e-06 | -5e-06 | -0.000129 |
| IQ3_XS | 9.45538 | 4.19634 | 1.65246 | 0.54898 | 0.31611 | 0.052116 | 0.000517 | 9.1e-05 | 7e-06 | -1e-06 | -0.000197 |
| Q3_K_S | 9.23964 | 4.29736 | 1.78592 | 0.53415 | 0.311811 | 0.052343 | 0.000486 | 8.7e-05 | 6e-06 | -3e-06 | -0.000152 |
| IQ3_XXS | 10.315 | 5.25066 | 1.90377 | 0.649855 | 0.368788 | 0.061737 | 0.000614 | 0.00011 | 7e-06 | -1e-06 | -0.000126 |
| Q2_K | 13.9152 | 6.4878 | 3.00995 | 1.1116 | 0.658925 | 0.110264 | 0.001244 | 0.000223 | 1.5e-05 | 0 | -0.000145 |
| IQ2_M | 12.4556 | 6.54688 | 3.18646 | 1.10297 | 0.635259 | 0.10993 | 0.001301 | 0.000237 | 1.6e-05 | 0 | -0.000135 |
| IQ2_S | 15.3838 | 7.76221 | 3.67256 | 1.41325 | 0.821375 | 0.14576 | 0.00205 | 0.000394 | 2.7e-05 | 1e-06 | -2.7e-05 |
| IQ2_XS | 15.3326 | 8.4059 | 3.88027 | 1.52668 | 0.895833 | 0.171964 | 0.002735 | 0.000547 | 3.8e-05 | 2e-06 | -7.6e-05 |
| IQ1_M | 15.9894 | 10.3818 | 6.01804 | 2.6798 | 1.66338 | 0.337261 | 0.00722 | 0.001448 | 0.000105 | 6e-06 | -1e-06 |

Not measured: bf16

</details>

Also available as [perplexity.md](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/perplexity.md).

## imatrix

All quants made using imatrix option, with a calibration corpus rendered through this model's own chat template. The corpus pairs plain prose with tool-calling and reasoning conversations ([corpus source data](https://gist.github.com/bartowski1182/e26453c0404e24eb317543ec5360f87a)), encoded exactly as this model sees them at inference and processed with `--parse-special`, so chat-format special tokens contribute to the importance matrix. The imatrix is available here: [Qwen4-35B-A3B-imatrix.gguf](https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/blob/main/Qwen4-35B-A3B-imatrix.gguf).

<details>
<summary>Calibration render details</summary>

```json
{
  "recipe": "calibration-v6",
  "encoder": "tokenizer_encoder",
  "library_versions": {
    "transformers": "5.20.2",
    "tokenizers": "0.23.3",
    "tiktoken": "0.14.0",
    "blobfile": "3.3.0",
    "huggingface_hub": "1.31.0"
  },
  "chunk_size": 512,
  "prose_chunks": 214,
  "tool_chunks": 330,
  "total_chunks": 544,
  "n_conversations": 137,
  "conversation_token_lengths": [
    462,
    1525,
    1140,
    1402,
    1038,
    1256,
    3054,
    709,
    1120,
    1305,
    965,
    1994,
    779,
    1136,
    2663,
    1170,
    1018,
    884,
    635,
    616,
    1260,
    943,
    1302,
    1100,
    1756,
    1396,
    1537,
    791,
    1312,
    1529,
    1465,
    1103,
    1165,
    935,
    1028,
    1607,
    1543,
    1073,
    375,
    1808,
    1309,
    1023,
    1296,
    1886,
    1973,
    1200,
    1507,
    790,
    2830,
    1000,
    2752,
    685,
    920,
    853,
    915,
    596,
    2373,
    798,
    1046,
    985,
    1116,
    1069,
    811,
    1102,
    1066,
    1471,
    805,
    1449,
    2010,
    739,
    333,
    1020,
    3209,
    2728,
    607,
    825,
    917,
    956,
    1183,
    980,
    1041,
    692,
    1093,
    964,
    1189,
    1433,
    1299,
    1952,
    771,
    550,
    2640,
    650,
    1286,
    1572,
    1839,
    1103,
    541,
    1254,
    1139,
    1626,
    1727,
    1608,
    709,
    898,
    935,
    2748,
    638,
    618,
    661,
    1295,
    950,
    1460,
    666,
    360,
    329,
    2500,
    901,
    1036,
    1731,
    1922,
    2569,
    2551,
    699,
    878,
    738,
    842,
    1130,
    892,
    740,
    1253,
    728,
    608,
    1626,
    924,
    815,
    1200,
    1371
  ]
}
```

</details>

## ARM/AVX information

llama.cpp automatically "repacks" weights into an interleaved layout at load time for faster inference on ARM and AVX machines - details in [this PR](https://github.com/ggml-org/llama.cpp/pull/9921). This once required downloading special Q4_0_4_4/4_8/8_8 files; those are long gone. Online repacking now covers Q4_0, IQ4_NL, and most K-quants, so no special quant choice is needed for CPU inference.

## Which file should I choose?

<details>
  <summary>Click here for details</summary>

An older (early 2024) but still useful write-up with charts comparing quant performances is provided by Artefact2 [here](https://gist.github.com/Artefact2/b5f810600771265fc1e39442288e8ec9)

The first thing to figure out is how big a model you can run. To do this, you'll need to figure out how much RAM and/or VRAM you have.

If you want your model running as FAST as possible, you'll want to fit the whole thing on your GPU's VRAM. Aim for a quant with a file size 1-2GB smaller than your GPU's total VRAM.

If you want the absolute maximum quality, add both your system RAM and your GPU's VRAM together, then similarly grab a quant with a file size 1-2GB Smaller than that total.

Hugging Face can also do this math for you: add your hardware in your [Local Apps settings](https://huggingface.co/settings/local-apps) and the model page will show which files fit.

Next, you'll need to decide if you want to use an 'I-quant' or a 'K-quant'.

If you don't want to think too much, grab one of the K-quants. These are in format 'QX_K_X', like Q5_K_M.

If you want to get more into the weeds, you can check out this extremely useful feature chart:

[llama.cpp feature matrix](https://github.com/ggml-org/llama.cpp/wiki/Feature-matrix)

But basically, if you're aiming for below Q4, and you're running cuBLAS (Nvidia) or rocBLAS (AMD), you should look towards the I-quants. These are in format IQX_X, like IQ3_M. These are newer and offer better performance for their size.

These I-quants can also be used on CPU, but will be slower than their K-quant equivalent, so speed vs performance is a tradeoff you'll have to decide.

</details>

## Credits

Thank you kalomaze and Dampf for assistance in creating the imatrix calibration dataset.

Want to support my work? Visit my ko-fi page here: https://ko-fi.com/bartowski
