---
language:
  - zh
  - en
  - ja
  - yue
  - multilingual
license: apache-2.0
library_name: funasr
pipeline_tag: automatic-speech-recognition
tags:
  - speech-recognition
  - asr
  - end-to-end
  - multilingual
  - chinese
  - dialects
  - streaming
  - hotwords
  - whisper-alternative
  - vllm
  - real-time
datasets:
  - custom
model-index:
  - name: Fun-ASR-Nano-2512
    results: []
---

<div align="center">

### ⭐ Powered by [FunASR](https://github.com/modelscope/FunASR) — please give us a GitHub Star!

This model is part of the **FunASR** ecosystem — one industrial-grade open-source toolkit for **ASR · VAD · punctuation · speaker diarization · emotion / event · LLM-ASR**. A Star really helps the project (and keeps you updated):

[**🌟 FunASR**](https://github.com/modelscope/FunASR)  ·  [**🌟 SenseVoice**](https://github.com/QwenAudio/SenseVoice)  ·  [**🌟 Fun-ASR**](https://github.com/QwenAudio/Fun-ASR)  ·  [**🌟 FunClip**](https://github.com/modelscope/FunClip)

</div>

> [Run Nano on CPU without Python](https://github.com/QwenAudio/Fun-ASR/tree/main/runtime/llama.cpp#first-cpu-transcript) with the [GGUF files](https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-GGUF). [Deployment guide](https://www.funasr.com/en/blog/funasr-llama-cpp-whisper-cpp-alternative.html)



# Fun-ASR-Nano-2512

「[简体中文](https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-2512/blob/main/README_zh.md)」|「English」

**This checkpoint recognizes Chinese, English and Japanese.** It covers 26 regional Chinese accents and seven dialect groups, including Cantonese. For the full set of 31 languages, including Korean and Greek, load the separate [Fun-ASR-MLT-Nano-2512](https://huggingface.co/FunAudioLLM/Fun-ASR-MLT-Nano-2512) checkpoint.

The language argument guides transcription with the loaded weights. Changing it cannot switch checkpoints. Russian is outside the published language lists for both models.

Play a recording in [English](https://funaudiollm-fun-asr-nano.hf.space/?demo=nano-en), [Mandarin](https://funaudiollm-fun-asr-nano.hf.space/?demo=nano-zh), [Cantonese](https://funaudiollm-fun-asr-nano.hf.space/?demo=nano-yue) or [Japanese](https://funaudiollm-fun-asr-nano.hf.space/?demo=nano-ja). Press **Transcribe** to see the result without uploading a file.

Compare the same English clip with [MLT-Nano](https://funaudiollm-fun-asr-nano.hf.space/?demo=mlt-en) and [SenseVoiceSmall](https://funaudiollm-fun-asr-nano.hf.space/?demo=sensevoice-en).

[Fun-ASR source and examples](https://github.com/QwenAudio/Fun-ASR) · [FunASR documentation](https://www.funasr.com/en/docs/) · [Compare downloads and runtimes](https://huggingface.co/collections/FunAudioLLM/fun-asr-6b300d7f4f5cdcc24f0ede59)

<div align="center">
<img src="images/funasr-v2.png">
</div>

<div align="center">
<h4>
<a href="https://www.funasr.com/en/"> Homepage </a>
｜<a href="#core-features"> Core Features </a>
｜<a href="#performance"> Performance Evaluation </a>
｜<a href="#environment-setup"> Environment Setup </a>
｜<a href="#usage-tutorial"> Usage Tutorial </a>

</h4>

Model files · [ModelScope](https://modelscope.cn/models/FunAudioLLM/Fun-ASR-Nano-2512) · [Hugging Face](https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-2512)

You can also try [ModelScope Studio](https://modelscope.cn/studios/FunAudioLLM/Fun-ASR-Nano). If transcription fails, use the demo above or run the CPU example below.

</div>

|                                                                           Model Name                                                                            |                                                                                                                                                                                                       Task Details                                                                                                                                                                                                       |         Training Data          | Parameters |
| :-------------------------------------------------------------------------------------------------------------------------------------------------------------: | :----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: | :----------------------------: | :--------: |
|       Fun-ASR-Nano <br> ([⭐](https://www.modelscope.cn/models/FunAudioLLM/Fun-ASR-Nano-2512) [🤗](https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-2512))       | Speech recognition supports Chinese, English, and Japanese. Chinese includes support for 7 dialects (Wu, Cantonese, Min, Hakka, Gan, Xiang, Jin) and 26 regional accents (Henan, Shanxi, Hubei, Sichuan, Chongqing, Yunnan, Guizhou, Guangdong, Guangxi and more than 20 other regions). English and Japanese cover multiple regional accents. Additional features include lyric recognition and rap speech recognition. |   Tens of millions of hours    |    800M    |
| Fun-ASR-MLT-Nano <br> ([⭐](https://www.modelscope.cn/models/FunAudioLLM/Fun-ASR-MLT-Nano-2512) [🤗](https://huggingface.co/FunAudioLLM/Fun-ASR-MLT-Nano-2512)) |                                    Speech recognition supports Chinese, English, Cantonese, Japanese, Korean, Vietnamese, Indonesian, Thai, Malay, Filipino, Arabic, Hindi, Bulgarian, Croatian, Czech, Danish, Dutch, Estonian, Finnish, Greek, Hungarian, Irish, Latvian, Lithuanian, Maltese, Polish, Portuguese, Romanian, Slovak, Slovenian and Swedish (31 languages in total).                                    | Hundreds of thousands of hours |    800M    |

<a name="What's News"></a>

# What's New 🔥

- December 2025 brought two checkpoints. Nano uses tens of millions of hours of speech for Chinese, English and Japanese. [Fun-ASR-MLT-Nano-2512](https://huggingface.co/FunAudioLLM/Fun-ASR-MLT-Nano-2512) covers 31 languages.
- 2024/7: [FunASR](https://github.com/modelscope/FunASR) is a fundamental speech recognition toolkit that offers a variety of features, including speech recognition (ASR), Voice Activity Detection (VAD), Punctuation Restoration, Language Models, Speaker Verification, Speaker Diarization and multi-talker ASR.

# Core Features

**Fun-ASR** focuses on high-precision speech recognition, multi-language support, and industry customization capabilities

- **Far-field High-noise Recognition:** Deeply optimized for far-distance sound pickup and high-noise scenarios (such as conference rooms, in-vehicle environments, industrial sites, etc.), improving recognition accuracy to **93%**.
- **Chinese Dialects and Regional Accents:**
  - Supports **7 major dialects**: Wu, Cantonese, Min, Hakka, Gan, Xiang, Jin
  - Covers **26 regional accents**: including Henan, Shaanxi, Hubei, Sichuan, Chongqing, Yunnan, Guizhou, Guangdong, Guangxi and more than 20 other regions
- **Music Background Lyric Recognition:** Enhanced speech recognition performance under music background interference, supporting accurate recognition of lyric content in songs.

# Environment Setup

Run on CPU with the current FunASR package. The two `AutoModel` examples use the built-in model implementation. No Git checkout or remote Python code is needed. The first run downloads about 2 GB of weights and sample audio. Transcription runs locally.

```bash
python -m pip install torch torchaudio funasr
```

In an existing environment, keep matching PyTorch and torchaudio builds for your device and install only missing packages. If an older installation reports `FunASRNano is not registered`, upgrade `funasr` and restart Python.

# Usage Tutorial

## Inference

### Using funasr for inference

Run this in a fresh directory. For your own recording, replace `wav_path = sample` with `wav_path = "clip.wav"`. The sample hint then switches off. Set `language="英文"` for English or `language="日文"` for Japanese.

```python
from funasr import AutoModel

model_dir = "FunAudioLLM/Fun-ASR-Nano-2512"
model = AutoModel(
    model=model_dir,
    hub="hf",
    trust_remote_code=False,
    device="cpu",
    disable_update=True,
)

sample = f"{model.model_path}/example/zh.mp3"
wav_path = sample
hints = ["开放时间"] if wav_path == sample else []
result = model.generate(
    input=[wav_path],
    cache={},
    batch_size=1,
    hotwords=hints,
    language="中文",
    itn=True,
    llm_kwargs={"do_sample": False},
)
print(result[0]["text"])
```

The hotword `开放时间` helps distinguish similar-sounding phrases. The first example returned “开放时间早上九点至下午五点。” on CPU.

### Read token timestamps

Run this directly after the first example. Each entry gives a text token, start and end in seconds, and an alignment score. An English token may contain several letters. Punctuation can have zero duration. For subtitles, keep punctuation with the neighboring text.

```python
for item in result[0]["timestamps"]:
    print(item["token"], item["start_time"], item["end_time"], item["score"])
```

The current **native Fun-ASR-Nano-2512** weights on Hugging Face and [ModelScope](https://modelscope.cn/models/FunAudioLLM/Fun-ASR-Nano-2512) include the same 86 trained CTC tensors. The complete `model.pt` has SHA-256 `81fec8616083c69377f3ceef36aba3655660ee0ca69a5d4a1e9810cd340ca499`.

If `timestamps` is missing, check for an older local copy, a pinned revision or offline mode. The [previous checkpoint](https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-2512/tree/23a873edf9feb9938b5bea7e463f8ea9bf4b8bfa) supports transcription only. Download the current revision into a fresh folder and pass its path as `model_dir` in the first example. The MLT-Nano, native Transformers and vLLM packages are separate checkpoints.

### Make subtitles on CPU

In a terminal, use a Fun-ASR checkout with [local caption export](https://github.com/QwenAudio/Fun-ASR/blob/main/examples/README.md#local-subtitles). Try the bundled Mandarin clip without starting a WebSocket server. The first run downloads the model.

```bash
python examples/quickstart.py --device cpu --hub hf --output sample.srt
```

For your own short recording, put `clip.wav` before `--device` and choose a new filename. Change the extension to `.vtt` for WebVTT or `.json` for `sentence_info` in milliseconds. Check the CTC timings by ear before publishing. To prioritize clips by sound quality, use [Jev-Tiny](https://github.com/QwenAudio/Qwen-Audio-Jev/blob/main/docs/transcript-review.md) with the same mono 16 kHz PCM16 WAV and any of these files.

**Missing a sentence after a pause?** From a current [Fun-ASR checkout](https://github.com/QwenAudio/Fun-ASR/blob/main/examples/README.md#speech-after-a-pause), try the same recording with `--vad`. This downloads FSMN-VAD on first use and transcribes each detected speech region separately. Subtitle times stay relative to the start of the recording.

```bash
python examples/quickstart.py call.wav --device cpu --hub hf --language 中文 --vad --output call.srt
```

If two sentences still fall in one region, try replacing `--vad` with `--vad-silence-ms 800` and use a new filename. Compare the two transcripts. A shorter threshold can split a sentence in the middle.

### Split long recordings with VAD

For longer recordings, run the next block in the same session. It uses the same model and audio path and adds voice activity detection (VAD) to split speech into segments.

Segmentation can affect punctuation and spacing.

```python
model = AutoModel(
    model=model_dir,
    hub="hf",
    trust_remote_code=False,
    vad_model="funasr/fsmn-vad",
    vad_kwargs={"max_single_segment_time": 30000},
    device="cpu",
    disable_update=True,
)
result = model.generate(
    input=[wav_path],
    cache={},
    batch_size=1,
    hotwords=hints,
    language="中文",
    itn=True,
    llm_kwargs={"do_sample": False},
)
print(result[0]["text"])
```

### Direct Inference

This optional example imports `FunASRNano` from the source repository. Start in a fresh directory and run the following commands first.

```bash
git clone --depth 1 https://github.com/QwenAudio/Fun-ASR.git
cd Fun-ASR
python -m pip install -r requirements.txt
```

```python
from model import FunASRNano

model, kwargs = FunASRNano.from_pretrained(
    model="FunAudioLLM/Fun-ASR-Nano-2512", hub="hf", device="cpu"
)
model.eval()
wav_path = f"{kwargs['model_path']}/example/zh.mp3"
kwargs["hotwords"] = ["开放时间"]
kwargs["language"] = "中文"
kwargs["llm_kwargs"] = {"do_sample": False}
result, _ = model.inference(data_in=[wav_path], **kwargs)
print(result[0]["text"])
```

For speaker labels, combine the recognizer with a [speaker model](https://github.com/QwenAudio/Fun-ASR#speaker-diarization). To fine-tune this `model.pt` checkpoint, follow the [FunASR training guide](https://github.com/QwenAudio/Fun-ASR/blob/main/docs/finetune.md).

For [LoRA with ms-swift](https://github.com/QwenAudio/Fun-ASR/blob/main/examples/ms_swift/README.md), use the separate Transformers checkpoint `FunAudioLLM/Fun-ASR-Nano-2512-hf`. [Train in Colab](https://colab.research.google.com/github/QwenAudio/Fun-ASR/blob/main/examples/ms_swift/quickstart.ipynb) on CPU to compare transcripts and download the adapter. The notebook fetches the Transformers weights automatically. [用自己的录音和转写微调 Nano](https://github.com/QwenAudio/Fun-ASR/blob/main/examples/ms_swift/README_zh.md)。

For GPU batch inference or an HTTP service, the [vLLM guide](https://github.com/QwenAudio/Fun-ASR/blob/main/docs/vllm_guide.md) covers installation, long audio and the `POST /v1/audio/transcriptions` endpoint.

<details><summary> Parameter Description (click to expand) </summary>

- `model_dir`: Model name or local disk model path.
- `device`: Specify the device to use, such as "cuda:0" or "cpu".

</details>

# Performance

**Lower word error rate (WER) is better.** Compare models within the same row. On AIShell1, for example, Seed-ASR reports 0.68% and Fun-ASR-nano reports 1.80%. The separate Seed-ASR\* column uses the official API. These comparisons apply to the listed test sets and evaluation settings.

The Fun-ASR-nano column refers to the 0.8B model. The last column reports results for the 7.7B Fun-ASR model. See the [Fun-ASR Technical Report](https://arxiv.org/abs/2509.12508) for background.

### 1. Open-Source Dataset Performance (WER %)

| Test set            | GLM-ASR-nano | GLM-ASR-nano\* | Whisper-large-v3 | Seed-ASR | Seed-ASR\* | Kimi-Audio | Step-Audio2 | FireRed-ASR | Fun-ASR-nano | Fun-ASR |
| :------------------ | :----------: | :------------: | :--------------: | :------: | :--------: | :--------: | :---------: | :---------: | :----------: | :-----: |
| **Model Size**      |     1.5B     |      1.5B      |       1.6B       |    -     |     -      |     -      |      -      |    1.1B     |     0.8B     |  7.7B   |
| **OpenSource**      |      ✅      |       ✅       |        ✅        |    ❌    |     ❌     |     ✅     |     ✅      |     ✅      |      ✅      |   ❌    |
| AIShell1            |     1.81     |      2.17      |       4.72       |   0.68   |    1.63    |    0.71    |    0.63     |    0.54     |     1.80     |  1.22   |
| AIShell2            |      -       |      3.47      |       4.68       |   2.27   |    2.76    |    2.86    |    2.10     |    2.58     |     2.75     |  2.39   |
| Fleurs-zh           |      -       |      3.65      |       5.18       |   3.43   |    3.23    |    3.11    |    2.68     |    4.81     |     2.56     |  2.53   |
| Fleurs-en           |     5.78     |      6.95      |       6.23       |   9.39   |    9.39    |    6.99    |    3.03     |    10.79    |     5.96     |  4.74   |
| Librispeech-clean   |     2.00     |      2.17      |       1.86       |   1.58   |    2.8     |    1.32    |    1.17     |    1.84     |     1.76     |  1.51   |
| Librispeech-other   |     4.19     |      4.43      |       3.43       |   2.84   |    5.69    |    2.63    |    2.42     |    4.52     |     4.33     |  3.03   |
| WenetSpeech Meeting |     6.73     |      8.21      |      18.39       |   5.69   |    7.07    |    6.24    |    4.75     |    4.95     |     6.60     |  6.17   |
| WenetSpeech Net     |      -       |      6.33      |      11.89       |   4.66   |    4.84    |    6.45    |    4.67     |    4.94     |     6.01     |  5.46   |

> _Note: Seed-ASR\* results are evaluated using the official API on volcengine; GLM-ASR-nano\* results are evaluated using the open-source checkpoint._

### 2. Industry Dataset Performance (WER %)

| Test set           | GLM-ASR-Nano | Whisper-large-v3 | Seed-ASR  | FireRed-ASR | Kimi-Audio | Paraformer v2 | Fun-ASR-nano |  Fun-ASR  |
| :----------------- | :----------: | :--------------: | :-------: | :---------: | :--------: | :-----------: | :----------: | :-------: |
| **Model Size**     |     1.5B     |       1.6B       |     -     |    1.1B     |     8B     |     0.2B      |     0.8B     |   7.7B    |
| **OpenSource**     |      ✅      |        ✅        |    ❌     |     ✅      |     ✅     |      ✅       |      ✅      |    ❌     |
| Nearfield          |    16.95     |      16.58       |   7.20    |    10.10    |    9.02    |     8.11      |     7.79     |   6.31    |
| Farfield           |     9.44     |      22.21       |   4.59    |    7.49     |   10.95    |     9.55      |     5.79     |   4.34    |
| Complex Background |    23.79     |      32.57       |   12.90   |    15.56    |   15.56    |     15.19     |    14.59     |   11.45   |
| English General    |    16.47     |      18.56       |   15.65   |    21.62    |   18.12    |     19.48     |    15.28     |   13.73   |
| Opensource         |     4.67     |       7.05       |   3.83    |    5.31     |    3.79    |     6.23      |     4.22     |   3.38    |
| Dialect            |    54.21     |      66.14       |   29.45   |    52.82    |   71.94    |     41.16     |    28.18     |   15.21   |
| Accent             |    19.78     |      36.03       |   10.23   |    14.05    |   27.20    |     17.80     |    12.90     |   10.31   |
| Lyrics             |    46.56     |      54.82       |   30.26   |    42.87    |   65.18    |     50.14     |    30.85     |   21.00   |
| Hiphop             |    43.32     |      46.56       |   29.46   |    33.88    |   57.25    |     43.79     |    30.87     |   28.58   |
| **Average**        |  **26.13**   |    **33.39**     | **15.95** |  **22.63**  | **31.00**  |   **23.49**   |  **16.72**   | **12.70** |

<div align="center">
<img src="images/compare_en.png" width="800" />
</div>

## Citations

```bibtex
@article{an2025fun,
  title={Fun-ASR Technical Report},
  author={An, Keyu and Chen, Yanni and Deng, Chong and Gao, Changfeng and Gao, Zhifu and Gong, Bo and Li, Xiangang and Li, Yabin and Lv, Xiang and Ji, Yunjie and others},
  journal={arXiv preprint arXiv:2509.12508},
  year={2025}
}
```
