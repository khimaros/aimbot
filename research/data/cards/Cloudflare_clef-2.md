---
license: apache-2.0
library_name: transformers
pipeline_tag: image-text-to-text
tags:
- clef
- cloudflare
- systemone
- decision-model
- qwen4
- image-text-to-typed-output
- multimodal
- structured-output
- classification
- custom-code
---

# Clef-2

Clef-2 is a multimodal decision model. It takes a state (text, JSON, images,
or video) and a schema of typed questions, then returns probabilities for the
allowed options in one forward pass. There is no free-form text generation or
output parsing. Clef-2 uses the same Python and Jev/SystemOne interfaces as [Clef](https://huggingface.co/Cloudflare/clef).

## Model

- **Backbone:** [Qwen/Qwen4-35B-A3B](https://huggingface.co/Qwen/Qwen4-35B-A3B) in BF16, including its vision encoder.
- **Joint schema head:** a transformer head that reads the backbone's final hidden states and scores the options for all questions jointly.
- **Output:** one logit per allowed option. Apply a softmax per question for probabilities.

## Files

| File | Purpose |
|---|---|
| `model-*.safetensors`, `model.safetensors.index.json`, `config.json`, `generation_config.json` | Backbone, including the vision encoder |
| `joint_head.safetensors`, `joint_head_config.json` | Joint schema head |
| `joint_schema_model.py` | Record encoding, batching, `load_release_model`, and `systemone` |
| `tiktoken.model`, `tokenizer_config.json`, `tokenization_qwen4.py`, `encoding_qwen4.py` | Native Qwen4 tokenizer |
| `processing_qwen4.py`, `processor_config.json`, `preprocessor_config.json`, `video_preprocessor_config.json` | Qwen4 processor for images and video |
| `LICENSE` | Apache-2.0 license |

## Usage


```python
import sys

import torch
from huggingface_hub import snapshot_download

path = snapshot_download("Cloudflare/clef-2", token=True)
sys.path.insert(0, path)
from joint_schema_model import collate_records, encode_record, load_release_model

model, processor = load_release_model(path, device="cuda", offload_ngram_to_cpu=True)

record = {
    "state": {"invoice": {"vendor": "Acme", "total": 1250.0, "currency": "USD", "status": "overdue"}},
    "questions": {
        "status": {
            "type": "choice",
            "instructions": "What is the invoice status?",
            "criteria": {"paid": "Invoice is paid.", "overdue": "Invoice is past due.", "draft": "Not sent."},
        },
        "large": {"type": "noul", "instructions": "Is the total above 1000 USD?"},
    },
}

encoded = encode_record(processor.tokenizer, record, processor=processor)
batch = collate_records([encoded], processor.tokenizer.pad_token_id, torch.device("cuda"))
with torch.inference_mode():
    logits = model(batch)[0]

for question, question_logits in zip(encoded.questions, logits):
    probabilities = question_logits.float().softmax(-1).tolist()
    print(question.question_id, dict(zip(question.option_ids, probabilities)))
```

### SGLang

Coming soon.

### Jev / SystemOne API

`systemone` accepts a Jev/SystemOne `POST /v1/systemone` request body and
returns `model`, `answers` keyed by question ID, and `usage`. `choice` returns
the selected option, confidence, and option probabilities; `score` returns the
expected score, confidence, legend, and level probabilities; `noul` returns the
probability of true.

```python
from joint_schema_model import systemone

response = systemone(model, processor, {
    "model": "Cloudflare/clef-2",
    "state": "Our checkout started returning errors and orders are blocked.",
    "questions": {
        "department": {
            "type": "choice",
            "instructions": "Which team should handle the message?",
            "criteria": {"billing": "Payments or invoices", "technical": "Bugs or outages"},
        },
        "urgency": {"type": "score", "criteria": ["Can wait", "This week", "Today"]},
        "outage": {"type": "noul", "instructions": "Is a service down?"},
    },
})
print(response["answers"])
```

### Images and video

Pass a PIL image in `images` or a frame array in `videos` and provide the
processor to `encode_record`. Text-only and visual records can share a batch.
The replay scores below are not a measurement of multimodal quality.

```python
from PIL import Image

record = {
    "state": {"task": "Review the attached receipt."},
    "images": [Image.open("receipt.jpg")],
    "questions": {
        "legible": {"type": "noul", "instructions": "Is the receipt total legible?"},
    },
}
encoded = encode_record(processor.tokenizer, record, processor=processor)
```

## Input format

| Field | Description |
|---|---|
| `state` | A string or JSON value describing what to decide on |
| `images`, `videos` | Optional lists of images or video frame arrays |
| `media_kwargs` | Optional Qwen4 processor arguments |
| `questions` | Mapping of question ID to question |

Each question has a `type` (`noul`, `choice`, or `score`), optional
`instructions` (defaults to the question ID), and `criteria`: a mapping of
option IDs for `choice`, an ordered list of descriptions for `score`, or
optional `true` and `false` descriptions for `noul`. `encode_record` accepts
`max_length` (default 16,384 tokens) and `max_state_tokens` to bound input.

## Results


### Decision Index

Results from our internal benchmarking of the public [Decision Index](https://huggingface.co/spaces/multimodalart/jev-decision-index).

| Benchmark | Clef-2 | Clef | Baseten Bison 1 | LiquidAI D1.3 Ultra |
|---|---|---|---|---|
| BFCL (case exact accuracy) | **99.4** | 98.5 | 98.1 | 97.6 |
| ToolRet (nDCG@10) | 65.3 | 69.1 | **72.9** | 69.3 |
| API-Bank (accuracy) | **94.9** | 91.9 | 89.2 | 87.8 |
| BANKING77 (macro-F1) | **96.0** | 94.1 | 92.4 | 92.1 |
| CLINC150+OOS (macro-F1) | **99.0** | 97.4 | 97.5 | 94.4 |
| RouterBench (selected quality (quality objective)) | 80.0 | 79.7 | **79.8** | 79.5 |
| Home appliance simulator (case exact accuracy) | 87.5 | 80.7 | **100.0** | 84.1 |
| SGD/SGD-X (macro-F1) | 44.7 | 43.8 | **73.4** | 73.0 |
| ContractNLI (macro-F1) | **84.5** | 81.4 | 86.2 | 84.7 |
| ANLI (macro-F1) | 70.1 | 70.0 | **82.2** | 80.9 |
| BPoMP (accuracy) | 99.0 | 97.0 | **99.5** | 96.3 |
| Humicroedit (accuracy) | **81.7** | 66.6 | 69.9 | 67.3 |
| POP909-CL (accuracy) | **87.5** | 15.9 | 80.9 | 82.0 |
| cfcolor (accuracy) | **75.9** | 65.9 | 73.0 | 70.6 |
| MMLU (accuracy) | **97.6** | 90.2 | 89.2 | 91.2 |
| GPQA Diamond (accuracy) | **71.9** | 48.5 | 55.1 | 57.1 |
| ARC-Easy (accuracy) | **99.8** | 99.0 | 99.0 | 99.1 |
| ARC-Challenge (accuracy) | **99.7** | 97.8 | 97.6 | 98.1 |
| WinoGrande (accuracy) | **98.4** | 93.5 | 95.0 | 95.0 |
| HellaSwag (accuracy) | **99.6** | 98.2 | 97.7 | 97.6 |
| GSM8K (4- and 10-choice accuracy) | 84.2 | 59.9 | **91.9** | 88.3 |
| ChessBench (accuracy) | 26.1 | 24.5 | **33.8** | 27.9 |
| MuSR (accuracy) | **94.9** | 83.8 | 89.1 | 75.8 |
| SATA-Bench (case exact accuracy) | 46.4 | 33.5 | **57.6** | 42.5 |
| BRIGHT (nDCG@10) | **47.2** | 47.5 | 48.4 | 47.6 |
| Amazon ESCI (macro-F1) | **72.9** | 57.4 | 63.0 | 61.2 |
| ACOS (per-review F1) | 30.4 | 33.2 | **67.9** | 24.1 |
| FinEntity (macro-F1) | **98.3** | 96.1 | 95.6 | 93.6 |
| iSarcasmEval (English track A sarcasm F1) | **92.5** | 46.4 | 75.7 | 71.0 |
| VAST (macro-F1) | 70.5 | 59.3 | 75.0 | **81.5** |
| NLI4CT (macro-F1) | 82.5 | 83.0 | 87.1 | **88.4** |
| CRUXEval (accuracy) | 94.6 | 86.5 | **96.0** | 91.2 |
| CLadder (accuracy) | **98.6** | 94.1 | 95.1 | 89.5 |
| Habermas Machine (accuracy) | **76.8** | 68.7 | 64.6 | 63.6 |
| PhishNChips (accuracy) | **99.8** | 79.4 | 98.1 | 79.8 |
| MMLU-Pro (accuracy) | **91.0** | 66.0 | 74.9 | 79.3 |
| BBH (fixed-option accuracy) | **95.7** | 73.6 | 96.1 | 94.9 |
| RAGTruth (response-level hallucination F1) | 77.3 | 79.5 | **85.9** | 84.6 |
| HoVer (accuracy) | **91.5** | 65.6 | 89.7 | 89.2 |
| When2Call MCQ (accuracy) | **96.7** | 72.5 | 94.0 | 92.9 |
| New Yorker (caption matching accuracy) | **89.4** | 70.3 | 87.5 | 84.1 |


### Workflow evals

Decision accuracy on four end-to-end workflows from [Typesafe Evals](https://evals.typesafe.ai/).
Each row compares the same cases across models and reports accuracy against
consensus reference labels as a percentage.

| Workflow | Metric | Clef-2 | Clef | Baseten Bison 1 | LiquidAI D1.3 Ultra |
|---|---|---:|---:|---:|---:|
| Invoice processing | Exact actions | **72.2** | 64.7 | 67.6 | 67.1 |
| Invoice processing | Primary action | 86.7 | 86.2 | **88.0** | 85.8 |
| Customer service | Exact actions | 74.5 | **76.3** | **76.3** | 65.2 |
| Security incidents | Exact actions | **71.7** | 62.9 | 49.2 | 27.9 |
| Agent trace observability | Primary action | **75.2** | 68.5 | 71.6 | 68.0 |


## License

Apache-2.0
