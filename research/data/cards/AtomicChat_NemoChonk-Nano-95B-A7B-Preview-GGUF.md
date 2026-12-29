---
pipeline_tag: image-text-to-text
base_model: mistralai/NemoChonk-Nano-95B-A7B-Preview
base_model_relation: quantized
license: other
license_name: mistral-5-ecosystem-open-weight-license
license_link: LICENSE.md
tags:
- gguf
- mistral
- moe
---

# How to Run Mistral 5 Nano Locally
<p style="margin-top: 0; margin-bottom: 0;">
  <em>Seven GGUF builds of <a href="https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview">Mistral 5 Nano Preview (NemoChonk 95B A7B)</a> for text and images, from 23.91 to 59.05 GB.</em>
</p>
<div style="display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-top: 10px; margin-bottom: 10px;">
  <a href="https://atomic.chat/?utm_source=huggingface&utm_medium=referral&utm_campaign=hf_nemochonk_nano&utm_content=btn_atomic"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_atomic.png" width="162" alt="Atomic Chat"></a>
  <a href="https://discord.gg/8wGSsvmg4V"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_discord.png" width="119" alt="Discord"></a>
  <a href="https://github.com/AtomicBot-ai/Atomic-Chat"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_github.png" width="115" alt="GitHub"></a>
  <a href="https://x.com/atomic_chat_hq"><img src="https://huggingface.co/AtomicChat/Qwen3.8-27B-GGUF/resolve/main/btn_x.png" width="108" alt="X"></a>
</div>
<ul style="margin: 0 0 12px 0;">
  <li>For image input, we tested <a href="https://huggingface.co/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_XXS/NemoChonk-Nano-95B-A7B-Preview-IQ2_XXS.gguf">IQ2_XXS (28.95 GB)</a> and <a href="https://huggingface.co/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_M/NemoChonk-Nano-95B-A7B-Preview-IQ2_M.gguf">IQ2_M (34.71 GB)</a> with the BF16 vision projector.</li>
  <li>Run a single-file GGUF in <a href="https://atomic.chat/?utm_source=huggingface&utm_medium=referral&utm_campaign=hf_nemochonk_nano&utm_content=bullet_app">Atomic Chat</a> or use <a href="#run-locally">llama.cpp</a> for any of the seven builds.</li>
  <li>Read <a href="https://atomic.chat/blog/guides/how-to-run-mistral-5-nano-locally?utm_source=huggingface&utm_medium=referral&utm_campaign=hf_nemochonk_nano&utm_content=bullet_guide">our local setup guide</a> to choose a GGUF for your GPU or Mac and configure reasoning.</li>
</ul>
<hr style="margin: 0 0 16px 0;">

**Image and text input.** For images, download the [BF16 vision projector (3.38 GB)](https://huggingface.co/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/mmproj-NemoChonk-Nano-95B-A7B-Preview-BF16.gguf) separately and load it with `--mmproj`. For text alone, you only need the model weights. The torrents contain the model weights and license. [Run with images](#run-locally).

| Variant | Size | Download | BitTorrent | Checksum |
| --- | ---: | --- | --- | --- |
| IQ1_S | 23.91 GB | [GGUF](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-IQ1_S/NemoChonk-Nano-95B-A7B-Preview-IQ1_S.gguf) | [Torrent](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-IQ1_S.torrent) · [Magnet text](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-IQ1_S.magnet) | [SHA-256](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-IQ1_S.sha256) |
| IQ2_XXS | 28.95 GB | [GGUF](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_XXS/NemoChonk-Nano-95B-A7B-Preview-IQ2_XXS.gguf) | [Torrent](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_XXS.torrent) · [Magnet text](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_XXS.magnet) | [SHA-256](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_XXS.sha256) |
| IQ2_S | 28.79 GB | [GGUF](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_S/NemoChonk-Nano-95B-A7B-Preview-IQ2_S.gguf) | [Torrent](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_S.torrent) · [Magnet text](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_S.magnet) | [SHA-256](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_S.sha256) |
| IQ2_M | 34.71 GB | [GGUF](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_M/NemoChonk-Nano-95B-A7B-Preview-IQ2_M.gguf) | [Torrent](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_M.torrent) · [Magnet text](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_M.magnet) | [SHA-256](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-IQ2_M.sha256) |
| Q3_K_M | 47.57 GB | [GGUF](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-Q3_K_M/NemoChonk-Nano-95B-A7B-Preview-Q3_K_M.gguf) | [Torrent](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-Q3_K_M.torrent) · [Magnet text](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-Q3_K_M.magnet) | [SHA-256](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-Q3_K_M.sha256) |
| MXFP4_MOE | 53.38 GB | [Both shards](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/tree/main/NemoChonk-Nano-95B-A7B-Preview-MXFP4_MOE) | [Torrent](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-MXFP4_MOE.torrent) · [Magnet text](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-MXFP4_MOE.magnet) | [SHA-256](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-MXFP4_MOE.sha256) |
| Q4_K_M | 59.05 GB | [Both shards](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/tree/main/NemoChonk-Nano-95B-A7B-Preview-Q4_K_M) | [Torrent](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-Q4_K_M.torrent) · [Magnet text](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-Q4_K_M.magnet) | [SHA-256](/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-Q4_K_M.sha256) |

**Optional download.** [TensorFold DFlash2 drafter (1.84 GB)](#optional-tensorfold-dflash2-drafter) for compatible runtimes.

**MXFP4_MOE** keeps the original packed expert weights. The remaining eligible matrices use Q8_0. **Q4_K_M** requantizes the MXFP4 experts to Q4_K and Q6_K, which makes the file larger. Both presets use no importance matrix. File sizes are decimal GB. Runtime memory also includes the context cache and compute buffers.

**Lower-bit builds** use an importance matrix collected on the original checkpoint with the [AtomicChat calibration corpus](https://huggingface.co/datasets/AtomicChat/calib-corpora/tree/7c6e80da63170ebabb3110800b377309240f79de/builds/mistral-small-4-moe). We used 192 sequences of 512 tokens. Of the 14,336 layer-expert pairs, 14,303 received tokens (99.77%). The remaining 33 had no expert-specific calibration data. The smaller files trade precision for memory.
The IQ2 presets keep the indexer and SSM alpha and beta projections at Q8_0 where their shape allows.

**IQ1_S** uses 50 IQ1_S routed expert tensors. The expert down projections use Q2_K in blocks 3 and 4 and IQ2_XXS in blocks 5, 7, 36 and 37. We took the four IQ2_XXS tensors from our calibrated IQ2_XXS build. We checked all 992 non-expert tensors against the MXFP4_MOE source byte for byte, including the 402 Q8_0 tensors.

**IQ1_S is experimental.** It gave 8 exact answers on ten short prompts at both the 256- and 768-token generation limits. With 768 tokens, it gave no final answer for the capital of Italy and translated “good morning” into Spanish incorrectly. We used these same prompts to select this build over a 23.51 GB candidate that scored 6/10 at 256 tokens and 8/10 at 768. These checks do not measure general accuracy.

In a text-only test on one NVIDIA A10, this file ran with `-ngl 99 -c 2048 -np 1 -b 128 -ub 128` and peaked at 22,431 MiB of GPU memory (21.91 GiB) during these checks. Other devices, builds and batch sizes may use more.

**IQ2_XXS** and **IQ2_M** use a mixed recipe. We kept the routed expert tensors from each named preset and requantized 314 shared matrices, including the embeddings and output, from BF16 to Q8_0. This adds weight but improved the short-answer checks.

**IQ2_XXS** is slightly larger than IQ2_S because of the Q8_0 matrices. It gave five exact final answers on our five short prompts with a 256-token generation budget. The set is too small to rank general capabilities.

**IQ2_M** gave five factually correct answers within 256 generated tokens each. Four matched exactly. When asked for the capital of Italy in one word, the model correctly named Rome in a full sentence.

**IQ2_S is experimental.** It returned four correct final answers out of five at a 256-token generation limit. The Spanish translation prompt reached that limit before returning a final answer. Allow room for reasoning within the 2,048-token context.

Repeating the IQ2_S translation prompt with a 640-token generation budget still produced no final answer. For translation, use Q3_K_M or MXFP4_MOE, which answered this prompt correctly.

## Run locally

The [projector from ggml-org](https://huggingface.co/ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF/blob/5b23cecc099385045e5a93341377e3996b42a536/mmproj-NemoChonk-Nano-95B-A7B-Preview-BF16.gguf) is unchanged. [SHA-256](mmproj-NemoChonk-Nano-95B-A7B-Preview-BF16.gguf.sha256). We tested [llama.cpp 80ca635](https://github.com/ggml-org/llama.cpp/commit/80ca635e13fe0baadbb82861e5937b0400ce7ba2) on a Lambda RTX A6000 with a 2,048-token context shared by the image, prompt and response. These weights do not include an MTP head.

**Vision checks.** IQ2_XXS and IQ2_M each identified the color of a square in three images, classified a landscape photo and read the author’s name from a newspaper clipping. Both also answered a text-only arithmetic question correctly. We tested image input on these two variants only.

Peak GPU memory with the projector loaded was **30.74 GiB for IQ2_XXS** and **36.11 GiB for IQ2_M** on this setup. Image size, context and runtime settings can change memory use.

Replace the example paths below with the paths to your model and projector files.

Download one variant. For a split build, save both shards in the same directory and open the first shard. To use BitTorrent, open the torrent file or paste the contents of the magnet text into your client. Availability depends on seeders. If metadata or downloads stall, use the direct download links.

```bash
git clone https://github.com/ggml-org/llama.cpp.git
cd llama.cpp
git checkout --detach 80ca635e13fe0baadbb82861e5937b0400ce7ba2
cmake -S . -B build -DGGML_CUDA=ON -DLLAMA_BUILD_UI=OFF
cmake --build build --target llama-server -j 8
./build/bin/llama-server -m /path/to/NemoChonk-Nano-95B-A7B-Preview-IQ2_XXS.gguf \
  --mmproj /path/to/mmproj-NemoChonk-Nano-95B-A7B-Preview-BF16.gguf \
  -ngl 99 -np 1 -c 2048 -b 512 -ub 512 --jinja \
  --chat-template-file models/templates/mistralai-NemoChonk.jinja --reasoning-effort low
```

The command uses the official NemoChonk template included in llama.cpp to separate reasoning from the final answer. Send the image and prompt together to `/v1/chat/completions` as `image_url` and `text` content parts. For text-only use, omit `--mmproj` and its path.

Without the template override, some clients display the reasoning and final answer together. For our earlier [text tests](https://github.com/ggml-org/llama.cpp/commit/56489a569ded577e5420cedb839c47f0b338a17a), we checked tensor loading and five short prompts through llama-server on each listed build, covering arithmetic, translation and factual recall. These checks cover basic operation only.

## Optional TensorFold DFlash2 drafter

[Download DFlash2 (1.84 GB)](https://huggingface.co/AtomicChat/NemoChonk-Nano-95B-A7B-GGUF/tree/main/dflash2) for speculative decoding with NemoChonk Nano 95B A7B Preview. The drafter proposes tokens and the main model checks them. You still need the main model weights. Speed depends on your hardware, context length and runtime.

Use a runtime that explicitly supports this Nano DFlash2 checkpoint. The llama.cpp example above runs without it. To download just the drafter with the Hugging Face CLI, run

```bash
hf download AtomicChat/NemoChonk-Nano-95B-A7B-GGUF --include "dflash2/*" --local-dir .
```

The folder contains the original BF16 `model.safetensors`, `config.json` and [license](dflash2/LICENSE.md), copied unchanged from [TensorFold at revision 58774b4a](https://huggingface.co/TensorFold/NemoChonk-Nano-95B-A7B-DFlash2/tree/58774b4a72a121a0ed1dfdb33de1504649b11a3f). The GGUF torrents exclude this optional download.

SHA-256 of `dflash2/model.safetensors` is `7c0a4ac72bc969c3dcef2f78ad68e23997580f71423c361c5f7cb50af8c071e1`.

Mistral 5 Ecosystem Open-Weight License · 2026 - Mistral

## Conversion

We used [Mistral's original Nano checkpoint](https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview/tree/9cd610c3f4de49ebdaed5ca745acee74757713d6). It contains BF16 matrices paired with scales for optional MXFP8 quantization. Our [converter patch](nemochonk-bf16.patch) skips those scales for BF16 inputs to preserve their values. The patch is only needed to reproduce the earlier conversion at [56489a5](https://github.com/ggml-org/llama.cpp/commit/56489a569ded577e5420cedb839c47f0b338a17a). The published files load with the unmodified runtime.

For the follow-up builds, we used a working copy of the Tekken tokenizer without the optional `model_settings_builder` field for compatibility with mistral-common 1.12.0. The vocabulary, special tokens and tokenizer configuration are unchanged. The embedded template supplies the reasoning setting.

[License and attribution](LICENSE.md) · 2026 - Mistral

