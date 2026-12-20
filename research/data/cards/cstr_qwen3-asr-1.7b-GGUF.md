---
license: apache-2.0
language:
- en
- zh
- ja
- ko
- de
- fr
- es
- pt
- ru
- it
tags:
- asr
- speech-recognition
- gguf
- qwen3
base_model: Qwen/Qwen3-ASR-1.7B
pipeline_tag: automatic-speech-recognition
---

# Qwen3-ASR-1.7B — GGUF

GGUF quantizations of [Qwen/Qwen3-ASR-1.7B](https://huggingface.co/Qwen/Qwen3-ASR-1.7B) for use with [CrispASR](https://github.com/CrispStrobe/CrispASR).

Qwen3-ASR-1.7B is a multilingual speech recognition model supporting 30 languages + 22 Chinese dialects, with support for speech, singing voice, and songs with background music. Audio inputs up to 5 minutes.

## Files

| File | Quant | Size | Notes |
|------|-------|------|-------|
| `qwen3-asr-1.7b-q4_k.gguf` | Q4_K | ~1.6 GB | Recommended for most use cases (see the 2026-12-08 note) |
| `qwen3-asr-1.7b-q4_k-imatrix.gguf` | Q4_K + imatrix | ~1.6 GB | Slightly lower mean error than the plain Q4_K (see the 2026-12-10 note) |
| `qwen3-asr-1.7b-ml10.imatrix.gguf` | importance matrix | 1.6 MB | For re-quantizing other sizes |
| `qwen3-asr-1.7b-q8_0.gguf` | Q8_0 | ~2.5 GB | Higher quality, more memory |
| `qwen3-asr-1.7b-f16.gguf` | F16 | ~4.7 GB | Full precision (needs ~5 GB RAM) |

### 2026-12-08 — Q4_K re-quantized (more precision on sensitive tensors)

`qwen3-asr-1.7b-q4_k.gguf` was replaced by a re-quantization of the same F16 with CrispASR's new Qwen3-ASR recipe: the LLM `attn_v` and `ffn_down` matrices at Q6_K instead of Q4_K, and the audio encoder's input and output projections (`audio.conv_out`, `proj1`, `proj2`) at F16. Everything else is unchanged. The file grows to 1607 MB (sha256 `c63ddb13133829495c8317f5135b2b3a81dd5e4c5f9e3691f5e18c1b87ed8626`).

Why: the 4-bit LLM weights cost noticeable accuracy against the F16 on the same clips, and in other Qwen3-ASR models they made the file return empty transcripts with the model's own language detection.

Measured on 42 clips (FLEURS test, first 4 files in each of 10 languages, `jfk.wav`, and a 3-minute English recording), CER for zh/yue/ja and WER otherwise, language auto-detected:

| | F16 | previous Q4_K | current Q4_K |
|---|---|---|---|
| mean error, 41 short clips | 0.080 | 0.103 | 0.091 |
| 3-minute recording | 0.202 | 0.177 | 0.160 |
| empty transcripts | 0 | 0 | 0 |

It passed CrispASR's re-quantization gate against the F16: no empty output, mean within 0.02, every language the model handles within 0.10, long-form within 0.05. Run: CrispASR heavy-cpu [48053581417](https://github.com/CrispStrobe/CrispASR/actions/runs/48053581417). The previous Q4_K is still available at revision `674df5d4`.

### 2026-12-10 — Q4_K with a 10-language importance matrix

`qwen3-asr-1.7b-q4_k-imatrix.gguf` is the same recipe as `q4_k.gguf` (LLM `attn_v`/`ffn_down` Q6_K, audio front F16), quantized with an importance matrix collected on the F16 from [`cstr/crispasr-imatrix-calib`](https://huggingface.co/datasets/cstr/crispasr-imatrix-calib) `ml10/` (12 CC0 Common Voice 17 dev clips each in Mandarin, Cantonese, Japanese, Korean, French, Spanish, Russian, Arabic, English and German; none of them in the FLEURS test clips below). sha256 `361c9881dd8eaead03b4560798f91f69b3500694350a0f2ee6283026d21fb2a0`; the matrix is `qwen3-asr-1.7b-ml10.imatrix.gguf`.

Same 42 clips and scoring as the 2026-12-08 note:

| | F16 | Q4_K | Q4_K + imatrix |
|---|---|---|---|
| mean error, 41 short clips | 0.080 | 0.0915 | **0.0889** |
| Korean (4 clips) | 0.238 | 0.273 | 0.304 |
| Cantonese (4 clips) | 0.144 | 0.162 | 0.153 |
| 3-minute recording | 0.202 | 0.160 | 0.165 |
| empty transcripts | 0 | 0 | 0 |

It passes CrispASR's re-quantization gate against the F16. The gain over the plain Q4_K is small and not uniform (Korean is worse), so the plain Q4_K stays the default. Run: CrispASR heavy-cpu [48611592083](https://github.com/CrispStrobe/CrispASR/actions/runs/48611592083).

### 2026-07 rebake — audio tower now Q8_0 (fixes empty / repeated transcripts)

`qwen3-asr-1.7b-q4_k.gguf` was re-baked with the 24-layer **audio encoder kept
at Q8_0** (previously Q4_K like the LLM body; ~0.15 GB larger). The earlier
Q4_K export could emit an **empty transcript** (or, on longer audio, a repeated
phrase) while still reporting success
([CrispASR #240](https://github.com/CrispStrobe/CrispASR/issues/240)) — the same
sub-8-bit encoder drift diagnosed in
[#218](https://github.com/CrispStrobe/CrispASR/issues/218). Encoder-output
cosine vs the F16 reference (jfk): **0.9632 → 0.9989** min, **0.9913 → 0.9998**
mean — i.e. the tower is back to near-lossless and decode no longer degenerates.
The Q8_0 and F16 files were never affected.

## Usage with CrispASR

```bash
# Auto-download and transcribe (Q4_K)
crispasr -m qwen3-1.7b -f audio.wav

# Or specify the model path directly
crispasr -m qwen3-asr-1.7b-q4_k.gguf -f audio.wav --backend qwen3

# With language hint
crispasr -m qwen3-1.7b -f audio.wav -l ja

# Translation mode
crispasr -m qwen3-1.7b -f audio.wav --translate --target-lang en
```

## Performance

On JFK speech sample (11s, English):
- Q4_K: 0.2x realtime on CPU (4 threads)
- Perfect transcription accuracy

## Conversion

Converted from the **non-HF** variant (`Qwen/Qwen3-ASR-1.7B`, not the `-hf` variant):

```bash
python models/convert-qwen3-asr-to-gguf.py \
    --input Qwen/Qwen3-ASR-1.7B \
    --output qwen3-asr-1.7b-f16.gguf
crispasr-quantize qwen3-asr-1.7b-f16.gguf qwen3-asr-1.7b-q4_k.gguf q4_k
```

> **Note:** The converter also supports the `-hf` variant (`Qwen/Qwen3-ASR-1.7B-hf`) which uses a different tensor naming convention. Both produce identical results.

## Architecture

- Audio encoder: 24-layer Whisper-style encoder (d=1024, 16 heads, GELU)
- Projector: 2-layer MLP (1024 → GELU → 2048)
- LLM decoder: 28-layer Qwen3 (d=2048, 16Q/8KV heads, head_dim=128, SwiGLU)
- Vocab: 151,936 tokens (GPT-2 BPE)
- RoPE theta: 1,000,000

## License

Apache 2.0

## Provenance and EU AI Act Art. 53 note

- **Upstream model:** [Qwen/Qwen3-ASR-1.7B](https://huggingface.co/Qwen/Qwen3-ASR-1.7B) — published by `Qwen`.
- **Upstream licence:** `apache-2.0`. This repository redistributes under the same terms; it grants no rights the upstream licence does not.
- **What was done here:** format conversion and/or quantisation only (GGUF). No training, no fine-tuning, no merging, no distillation, no change to architecture, vocabulary or capability. Only the numeric representation of the upstream weights differs.
- **Training data:** documented — where it is documented at all — by the upstream provider; see the upstream model card. No training data was used, added or selected by this repository.
- **Provider status:** under Regulation (EU) 2024/1689 the upstream authors remain the provider of this model. Converting the serialisation format does not make this repository the provider of a new general-purpose AI model, and no such claim is made. Questions about training content, copyright policy or model capability belong upstream.
