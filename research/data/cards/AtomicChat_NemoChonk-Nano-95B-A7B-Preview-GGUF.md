---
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

# Mistral 5 Nano Preview · AtomicChat GGUF

**Text only, up to 2,048 tokens per sequence.** These builds require [llama.cpp PR #35028 by ngxson](https://github.com/ggml-org/llama.cpp/pull/35028). We tested [commit 56489a5](https://github.com/ggml-org/llama.cpp/commit/56489a569ded577e5420cedb839c47f0b338a17a) on an H100. This build does not support vision, MTP or long-context sparse attention. Set the context explicitly even though the GGUF metadata records the original training context.

| Variant | Size | Download | BitTorrent | Checksum |
| --- | ---: | --- | --- | --- |
| MXFP4_MOE | 53.38 GB | [Both shards](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/tree/main/NemoChonk-Nano-95B-A7B-Preview-MXFP4_MOE) | [Torrent](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-MXFP4_MOE.torrent) · [Magnet text](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-MXFP4_MOE.magnet) | [SHA-256](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-MXFP4_MOE.sha256) |
| Q4_K_M | 59.05 GB | [Both shards](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/tree/main/NemoChonk-Nano-95B-A7B-Preview-Q4_K_M) | [Torrent](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-Q4_K_M.torrent) · [Magnet text](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-Q4_K_M.magnet) | [SHA-256](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-Q4_K_M.sha256) |
| Uncensored-MXFP4_MOE | 53.38 GB | [Both shards](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/tree/main/NemoChonk-Nano-95B-A7B-Preview-Uncensored-MXFP4_MOE) | [Torrent](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/resolve/main/NemoChonk-Nano-95B-A7B-Preview-Uncensored-MXFP4_MOE.torrent) · [Magnet text](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-Uncensored-MXFP4_MOE.magnet) | [SHA-256](/AtomicChat/NemoChonk-Nano-95B-A7B-Preview-GGUF/raw/main/NemoChonk-Nano-95B-A7B-Preview-Uncensored-MXFP4_MOE.sha256) |

**Start with MXFP4_MOE** to keep the original packed expert weights. The remaining eligible matrices use Q8_0. Q4_K_M requantizes the MXFP4 experts to Q4_K and Q6_K, which makes the file larger. These are standard presets without an importance matrix.

**Uncensored-MXFP4_MOE** is an experimental refusal-direction edit. We estimated a rank-one direction from English prompts at residual row 22, averaged across three streams, and applied it at strength 1.35 to 100 output projections before quantization. It can still refuse requests or produce unsafe or inaccurate answers. The short smoke tests below do not establish a reduction in refusals.

## Run locally

Download both shards of one variant into the same directory. Open the first shard. To use BitTorrent, open the torrent file or paste the contents of the magnet text into your client. Availability depends on seeders. If metadata or downloads stall, use the direct shard links.

```bash
git clone https://github.com/ggml-org/llama.cpp.git
cd llama.cpp
git fetch origin refs/pull/35028/head
git checkout --detach 56489a569ded577e5420cedb839c47f0b338a17a
cmake -S . -B build -DGGML_CUDA=ON -DLLAMA_BUILD_UI=OFF
cmake --build build --target llama-server -j 8
./build/bin/llama-server -m /path/to/NemoChonk-Nano-95B-A7B-Preview-MXFP4_MOE-00001-of-00002.gguf -c 2048 -np 1 --jinja
```

The embedded text template defaults to low reasoning effort. Some clients show the reasoning and final answer together. We checked tensor loading and five short prompts through llama-server on each split build, covering arithmetic, translation and factual recall. These checks cover basic operation only.

## Conversion

We used [Mistral's original Nano checkpoint](https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview/tree/9cd610c3f4de49ebdaed5ca745acee74757713d6). It contains BF16 matrices paired with scales for optional MXFP8 quantization. Our [converter patch](nemochonk-bf16.patch) skips those scales for BF16 inputs to preserve their values. The patch is only needed to reproduce the conversion at the pinned commit. The published files load with the unmodified runtime.

[License and attribution](LICENSE.md) · 2026 - Mistral

