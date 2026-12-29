---
license: apache-2.0
language:
- zh
- en
metrics:
- cer
pipeline_tag: automatic-speech-recognition
tags:
- Paraformer
- FunASR
- ASR
- non-autoregressive
- speech-recognition
library_name: funasr
---

# Paraformer-zh

Transcribe a recorded Mandarin utterance, including mixed Chinese and English speech. For live input, use [streaming Paraformer](https://huggingface.co/funasr/paraformer-zh-streaming).

[FunASR on GitHub](https://github.com/modelscope/FunASR) · [Implementation guide](https://www.funasr.com/en/docs/python-api.html)

## Run on CPU

Use a Python environment with a compatible PyTorch and TorchAudio pair. The first run downloads the model from Hugging Face.

```bash
python -m pip install funasr torch torchaudio huggingface_hub soundfile scikit-learn
```

```python
from pathlib import Path
from funasr import AutoModel

asr = AutoModel(model="funasr/paraformer-zh", hub="hf", device="cpu")
audio = Path(asr.model_path) / "example/asr_example.wav"
result = asr.generate(input=str(audio))[0]
print(result["text"])
```

The example prints a transcript beginning with `正是因为存在绝对正义`. Replace the sample path with your own 16 kHz mono WAV. This checkpoint returns text without token timestamps.

## Transcribe with speaker labels

This example loads four checkpoints (about 2 GB in total). It prints the punctuated transcript, then the start and end times in milliseconds, speaker label and text for each speech segment.

```python
from pathlib import Path
from funasr import AutoModel

pipeline = AutoModel(
    model="funasr/paraformer-zh", hub="hf", device="cpu",
    vad_model="funasr/fsmn-vad", punc_model="funasr/ct-punc",
    spk_model="funasr/campplus", spk_mode="vad_segment",
)
audio = Path(pipeline.model_path) / "example/asr_example.wav"
result = pipeline.generate(input=str(audio))[0]
print(result["text"])
for row in result["sentence_info"]:
    print(row["start"], row["end"], row["spk"], row["text"])
```

The times come from voice activity detection. A segment may span several sentences. Speaker IDs are local to each recording. Try a multi-speaker recording to see different labels.

## Model Details

| Property | Value |
|----------|-------|
| Architecture | Paraformer (Non-autoregressive) |
| Parameters | 220M |
| Languages | Chinese, English |
| Sample Rate | 16kHz |
| Training Data | 60,000+ hours |
## Related Models

| Model | Description | Link |
|-------|-------------|------|
| funasr/fsmn-vad | Voice Activity Detection | [HF](https://huggingface.co/funasr/fsmn-vad) |
| funasr/ct-punc | Punctuation Restoration | [HF](https://huggingface.co/funasr/ct-punc) |
| funasr/campplus | Speaker Verification | [HF](https://huggingface.co/funasr/campplus) |
| funasr/paraformer-zh-streaming | Streaming version | [HF](https://huggingface.co/funasr/paraformer-zh-streaming) |

- **Paper**: [Paraformer: Fast and Accurate Parallel Transformer for Non-autoregressive End-to-End Speech Recognition](https://arxiv.org/abs/2206.08317)

## Citation

```bibtex
@inproceedings{gao2022paraformer,
  title={Paraformer: Fast and Accurate Parallel Transformer for Non-autoregressive End-to-End Speech Recognition},
  author={Gao, Zhifu and Zhang, Shiliang and McLoughlin, Ian and Yan, Zhijie},
  booktitle={INTERSPEECH},
  year={2022}
}
```
