---
license: other
license_name: funasr-model-license-v1.1
license_link: https://github.com/QwenAudio/SenseVoice/blob/995f3f014d60436dd3f0272b1cad4daa6a46d35c/MODEL_LICENSE.md
language:
- zh
- en
- ja
- ko
- yue
- multilingual
library_name: funasr
pipeline_tag: automatic-speech-recognition
tags:
- speech-recognition
- asr
- emotion-recognition
- audio-event-detection
- multilingual
- non-autoregressive
- whisper-alternative
- real-time
- voice-ai
---
([简体中文](./README_zh.md)|English|[日本語](./README_ja.md))

# SenseVoiceSmall

**Commercial use is permitted** under the [FunASR Model License v1.1 and SenseVoiceSmall clarification](https://github.com/QwenAudio/SenseVoice/blob/995f3f014d60436dd3f0272b1cad4daa6a46d35c/MODEL_LICENSE.md). You may run the model on devices or servers, redistribute original or converted weights and keep fine-tuned weights private. Credit the source and authors and retain the SenseVoiceSmall name.

[Edit saved captions on a 9-second video](https://www.funasr.com/tools/sensevoice/?demo=video) · [Edit a stereo transcript with left and right labels](https://www.funasr.com/tools/sensevoice/?demo=stereo) · Both previews use saved captions. No model download.

**[Caption audio and video in your browser](https://www.funasr.com/tools/sensevoice/)** · [Hugging Face mirror](https://funaudiollm-sensevoice-web.static.hf.space/) · Try the sample or drop a clip (up to 5 minutes and 32 MB). Correct the text and save TXT, SRT or WebVTT. Files stay on your device. The first transcription downloads about 256 MB. [Formats and self-hosting](https://github.com/QwenAudio/SenseVoice/blob/main/web/README.md).

[**Can you hear the place name?**](https://www.funasr.com/en/blog/speech-30-days/day-01.html) Listen to six seconds of Mandarin and check the browser transcript. [Run the same clip in Colab](https://colab.research.google.com/github/QwenAudio/SenseVoice/blob/main/examples/first_transcript.ipynb) or [view the notebook](https://github.com/QwenAudio/SenseVoice/blob/main/examples/first_transcript.ipynb) to explore the raw tags and download the text.

[Watch the 24-second offline demo](https://www.funasr.com/downloads/sensevoice/1a8d6c268544/transcribe-and-save.mp4) · [Download the ZIP (245 MB)](https://www.funasr.com/en/docs/sensevoice-offline.html)

Extract the entire ZIP and open `index.html` in desktop Chrome. You can disconnect before the first transcription. The demo shows how to save the result as SRT and reopen it for editing.

[Try SenseVoice on CPU](https://huggingface.co/spaces/FunAudioLLM/SenseVoice) · [SenseVoice on GitHub](https://github.com/QwenAudio/SenseVoice) · [Local HTTP server](https://github.com/QwenAudio/SenseVoice/blob/main/README.md#deployment-with-fastapi) · [Fine-tuning](https://github.com/QwenAudio/SenseVoice/blob/main/README.md#finetune)

Transcribe a recording and inspect its language, emotion and sound event tags. This checkpoint supports five languages. Select a sample to listen before downloading the weights.

[English (`en`)](https://huggingface.co/FunAudioLLM/SenseVoiceSmall/blob/main/example/en.mp3) · [Mandarin (`zh`)](https://huggingface.co/FunAudioLLM/SenseVoiceSmall/blob/main/example/zh.mp3) · [Cantonese (`yue`)](https://huggingface.co/FunAudioLLM/SenseVoiceSmall/blob/main/example/yue.mp3) · [Japanese (`ja`)](https://huggingface.co/FunAudioLLM/SenseVoiceSmall/blob/main/example/ja.mp3) · [Korean (`ko`)](https://huggingface.co/FunAudioLLM/SenseVoiceSmall/blob/main/example/ko.mp3)

[**Same words, different tone**](https://huggingface.co/spaces/FunAudioLLM/SenseVoice?demo=emotion) · Listen to two readings of one sentence. Which sounds happier? Select **Compare both on CPU** to see both transcripts and predicted emotion tags. The demo uses two built-in clips.

Select `en.mp3` in the demo and click **Recognize on CPU**. This works for clips up to 30 seconds without GPU quota. The Space processes uploaded audio on its servers. For private recordings, use the local example below.

## Transcribe a short clip on CPU

Keep your existing [FunASR](https://github.com/modelscope/FunASR) and PyTorch environment if the example runs. For a new Python 3.12 environment, install matching PyTorch and TorchAudio builds for your device. The first run downloads about 940 MB from Hugging Face. The example uses the bundled English recording and needs no repository checkout.

```shell
python -m pip install funasr torch torchaudio
```

```python
from funasr import AutoModel
from funasr.utils.postprocess_utils import rich_transcription_postprocess

model = AutoModel(
    model="FunAudioLLM/SenseVoiceSmall",
    hub="hf",
    device="cpu",
    disable_update=True,
)
audio = f"{model.model_path}/example/en.mp3"
language = "en"
result = model.generate(
    input=audio,
    language=language,
    use_itn=True,
)[0]
print(result["text"])
print(rich_transcription_postprocess(result["text"]))
```

The demo selects `language="en"` for this clip. The raw result starts with `<|en|>` and the formatted text begins with “The tribal chieftain”. To try Korean, switch to `ko.mp3` and set `language="ko"`. For your own recording, set `audio = "speech.wav"`. Use `language="auto"` if you don’t know the language.

To compare with Day 1, save the lesson recording as `day-01.wav` in your working directory. Replace the two lines before `model.generate` with `audio = "day-01.wav"` and `language = "auto"`. Look for `滨海新区` (Binhai New Area) in the formatted text. Punctuation may differ.

**Run offline.** With the packages installed, run `hf download FunAudioLLM/SenseVoiceSmall --local-dir sv-model` once while online. You can then disconnect and run `python sv-model/demo.py` to transcribe the English sample. For your own short clip, set `model="./sv-model"` in the example above. For recordings over 30 seconds, use the VAD example below with the same model path and point `vad_model` to your downloaded FSMN-VAD folder.

For a standalone CPU binary, [transcribe six seconds and save an SRT file](https://huggingface.co/FunAudioLLM/SenseVoiceSmall-GGUF) or [check platform downloads](https://www.funasr.com/en/deploy/llama-cpp.html). For microphone input, [build the live caption server](https://github.com/QwenAudio/SenseVoice/tree/main/runtime/llama.cpp/sensevoice-server#try-live-captions-on-cpu). The guide also includes a file test without a microphone.

**Prefer a file upload form?** The [n8n transcription guide](https://modelscope.github.io/FunASR/workflows.html#n8n-http-request-node) includes an importable workflow and a 5.5-second Mandarin sample. Run the packaged FunASR server on CPU and use a private, self-hosted n8n instance to download `transcript.txt`. The server's `sensevoice` preset downloads SenseVoiceSmall and FSMN-VAD from ModelScope. The test form has no login. Try the sample before using your own audio and check execution retention.

## Fine-tune SenseVoiceSmall with ms-swift

[Train on CPU in Colab](https://colab.research.google.com/github/QwenAudio/SenseVoice/blob/main/examples/ms_swift/quickstart.ipynb) · [Local CPU or single-GPU guide](https://github.com/QwenAudio/SenseVoice/blob/main/examples/ms_swift/README.md) · [Training options](https://www.funasr.com/en/docs/training.html#sensevoice-ms-swift)

Run all cells to train a LoRA on two of this model's recordings, validate on two others, then reload and download the adapter. The example uses ms-swift's Python API with FunASR's transcription and rich-label losses. Model-generated labels let you test the workflow. Use a separate, human-labeled set to measure accuracy. Keep the original checkpoint for inference.

## Transcribe a NumPy array

Reuse the short-clip model above. If you already have a one-dimensional, normalized float32 waveform, pass it directly with its actual sample rate in Hz. The example reads a recording into memory and averages its channels.

```python
import soundfile as sf

samples, rate = sf.read(audio, dtype="float32", always_2d=True)
waveform = samples.mean(axis=1)
raw = model.generate(input=waveform, fs=rate, language=language, use_itn=True)[0]["text"]
print(raw)
```

For signed 16-bit PCM samples, use `pcm.astype("float32") / 32768.0` before averaging channels. Read the raw `text` field to keep the language, emotion and event tags. If the model returns `<|EMO_UNKNOWN|>`, it has no specific emotion label for that segment. Passing `ban_emo_unk=True` to `generate` suppresses that token. This does not make another label more reliable.

## Label a two-person interview on CPU

[**Try two speakers without installing anything**](https://huggingface.co/spaces/FunAudioLLM/SenseVoice?demo=speakers). Select **Label speakers on CPU** on the English sample, correct the labels and download the SRT. The Space processes uploaded clips of up to 30 seconds on its server. For longer or private recordings, use the local command below.

Check `funasr --help` for `--speakers`. If it's missing, [install FunASR from source](https://www.funasr.com/en/docs/command-line.html#speakers-and-hotwords). Use a local recording or [make the 16-second example with three public Mandarin clips](https://github.com/modelscope/FunASR/discussions/4385).

```bash
funasr interview.wav --device cpu --hub hf --speakers 2 -f srt -o ./hf-subs
```

Open `hf-subs/interview.srt`. On the example, the five cues are labeled 0, 0, 1, 0, 0. FunASR combines SenseVoiceSmall with FSMN-VAD and CAM++. Use `--speakers auto` if you don't know the count. IDs apply to one file only. Check short or overlapping turns by ear.

## Export SRT and WebVTT subtitles

Reuse the short-clip model and audio above. Save the raw result before formatting the text. Choose a folder without an existing `sensevoice.json`.

Each entry in `words` has a matching `[start_ms, end_ms]` pair in `timestamp`. A unit can be a word in English or a character in Chinese. Numbers and punctuation may have their own entries.

```python
import json

result = model.generate(input=audio, language=language, use_itn=True,
                        output_timestamp=True, cache={})[0]
for word, (start_ms, end_ms) in zip(result["words"], result["timestamp"]):
    print(word, start_ms, end_ms)
with open("sensevoice.json", "x", encoding="utf-8") as f:
    json.dump(result, f, ensure_ascii=False)
```

Download [review_transcript.py](https://github.com/QwenAudio/Qwen-Audio-Jev/blob/003daa857f837f81ad7a2bc460f5dd3f0c6c5bbb/examples/review_transcript.py) from Qwen-Audio-Jev into the same folder. Run this with Python 3.10–3.12 and a new `subs` directory. Caption export needs no additional weights.

```shell
python review_transcript.py --transcript sensevoice.json --export-captions subs --include-text
```

Open `subs/captions.srt` or `subs/captions.vtt`. Omit `--include-text` to export just times and cue numbers. [See how the words are grouped or use Jev-Tiny to choose clips to replay](https://github.com/QwenAudio/Qwen-Audio-Jev/blob/main/docs/transcript-review.md#from-sensevoice-to-subtitles).

## Find a phrase by example

Record a phrase once and find it in another speaker’s recording. The [FunASR example](https://github.com/modelscope/FunASR/tree/a0378f999d46222892f57a36878db50d7c5cfee4/examples/training_free_kws) uses this encoder on CPU and exports a WAV clip without fine-tuning.

Run the commands below from the FunASR repository root at the linked revision or later. Use a separate environment with PyTorch and torchaudio. If you already have the model files, skip the download and replace `./sv-model` with their directory.

```shell
python -m pip install -e .
hf download FunAudioLLM/SenseVoiceSmall --local-dir ./sv-model
python examples/training_free_kws/demo.py --model ./sv-model --heldout-demo --export_hits_dir ./kws_hits
```

For “old woman”, the bundled positive recording yields [one clip at 0.72–1.26 s](https://github.com/modelscope/FunASR/blob/a0378f999d46222892f57a36878db50d7c5cfee4/examples/training_free_kws/assets/detected_old_woman_spk5911_0.72s_1.26s.wav). The negative recording yields none. [Try your own WAV files](https://www.funasr.com/en/docs/keyword-spotting.html) and tune the threshold on separate examples before deployment.

## Longer recordings and batches

For recordings over 30 seconds, enable voice activity detection (VAD). This second example downloads FSMN-VAD and splits speech into segments of up to 30 seconds. It sets `language="en"` for the English sample. Use `language="auto"` if the language is unknown. Run it with the sample first, then replace `audio` with your own file path.

```python
from funasr import AutoModel
from funasr.utils.postprocess_utils import rich_transcription_postprocess

model = AutoModel(
    model="FunAudioLLM/SenseVoiceSmall",
    hub="hf",
    device="cpu",
    vad_model="fsmn-vad",
    vad_kwargs={"max_single_segment_time": 30000},
    disable_update=True,
)
audio = f"{model.model_path}/example/en.mp3"
result = model.generate(
    input=audio,
    language="en",
    use_itn=True,
    batch_size_s=60,
)[0]
print(result["text"])
print(rich_transcription_postprocess(result["text"]))
```

For several short clips, reuse the first model and pass a list of paths as `input`. Set `batch_size` to limit the number of clips per batch. Iterate over every result instead of taking only `[0]`. With VAD, `batch_size_s` limits the total duration per batch in seconds. Set `use_itn=False` to turn off inverse text normalization.

## Use SenseVoice in other apps

- [Home Assistant](https://github.com/modelscope/FunASR/blob/main/docs/home_assistant.md) — Select the FunASR backend in the Whisper app or connect a local Wyoming server.
- [Buzz](https://github.com/modelscope/FunASR/blob/main/docs/buzz.md) — Import a video and export SRT or VTT. Leave **Word-level timings** off for this model.
- [OpenClaw](https://github.com/modelscope/FunASR/blob/main/docs/agent_integration.md#openclaw) — Transcribe recorded voice notes on the Gateway host. Keep the CPU server running for frequent messages.

## Local speech recognition with Pipecat

Run the short CPU example first to cache the model. In the same environment, install the [Pipecat FunASR service](https://docs.pipecat.ai/api-reference/server/services/stt/funasr). Save the Python block below as a script to check your setup without a microphone.

```shell
python -m pip install "pipecat-ai[funasr]>=1.18.0"
```

```python
import asyncio
from pathlib import Path

import soundfile as sf
from huggingface_hub import snapshot_download
from pipecat.audio.utils import create_file_resampler
from pipecat.frames.frames import ErrorFrame, TranscriptionFrame
from pipecat.services.funasr.stt import FunASRSTTService


async def main():
    folder = snapshot_download("FunAudioLLM/SenseVoiceSmall", local_files_only=True)
    settings = FunASRSTTService.Settings(model=str(folder), language="en")
    stt = FunASRSTTService(device="cpu", settings=settings)
    audio, rate = sf.read(Path(folder) / "example/en.mp3", dtype="int16")
    pcm = await create_file_resampler().resample(audio.tobytes(), rate, 16000)
    async for frame in stt.run_stt(pcm):
        if isinstance(frame, ErrorFrame):
            raise RuntimeError(frame.error)
        if isinstance(frame, TranscriptionFrame):
            print(frame.text)


asyncio.run(main())
```

The bundled English clip is 48 kHz. A direct `run_stt` call takes 16 kHz mono PCM16 bytes, so the script resamples the decoded samples first. Look for “The tribal chieftain” in the output.

In a [live Pipecat pipeline](https://github.com/pipecat-ai/pipecat/blob/v1.18.0/examples/transcription/transcription-funasr.py), keep the input frames and pipeline at the same rate. For Silero VAD, feed 16 kHz mono audio. Leave `sample_rate` unset on `FunASRSTTService` so it follows the pipeline. In Pipecat 1.18.0, forcing `sample_rate=16000` on a service receiving 48 kHz frames can make speech sound three times slower.

## Use the source repository

The [SenseVoice repository](https://github.com/QwenAudio/SenseVoice) contains `model.py`, `webui.py`, `api.py` and `finetune.sh`. Skip this section for basic transcription. The optional tools have additional requirements, including a NumPy version limit. Install them in a separate environment to preserve your current packages.

```shell
git clone https://github.com/QwenAudio/SenseVoice.git
cd SenseVoice
python3.12 -m venv .venv-sensevoice
. .venv-sensevoice/bin/activate
python -m pip install -r requirements.txt
```

[Direct inference](https://github.com/QwenAudio/SenseVoice/blob/main/README.md#inference-directly) · [WebUI](https://github.com/QwenAudio/SenseVoice/blob/main/README.md#webui) · [ONNX](https://github.com/QwenAudio/SenseVoice/blob/main/demo_onnx.py) · [LibTorch](https://github.com/QwenAudio/SenseVoice/blob/main/demo_libtorch.py) · [Prepare training data](https://github.com/QwenAudio/SenseVoice/blob/main/README.md#data-prepare) · [Example JSONL](https://github.com/QwenAudio/SenseVoice/blob/main/data/train_example.jsonl)

[ModelScope](https://modelscope.cn/models/iic/SenseVoiceSmall) · [ModelScope Studio](https://www.modelscope.cn/studios/iic/SenseVoice) · [GGUF](https://huggingface.co/FunAudioLLM/SenseVoiceSmall-GGUF)

Find the examples again by starring [SenseVoice](https://github.com/QwenAudio/SenseVoice) on GitHub. For related tools, see [FunASR](https://github.com/modelscope/FunASR), [Fun-ASR](https://github.com/QwenAudio/Fun-ASR) and [FunClip](https://github.com/modelscope/FunClip).

<div align="center">
<img src="image/sensevoice2.png" alt="SenseVoice">
</div>

<a name="Highligts"></a>
# Highlights 🎯
**SenseVoice** focuses on high-accuracy multilingual speech recognition, speech emotion recognition, and audio event detection.
- **Speech recognition and language identification.** This release supports Mandarin, Cantonese, English, Japanese and Korean. Results for other SenseVoice variants below describe research models.
- **Rich transcribe:** 
  - Possess excellent emotion recognition capabilities, achieving and surpassing the effectiveness of the current best emotion recognition models on test data.
  - Offer sound event detection capabilities, supporting the detection of various common human-computer interaction events such as bgm, applause, laughter, crying, coughing, and sneezing.
- **Efficient Inference:** The SenseVoice-Small model utilizes a non-autoregressive end-to-end framework, leading to exceptionally low inference latency. It requires only 70ms to process 10 seconds of audio, which is 15 times faster than Whisper-Large.
- **Convenient Finetuning:** Provide convenient finetuning scripts and strategies, allowing users to easily address long-tail sample issues according to their business scenarios.
- **Service Deployment:** Offer service deployment pipeline,  supporting multi-concurrent requests, with client-side languages including Python, C++, HTML, Java, and C#, among others.

<a name="What's News"></a>
# What's New 🔥
- 2024/7: Added Export Features for [ONNX](https://github.com/QwenAudio/SenseVoice/blob/main/demo_onnx.py) and [libtorch](https://github.com/QwenAudio/SenseVoice/blob/main/demo_libtorch.py), as well as Python Version Runtimes: [funasr-onnx-0.4.0](https://pypi.org/project/funasr-onnx/), [funasr-torch-0.1.1](https://pypi.org/project/funasr-torch/)
- 2024/7: The [SenseVoice-Small](https://www.modelscope.cn/models/iic/SenseVoiceSmall) voice understanding model is open-sourced, which offers high-precision multilingual speech recognition, emotion recognition, and audio event detection capabilities for Mandarin, Cantonese, English, Japanese, and Korean and leads to exceptionally low inference latency.  
- 2024/7: The CosyVoice for natural speech generation with multi-language, timbre, and emotion control. CosyVoice excels in multi-lingual voice generation, zero-shot voice generation, cross-lingual voice cloning, and instruction-following capabilities. [CosyVoice repo](https://github.com/QwenAudio/CosyVoice) and [CosyVoice space](https://www.modelscope.cn/studios/iic/CosyVoice-300M).
- 2024/7: [FunASR](https://github.com/modelscope/FunASR) is a fundamental speech recognition toolkit that offers a variety of features, including speech recognition (ASR), Voice Activity Detection (VAD), Punctuation Restoration, Language Models, Speaker Verification, Speaker Diarization and multi-talker ASR.

<a name="Benchmarks"></a>
# Benchmarks 📝

## Multilingual Speech Recognition
We compared the performance of multilingual speech recognition between SenseVoice and Whisper on open-source benchmark datasets, including AISHELL-1, AISHELL-2, Wenetspeech, LibriSpeech, and Common Voice. In terms of Chinese and Cantonese recognition, the SenseVoice-Small model has advantages.

<div align="center">  
<img src="image/asr_results1.png" width="400" /><img src="image/asr_results2.png" width="400" />
</div>

## Speech Emotion Recognition

Due to the current lack of widely-used benchmarks and methods for speech emotion recognition, we conducted evaluations across various metrics on multiple test sets and performed a comprehensive comparison with numerous results from recent benchmarks. The selected test sets encompass data in both Chinese and English, and include multiple styles such as performances, films, and natural conversations. Without finetuning on the target data, SenseVoice was able to achieve and exceed the performance of the current best speech emotion recognition models.

<div align="center">  
<img src="image/ser_table.png" width="1000" />
</div>

Furthermore, we compared multiple open-source speech emotion recognition models on the test sets, and the results indicate that the SenseVoice-Large model achieved the best performance on nearly all datasets, while the SenseVoice-Small model also surpassed other open-source models on the majority of the datasets.

<div align="center">  
<img src="image/ser_figure.png" width="500" />
</div>

## Audio Event Detection

Although trained exclusively on speech data, SenseVoice can still function as a standalone event detection model. We compared its performance on the environmental sound classification ESC-50 dataset against the widely used industry models BEATS and PANN. The SenseVoice model achieved commendable results on these tasks. However, due to limitations in training data and methodology, its event classification performance has some gaps compared to specialized AED models.

<div align="center">  
<img src="image/aed_figure.png" width="500" />
</div>

## Computational  Efficiency

The SenseVoice-Small model deploys a non-autoregressive end-to-end architecture, resulting in extremely low inference latency. With a similar number of parameters to the Whisper-Small model, it infers more than 5 times faster than Whisper-Small and 15 times faster than Whisper-Large. 

<div align="center">  
<img src="image/inference.png" width="1000" />
</div>

## WebUI

From the source checkout, run `python webui.py`.

<div align="center"><img src="image/webui.png" width="700"/> </div>

<a name="Community"></a>
# Community
Report reproducible problems in [SenseVoice issues](https://github.com/QwenAudio/SenseVoice/issues).

You can also scan the following DingTalk group QR code to join the community group for communication and discussion.

|                           FunAudioLLM                            |                          FunASR                          |
|:----------------------------------------------------------------:|:--------------------------------------------------------:|
| <div align="left"><img src="image/dingding_sv.png" width="250"/> | <img src="image/dingding_funasr.png" width="250"/></div> |
