---
license: other
license_name: model-license
license_link: https://github.com/modelscope/FunASR/blob/main/MODEL_LICENSE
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

[Try it in your browser](https://huggingface.co/spaces/FunAudioLLM/SenseVoice) · [SenseVoice on GitHub](https://github.com/QwenAudio/SenseVoice) · [Local HTTP server](https://github.com/QwenAudio/SenseVoice/blob/main/README.md#deployment-with-fastapi) · [Fine-tuning](https://github.com/QwenAudio/SenseVoice/blob/main/README.md#finetune)

Transcribe a recording and inspect its language, emotion and sound event tags. This checkpoint supports five languages. Select a sample to listen before downloading the weights.

[English (`en`)](https://huggingface.co/FunAudioLLM/SenseVoiceSmall/blob/main/example/en.mp3) · [Mandarin (`zh`)](https://huggingface.co/FunAudioLLM/SenseVoiceSmall/blob/main/example/zh.mp3) · [Cantonese (`yue`)](https://huggingface.co/FunAudioLLM/SenseVoiceSmall/blob/main/example/yue.mp3) · [Japanese (`ja`)](https://huggingface.co/FunAudioLLM/SenseVoiceSmall/blob/main/example/ja.mp3) · [Korean (`ko`)](https://huggingface.co/FunAudioLLM/SenseVoiceSmall/blob/main/example/ko.mp3)

## Transcribe a short clip on CPU

In a Python 3.12 environment, install [FunASR](https://github.com/modelscope/FunASR) and PyTorch. The first run downloads about 940 MB from Hugging Face. The example uses the bundled English recording and needs no repository checkout.

```shell
python -m pip install "funasr==1.4.29" torch torchaudio "numpy<2"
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
result = model.generate(
    input=audio,
    language="auto",
    use_itn=True,
)[0]
print(result["text"])
print(rich_transcription_postprocess(result["text"]))
```

For this clip, the raw result starts with `<|en|>`. The second print shows the transcript beginning with “The tribal chieftain”. To try your own short recording, set `audio = "speech.wav"`. To switch samples, replace `en.mp3` with another filename such as `ko.mp3`.

For a standalone CPU binary, [transcribe six seconds and save an SRT file](https://huggingface.co/FunAudioLLM/SenseVoiceSmall-GGUF) or [check platform downloads](https://www.funasr.com/en/deploy/llama-cpp.html). For microphone input, [build the live caption server](https://github.com/QwenAudio/SenseVoice/tree/main/runtime/llama.cpp/sensevoice-server#try-live-captions-on-cpu). The guide also includes a file test without a microphone.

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

## Local speech recognition with Pipecat

Run the short CPU example first to cache the model. In the same environment, install the [Pipecat FunASR service](https://docs.pipecat.ai/api-reference/server/services/stt/funasr). Save the Python block below as a script to check your setup without a microphone.

```shell
python -m pip install "pipecat-ai[funasr]==1.18.0" "funasr==1.4.29"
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

The [SenseVoice repository](https://github.com/QwenAudio/SenseVoice) contains `model.py`, `webui.py`, `api.py` and `finetune.sh`. Clone it and run the following commands from its root if you want to use these tools.

```shell
git clone https://github.com/QwenAudio/SenseVoice.git
cd SenseVoice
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
