---
language:
  - zh
  - en
  - yue
  - ja
  - ko
  - vi
  - id
  - th
  - ms
  - tl
  - ar
  - hi
  - bg
  - hr
  - cs
  - da
  - nl
  - et
  - fi
  - el
  - hu
  - ga
  - lv
  - lt
  - mt
  - pl
  - pt
  - ro
  - sk
  - sl
  - sv
  - multilingual
license: apache-2.0
library_name: funasr
pipeline_tag: automatic-speech-recognition
tags:
  - speech-recognition
  - asr
  - multilingual
  - 31-languages
  - end-to-end
  - streaming
  - whisper-alternative
  - real-time
  - vllm
---

<div align="center">

### ⭐ Powered by [FunASR](https://github.com/modelscope/FunASR) — please give us a GitHub Star!

This model is part of the **FunASR** ecosystem — one industrial-grade open-source toolkit for **ASR · VAD · punctuation · speaker diarization · emotion / event · LLM-ASR**. A Star really helps the project (and keeps you updated):

[**🌟 FunASR**](https://github.com/modelscope/FunASR)  ·  [**🌟 SenseVoice**](https://github.com/QwenAudio/SenseVoice)  ·  [**🌟 Fun-ASR**](https://github.com/QwenAudio/Fun-ASR)  ·  [**🌟 FunClip**](https://github.com/modelscope/FunClip)

</div>


# Fun-ASR-MLT-Nano-2512

「[简体中文](https://huggingface.co/FunAudioLLM/Fun-ASR-MLT-Nano-2512/blob/main/README_zh.md)」|「English」

**Use this checkpoint for 31 languages**, including Korean, Greek and Portuguese. The table below lists all 31. The example transcribes a Korean recording bundled with the weights. For the base checkpoint trained on Chinese, English and Japanese speech, see [Fun-ASR-Nano-2512](https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-2512).

The language argument guides transcription with the loaded weights. Changing it cannot switch checkpoints. The 31 published languages exclude Spanish, French, German, Italian and Russian. A single successful transcription in automatic mode does not establish support for a language.

[Fun-ASR source and examples](https://github.com/QwenAudio/Fun-ASR) · [FunASR documentation](https://www.funasr.com/en/docs/) · [Compare downloads and runtimes](https://huggingface.co/collections/FunAudioLLM/fun-asr-6b300d7f4f5cdcc24f0ede59)

Try [Korean](https://funaudiollm-fun-asr-nano.hf.space/?demo=mlt-ko) or [English](https://funaudiollm-fun-asr-nano.hf.space/?demo=mlt-en) with MLT-Nano. Press **Transcribe** to see the result without uploading a file.

For [Arabic](https://funaudiollm-fun-asr-nano.hf.space/?demo=mlt-ar) or [Vietnamese](https://funaudiollm-fun-asr-nano.hf.space/?demo=mlt-vi), the model and language are preselected. Add a short, non-sensitive recording. For private audio, see the [Arabic CPU guide](https://github.com/QwenAudio/Fun-ASR/blob/main/docs/arabic.md).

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

Model files · [ModelScope](https://modelscope.cn/models/FunAudioLLM/Fun-ASR-MLT-Nano-2512) · [Hugging Face](https://huggingface.co/FunAudioLLM/Fun-ASR-MLT-Nano-2512)

</div>

|                                                                           Model Name                                                                            |                                                                                                                                                                                                       Task Details                                                                                                                                                                                                       |         Training Data          | Parameters |
| :-------------------------------------------------------------------------------------------------------------------------------------------------------------: | :----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: | :----------------------------: | :--------: |
|       Fun-ASR-Nano <br> ([⭐](https://www.modelscope.cn/models/FunAudioLLM/Fun-ASR-Nano-2512) [🤗](https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-2512))       | Speech recognition supports Chinese, English, and Japanese. Chinese includes support for 7 dialects (Wu, Cantonese, Min, Hakka, Gan, Xiang, Jin) and 26 regional accents (Henan, Shanxi, Hubei, Sichuan, Chongqing, Yunnan, Guizhou, Guangdong, Guangxi and more than 20 other regions). English and Japanese cover multiple regional accents. Additional features include lyric recognition and rap speech recognition. |   Tens of millions of hours    |    800M    |
| Fun-ASR-MLT-Nano <br> ([⭐](https://www.modelscope.cn/models/FunAudioLLM/Fun-ASR-MLT-Nano-2512) [🤗](https://huggingface.co/FunAudioLLM/Fun-ASR-MLT-Nano-2512)) |                                    Speech recognition supports Chinese, English, Cantonese, Japanese, Korean, Vietnamese, Indonesian, Thai, Malay, Filipino, Arabic, Hindi, Bulgarian, Croatian, Czech, Danish, Dutch, Estonian, Finnish, Greek, Hungarian, Irish, Latvian, Lithuanian, Maltese, Polish, Portuguese, Romanian, Slovak, Slovenian and Swedish (31 languages in total).                                    | Hundreds of thousands of hours |    800M    |

<a name="What's News"></a>

# What's New 🔥

- 2025/12: [Fun-ASR-MLT-Nano-2512](https://modelscope.cn/models/FunAudioLLM/Fun-ASR-MLT-Nano-2512) is the multilingual 800M checkpoint, trained on hundreds of thousands of hours of speech and covering 31 languages.
- 2024/7: [FunASR](https://github.com/modelscope/FunASR) is a fundamental speech recognition toolkit that offers a variety of features, including speech recognition (ASR), Voice Activity Detection (VAD), Punctuation Restoration, Language Models, Speaker Verification, Speaker Diarization and multi-talker ASR.

# Core Features

**This repository hosts the MLT checkpoint.** Its supported-language scope differs from the standard Fun-ASR-Nano checkpoint.

- **31 languages:** Covers the languages listed in the model table above, with focused optimization on East and Southeast Asian languages.
- **Compact multilingual model:** Uses approximately 800M parameters.
- **Language control:** Use the language name in the prompt, for example `language="韩文"` for Korean.
- **Context controls:** The FunASR inference API exposes hotwords and inverse text normalization (ITN).

# Environment Setup

Run on CPU with the current FunASR package. The two `AutoModel` examples use the built-in model implementation. No Git checkout or remote Python code is needed. The first run downloads about 2 GB of weights and sample audio. Transcription runs locally.

```bash
python -m pip install torch torchaudio
python -m pip install -U funasr
```

In an existing environment, keep matching PyTorch and torchaudio builds for your device and install only missing packages. If an older installation reports `FunASRNano is not registered`, upgrade `funasr` and restart Python.

# Usage Tutorial

## Save subtitles on CPU

Save a short Arabic recording as `clip.wav` and run this command in the same folder. For Korean audio, use `--language ko`.

```bash
funasr clip.wav --device cpu --hub hf --model fun-asr-mlt-nano --language ar -f srt -o ./subs
```

Open `subs/clip.srt` in a UTF-8 subtitle editor. The first run also downloads FSMN-VAD. Its timestamps mark speech segments, not individual words. For repeated requests, see the [local API example](https://www.funasr.com/en/docs/command-line.html#multilingual-transcription-on-cpu).

## Inference

### Using funasr for inference

The first run downloads the checkpoint with `example/ko.mp3`. To transcribe your own audio, replace `wav_path` and set the language for that recording. The Korean example uses `language="韩文"`. For Greek speech, use `language="希腊语"`.

```python
from funasr import AutoModel

model_dir = "FunAudioLLM/Fun-ASR-MLT-Nano-2512"
model = AutoModel(
    model=model_dir,
    hub="hf",
    trust_remote_code=False,
    device="cpu",
    disable_update=True,
)

wav_path = f"{model.model_path}/example/ko.mp3"
result = model.generate(
    input=[wav_path],
    cache={},
    batch_size=1,
    language="韩文",
    itn=True,
    llm_kwargs={"do_sample": False},
)
print(result[0]["text"])
```

On the bundled Korean clip, the first example returned “조금만 생각을 하면서 살면 훨씬 편할 거야.” on CPU.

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
    language="韩文",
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
    model="FunAudioLLM/Fun-ASR-MLT-Nano-2512", hub="hf", device="cpu"
)
model.eval()
wav_path = f"{kwargs['model_path']}/example/ko.mp3"
kwargs["language"] = "韩文"
kwargs["llm_kwargs"] = {"do_sample": False}
result, _ = model.inference(data_in=[wav_path], **kwargs)
print(result[0]["text"])
```

**Need token timestamps?** MLT-Nano lacks the CTC weights for alignment. For Chinese, English or Japanese, use the base Nano checkpoint on [Hugging Face](https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-2512) or [ModelScope](https://modelscope.cn/models/FunAudioLLM/Fun-ASR-Nano-2512). The [timestamp example](https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-2512#read-token-timestamps) shows how to read `result[0]["timestamps"]`. For Korean transcription, keep using MLT-Nano. [Compare checkpoints](https://github.com/QwenAudio/Fun-ASR#capability-boundaries)

For speaker labels, combine the recognizer with a [speaker model](https://github.com/QwenAudio/Fun-ASR#speaker-diarization).

**Before fine-tuning**, check `model_name_or_model_dir` in the [training script](https://github.com/QwenAudio/Fun-ASR/blob/main/finetune.sh). It defaults to the base checkpoint, `FunAudioLLM/Fun-ASR-Nano-2512`. For multilingual training, verify your starting weights and the languages in your labels. [Prepare training and validation data](https://www.funasr.com/en/docs/training.html) · [Fine-tuning guide](https://github.com/QwenAudio/Fun-ASR/blob/main/docs/finetune.md)

<details><summary> Parameter Description (click to expand) </summary>

- `model_dir`: Model name or local disk model path.
- `device`: Specify the device to use, such as "cuda:0" or "cpu".

</details>

# Performance

> **Benchmark scope:** The tables below are Fun-ASR family results reproduced from the project report. They do not contain a column identified as `Fun-ASR-MLT-Nano-2512`, so they must not be interpreted as checkpoint-specific results for this MLT model. MLT per-language results will be added when a reproducible evaluation is published.

The family-level comparison covers open-source benchmarks, Chinese dialect datasets, and industry-specific test sets.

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
