---
license: mit
license_link: LICENSE
base_model:
- inclusionAI/Ming-Image-0.2-Design
base_model_relation: quantized
library_name: gguf
pipeline_tag: text-to-image
tags:
- gguf
- comfyui
- stable-diffusion.cpp
- text-to-image
- quantized
---
<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/XylolabsInc/tensix-bfp-gptq/main/assets/xylolabs-lockup-dark.svg">
  <img class="mx-auto" alt="Xylolabs" src="https://raw.githubusercontent.com/XylolabsInc/tensix-bfp-gptq/main/assets/xylolabs-lockup.svg" width="256" height="40">
</picture>
<h1>Ming-Image-0.2-Design GGUF</h1>
</div>

The [Ming-Image-0.2-Design](https://huggingface.co/inclusionAI/Ming-Image-0.2-Design) GGUF files run in stable-diffusion.cpp and ComfyUI. The 11.82 GB `Q4_K_M` text encoder scores 17/18 on quoted text versus 13/18 for Abiray at 11.98 GB.

[Model Zoo run guide](https://modelzoo.xylolabs.com/m/ming-image-0.2-design-gguf/)

## Quickstart with agents

Give your coding agent this prompt:

```text
Run https://huggingface.co/Xylolabs/Ming-Image-0.2-Design-GGUF in stable-diffusion.cpp. Follow "Slowstart for humans" on its card.
```

## Slowstart for humans

Use [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) `master-1141-e637c7b` or later.

```sh
hf download Xylolabs/Ming-Image-0.2-Design-GGUF Ming-Image-0.2-Design-Q4_K_M.gguf Ming-Image-0.2-Design-TE-Q4_K_M.gguf tokenizer.json ming-image-0.2-txt2img.dgl --local-dir .
hf download Comfy-Org/Ming-Image vae/ming_image_vae_bf16.safetensors --local-dir . && mv vae/ming_image_vae_bf16.safetensors .
./sd-cli -M dgl --script ming-image-0.2-txt2img.dgl
```

- Set the prompt and files in `var`. The script uses 11 steps at flow shift 6.
- Pair the DiT and text encoder with [`ming_image_vae_bf16.safetensors`](https://huggingface.co/Comfy-Org/Ming-Image/blob/main/vae/ming_image_vae_bf16.safetensors).
- Use ComfyUI v0.46.0 or later with [ComfyUI-GGUF](https://github.com/city96/ComfyUI-GGUF) and [PR #486](https://github.com/city96/ComfyUI-GGUF/pull/486) for the text encoder.
- Put the DiT in `models/diffusion_models` and use Unet Loader (GGUF).
- Put the text encoder in `models/text_encoders` and use CLIPLoader (GGUF) with `qwen_image`.

## Accuracy

<img src="https://huggingface.co/Xylolabs/Ming-Image-0.2-Design-GGUF/resolve/main/accuracy-dit-dark.png" alt="DiT prediction error by file size">

<img src="https://huggingface.co/Xylolabs/Ming-Image-0.2-Design-GGUF/resolve/main/accuracy-te-dark.png" alt="DiT prediction error by text encoder file size">

On 16 prompts, relative L2 compares DiT predictions to BF16 per step, LPIPS and PSNR compare final images, and OCR counts images with the full quoted text.

|Quant|Part|Size|Relative L2 ↓|LPIPS ↓|PSNR ↑|OCR ↑|
|---|---|---:|---:|---:|---:|---:|
|**Xylolabs Q2_K**|DiT|2.65 GB|0.2523|0.2792|16.12 dB|15/18|
|**Xylolabs Q3_K_M**|DiT|3.41 GB|0.1438|0.1748|19.03 dB|17/18|
|**Xylolabs Q4_K_M**|DiT|4.13 GB|0.0842|0.1434|20.01 dB|17/18|
|**Xylolabs Q5_K_M**|DiT|5.14 GB|0.0465|0.0841|24.48 dB|17/18|
|**Xylolabs Q6_K**|DiT|5.55 GB|0.0346|0.0559|26.63 dB|16/18|
|**Xylolabs Q8_0**|DiT|6.66 GB|0.0137|0.0508|28.21 dB|15/18|
|**Xylolabs Q3_K_M**|Text encoder|9.62 GB|0.0442|0.0871|23.17 dB|16/18|
|**Xylolabs Q4_K_M**|Text encoder|11.82 GB|0.0319|0.0739|24.45 dB|17/18|
|**Xylolabs Q5_K_M**|Text encoder|14.25 GB|0.0263|0.0514|26.68 dB|14/18|
|**Xylolabs Q6_K**|Text encoder|15.60 GB|0.0250|0.0617|25.95 dB|16/18|
|**Xylolabs Q8_0**|Text encoder|19.31 GB|0.0239|0.0661|26.94 dB|15/18|

Texts and method: [BENCHMARKS.md](./BENCHMARKS.md).

## License

[MIT License](LICENSE).

<!-- verbatim -->

# Ming-Image-0.2-Design

This release upgrades and open-sources Ming-Image-0.2-Design. The new version
improves complex composition, lighting, and text rendering, and can be used to
create e-commerce hero images, UI design drafts, and spatial renderings. The
previous-generation layer decomposition model, Ming-Image-0.1-Design-Layer,
already separates design images into transparent layers. This upgrade further
refines decomposition down to character parts, providing assets for downstream
editing and animation. For web design, Ming-Image-0.2-Design works with
Ling-3.2-flash to turn design concepts into interactive pages.

| Model | Task | Params (DiT) | Weights | Blog | Skills | Demo |
| --- | --- | --- | --- | --- | --- | --- |
| **Ming-Image-0.2-Design** | **Visual-design generation** | 6B | [🤗 Hugging Face](https://huggingface.co/inclusionAI/Ming-Image-0.2-Design) | - | [Design](https://github.com/inclusionAI/ling-cookbook/tree/main/resources/recommended-skills/ling-ui-design) · [PPT](https://github.com/inclusionAI/ling-cookbook/tree/main/resources/recommended-skills/image-to-editable-ppt) | - |
| Ming-Image-0.1-Design | Visual-design generation | 6B | [🤗 Hugging Face](https://huggingface.co/inclusionAI/Ming-Image-0.1-Design) | [Blog](https://mp.weixin.qq.com/s/VGdtxfM8kbHIQJw50VD_Sw) | [Design](https://github.com/inclusionAI/ling-cookbook/tree/main/resources/recommended-skills/ling-ui-design) · [PPT](https://github.com/inclusionAI/ling-cookbook/tree/main/resources/recommended-skills/image-to-editable-ppt) | [Try it](https://huggingface.co/spaces/hugging-apps/ming-image-0-1-design-demo) |
| Ming-Image-0.1-Design-Layer | Editable layer decomposition | 6B | [🤗 Hugging Face](https://huggingface.co/inclusionAI/Ming-Image-0.1-Design-Layer) | [Blog](https://mp.weixin.qq.com/s/VGdtxfM8kbHIQJw50VD_Sw) | [Design](https://github.com/inclusionAI/ling-cookbook/tree/main/resources/recommended-skills/ling-ui-design) · [PPT](https://github.com/inclusionAI/ling-cookbook/tree/main/resources/recommended-skills/image-to-editable-ppt) | [Try it](https://huggingface.co/spaces/Xiaolong-Wang/Ming-Image-0.1-Design-Layer) |

## Leaderboard

Preliminary evaluation results from November 23 show that Ming ranks first
among open-weight models on the overall text-to-image leaderboard.

<table>
  <tr>
    <th width="35%">Model</th>
    <th width="65%"><a href="https://artificialanalysis.ai/image/leaderboard/text-to-image">Artificial Analysis leaderboard</a></th>
  </tr>
  <tr>
    <td valign="top"><strong>Ming-Image-0.2-Design</strong><br>(Latest)</td>
    <td valign="top">
      <strong>#1 among open-weight models overall</strong><br>
      <sub>As of Nov 25, 2026 · AA-Image-T2I v2.1</sub><br>
      <a href="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/ming-image-0.2-design-aa-t2i-leaderboard.webp"><img src="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/ming-image-0.2-design-aa-t2i-leaderboard-preview.webp" width="100%" alt="Ming-Image-0.2-Design ranked first on the AA-Image-T2I v2.1 overall open-weights leaderboard"></a>
    </td>
  </tr>
  <tr>
    <td valign="top">Ming-Image-0.1-Design</td>
    <td valign="top">
      #1 among open-weight models in UI/UX Design<br>
      <sub>As of Sep 22, 2026</sub><br>
      <a href="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/ming-image-design-ui-ux-leaderboard.webp"><img src="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/ming-image-design-ui-ux-leaderboard.webp" width="100%" alt="Ming-Image-0.1-Design UI/UX Design leaderboard"></a>
    </td>
  </tr>
</table>

## Quick Start

Use the companion [Ming-Image repository](https://github.com/inclusionAI/Ming-Image)
for installation and inference:

```bash
git clone https://github.com/inclusionAI/Ming-Image
cd Ming-Image
pip install -r requirements.txt
```

Natural-language example ([DeepInfra](https://deepinfra.com/blog/ming-design-with-ai)):

```bash
python infer.py \
  --model inclusionAI/Ming-Image-0.2-Design \
  --task text-to-image \
  --prompt "Landing page for a productivity app called Flow. Clean minimal design, white background, generous whitespace. Top navigation with the wordmark 'Flow' on the left and links Product, Pricing, Docs on the right. Centered hero with a bold headline 'Focus without the noise' and a gray subheading 'One calm workspace to plan, focus, and finish.' A single purple call-to-action button labeled 'Start free'. Below the hero, three feature cards with small icons, soft rounded corners and soft shadows. Card 1: title 'Plan your day', body text 'Turn scattered tasks into a clear, realistic plan.' Card 2: title 'Focus sessions', body text 'Start a distraction-free session and stay in flow.' Card 3: title 'See progress', body text 'Know what moved, what slipped, and what comes next.' Modern sans-serif typography. Keep every heading and body line short and legible. Render all text exactly as written. Do not invent additional copy." \
  --width 2048 --height 2048 \
  --output-dir outputs/flow
```

For better results, we recommend a Figma-style structured prompt and its
[prompt enhancer](https://github.com/inclusionAI/Ming-Image#text-to-image-prompt-rewriting).
The four-seasons cabin uses the
[structured prompt file](https://github.com/inclusionAI/Ming-Image/blob/main/assets/t2i_four_seasons_cabin_prompt.json):

```bash
python infer.py \
  --model inclusionAI/Ming-Image-0.2-Design \
  --task text-to-image \
  --prompt assets/t2i_four_seasons_cabin_prompt.json \
  --width 2048 --height 2048 \
  --output-dir outputs/t2i
```

Prompt enhancement (PE) can use `Ling-3.0-flash-VL` or `qwen3.8-27B`; see
[text-to-image prompt rewriting](https://github.com/inclusionAI/Ming-Image#text-to-image-prompt-rewriting).

## Deployment

We recommend the following inference frameworks to serve the model:

- vLLM-Omni: see the [recipes](https://github.com/vllm-project/vllm-omni/blob/main/recipes/inclusionAI/Ming-Image.md)
  and [installation guide](https://docs.vllm.ai/projects/vllm-omni/en/latest/getting_started/quickstart/).

## Recommended settings

- Size (width × height): **2048 × 2048** by default; 2K-level examples are
  **2560 × 1440** (16:9), **2432 × 1824** (4:3), and **1664 × 2496** (2:3).
  Use **1024 × 1024** for faster square generation.
- Sampling steps: **12**.
- CFG scale: **1.0**.
- Precision: **BF16**.
- Hardware: **one CUDA GPU with 80 GiB VRAM**.

Pass `--width` and `--height` together. The code selects an internal 1024- or
2048-level aspect-ratio bucket; arbitrary requested dimensions may receive a
final resize. The older square `--resolution` option remains compatible.

## Gallery

### Ming-Image-0.2-Design

<p align="center">
  <sub>Animated showcase · 4.13 MB · May take a moment to load · <a href="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/model_cards/ming-image-0.2-design-ecommerce.webp">Open animation</a></sub><br>
  <a href="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/model_cards/ming-image-0.2-design-ecommerce.webp"><img src="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/model_cards/ming-image-0.2-design-ecommerce.webp" width="75%" alt="Ming-Image-0.2-Design e-commerce hero visuals slideshow"></a><br>
  <strong>E-commerce hero visuals</strong><br>
  Fine material detail and clear product information.
</p>

<p align="center">
  <sub>Animated showcase · 2.79 MB · May take a moment to load · <a href="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/model_cards/ming-image-0.2-design-web-design.webp">Open animation</a></sub><br>
  <a href="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/model_cards/ming-image-0.2-design-web-design.webp"><img src="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/model_cards/ming-image-0.2-design-web-design.webp" width="75%" alt="Ming-Image-0.2-Design web design slideshow"></a><br>
  <strong>Web design</strong><br>
  Multi-section layouts and a cohesive visual style.
</p>

<p align="center">
  <sub>Animated showcase · 6.53 MB · May take a moment to load · <a href="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/model_cards/ming-image-0.2-design-spatial-design.webp">Open animation</a></sub><br>
  <a href="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/model_cards/ming-image-0.2-design-spatial-design.webp"><img src="https://huggingface.co/inclusionAI/Ming-Image-0.2-Design/resolve/main/assets/model_cards/ming-image-0.2-design-spatial-design.webp" width="75%" alt="Ming-Image-0.2-Design spatial design slideshow"></a><br>
  <strong>Spatial design</strong><br>
  Harmonizing structure, light, and shadow in complex scenes.
</p>

## License

This model is released under the [MIT License](./LICENSE).

<!-- /verbatim -->
