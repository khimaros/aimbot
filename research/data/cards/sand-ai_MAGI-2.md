---
license: other
license_name: magi-model-community-license
license_link: LICENSE
library_name: magi-2
pipeline_tag: text-to-video
tags:
- video-generation
- audio-generation
- text-to-video
- image-to-video
- mixture-of-experts
---

# MAGI-2

MAGI-2 is an audio-video generation model with 482B parameters, about 27B of them active per token. It generates a
video together with its sound in one pass: from a text prompt (T2V), from a prompt plus a first-frame image (I2V), or
from a prompt plus reference images, videos and audio (R2V). This repository holds the weights of its diffusion
transformer; the inference code is at [SandAI-org/MAGI-2](https://github.com/SandAI-org/MAGI-2).

## Model

| | |
| --- | --- |
| Parameters | 482B in total, about 27B active per token |
| Architecture | 40 layers with a hidden size of 6144. Layers 2 to 37 are mixture-of-experts layers with 256 experts per head, 8 of them active per token; the first two and the last two layers are dense. Video, audio and text tokens share one sequence, placed on a common time axis. |
| Output | 540p or 720p, at 25 or 12.5 fps, with stereo 44.1 kHz audio, generated directly at that size |
| Sampling | 16 denoising steps, without classifier-free guidance |
| Precision | bf16 |

## Files

| File | Contents |
| --- | --- |
| `model-000NN-of-00041.safetensors`, `model.safetensors.index.json` | The transformer, about 965 GB in bf16 |
| `audio_latent_stats.safetensors` | The statistics MAGI-2 normalizes its audio latents with |

## Components

MAGI-2 runs with a text encoder, a video VAE, an audio VAE and its own video decoder. Each comes from its own
repository:

| Component | Repository | Size |
| --- | --- | --- |
| Diffusion transformer | this repository | 965 GB |
| Video decoder, used by default | [sand-ai/MAGI-2-TurboVAED](https://huggingface.co/sand-ai/MAGI-2-TurboVAED) | 0.4 GB |
| Text encoder | [Qwen/Qwen3.5-27B](https://huggingface.co/Qwen/Qwen3.5-27B) | 56 GB |
| Video VAE, encodes the first frame and the references | [Wan-AI/Wan2.2-TI2V-5B](https://huggingface.co/Wan-AI/Wan2.2-TI2V-5B), `Wan2.2_VAE.pth` | 2.8 GB |
| Audio VAE | [earlab/EAR_VAE](https://huggingface.co/earlab/EAR_VAE), `ear_vae_44k.pyt` | 0.6 GB |

To get everything into `ckpt/` of the code repository:

```bash
pip install huggingface_hub
hf download sand-ai/MAGI-2 --local-dir ckpt/base
hf download sand-ai/MAGI-2-TurboVAED --local-dir ckpt/turbo_vae
hf download Qwen/Qwen3.5-27B --local-dir ckpt/text_encoder
hf download Wan-AI/Wan2.2-TI2V-5B Wan2.2_VAE.pth --local-dir ckpt/vae
hf download earlab/EAR_VAE pretrained_weight/ear_vae_44k.pyt --local-dir ckpt/ear_vae
```

## Running

Inference needs 8 GPUs with about 240 GB of memory each: every GPU holds about 146 GB of the transformer in bf16, and
the peak is about 195 GB. GPUs with 80 GB or 141 GB cannot hold the weights. Setup, the Docker image, every option and
the memory figures are in the [code repository](https://github.com/SandAI-org/MAGI-2). For example, image-to-video:

```bash
torchrun --nproc_per_node=8 inference/pipeline/entry.py \
    --image assets/sample_000.jpeg --prompt-file assets/sample_000.txt --output output/
```

### Inference with vLLM-Omni

[vLLM-Omni](https://github.com/vllm-project/vllm-omni) supports multi-GPU online serving and offline inference for MAGI-2, including FP8/NVFP4 quantization with layerwise offload for 80 GB+ GPUs.

For NVIDIA GPUs, pull the pre-built Docker image:

```bash
docker pull vllm/vllm-omni:magi-2
```

See the [MAGI-2 vLLM Recipe](https://recipes.vllm.ai/sand-ai/MAGI-2) for launch commands across NVIDIA, AMD ROCm, Ascend NPU, Intel GPU, and Moore Threads, request examples, and benchmarks.

### Inference with SGLang

[SGLang Diffusion](https://github.com/sgl-project/sglang) supports multi-GPU inference for MAGI-2.

For NVIDIA GPUs, pull the pre-built Docker image:

```bash
docker pull lmsysorg/sglang:dev-magi2
```

See the [MAGI-2 Cookbook](https://docs.sglang.io/cookbook/diffusion/SandAI/MAGI-2) for inference examples, AMD ROCm setup, and benchmarks.

## License

The MAGI-2 weights are released under the [MAGI Model Community License Agreement v1.0](LICENSE).
Read it in full before you use them; in short:

- **Non-commercial use is free:** personal learning and creative work, non-profit teaching, academic research and
  non-profit open-source projects may download, run, modify and share MAGI-2 and what it generates.
- **Commercial use needs a separate written license,** whatever the scale. That includes any use by a for-profit
  organization, internal evaluation included, and offering MAGI-2 to others as a hosted service. Write to
  [opensource@sand.ai](mailto:opensource@sand.ai).
- **No training of other models:** MAGI-2 and its outputs may not be used to train, fine-tune or distill other models
  without our written permission. Fine-tunes, LoRAs, quantizations and other derivatives of MAGI-2 itself are allowed
  for non-commercial purposes.
- **Redistribution** must keep [LICENSE](LICENSE) and [NOTICE](NOTICE), mark modified files, and name a derivative
  model as based on MAGI. Recipients must be bound by the same restrictions.
- **Acceptable use:** every use is subject to the Acceptable Use Policy in Annex 1 of the license.

The text encoder, Wan2.2 VAE and εar-VAE weights are not part of this repository and are under their authors' licenses.
