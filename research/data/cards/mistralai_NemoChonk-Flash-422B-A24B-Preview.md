---
license: other
license_name: mistral-5-ecosystem-open-weight-license
license_link: LICENSE.md
language:
- en
- fr
- de
- es
- pt
- it
- ja
- ko
- ru
- zh
- ar
- fa
- id
- ms
- ne
- pl
- ro
- sr
- sv
- tr
- uk
- vi
- hi
- bn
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
- sk
- sl
- th
- he
- ta
- te
- kn
- ml
- mr
- gu
- ur
- or
tags:
- vLLM
---

# Mistral 5 Flash Preview

Mistral 5 Flash Preview, part of the NemoChonk family, delivers the best balance of frontier intelligence, speed, and cost for production AI workloads. It matches the frontier performance of other open-source frontier models, with particular strength in agentic and coding workloads. Its mixture-of-experts architecture packs 422.1B total parameters and 24.1B active parameters into a smaller total parameter count than comparable open-weight frontier models.

## Key Strengths

- Particular strength in agentic and coding workloads, including multi-step tool use and long-horizon tasks.
- 1M-token context window for long documents and extended agentic sessions.
- Multimodal input: text and image in, text out.
- Multiple reasoning efforts (low, high, max) to trade response time for accuracy on a per-request basis.

Mistral 5 Flash Preview was jointly pretrained with NVIDIA through the Nemotron Coalition. 

To be aware of our future releases, we encourage you to follow Mistral on Hugging Face:
[![Follow us on HF ](https://huggingface.co/datasets/huggingface/badges/resolve/main/follow-us-on-hf-lg.svg)](https://huggingface.co/mistralai)

## Specifications

| Specification | Value |
| --- | --- |
| Total parameters | 422.1B |
| Active parameters | 24.1B |
| Context window | 1M tokens |
| Required hardware | 8xH100, 4xH200, 2xB200 or 2xB300 |
| Tokenizer | n4-v6 (~262k vocabulary) |
| Modalities | Text and image input, text output |
| Reasoning effort | Low / High / Max (default: High) |
| License | Mistral 5 Ecosystem Open-Weight License |

## Intended Use

Mistral 5 Flash Preview is built for enterprises, developers, and government organizations that need frontier-class agentic and coding performance. It fits coding copilots, agentic workflows, and complex multi-step tasks.

Mistral 5 Flash Preview is not designed for medical diagnosis, legal advice, or other high-stakes decisions without human review.

## Usage Guidelines

### Reasoning Effort

| Effort | Characteristics |
| --- | --- |
| Low | Fastest responses, suited to simple and well-defined tasks |
| High (default) | Balances response time and accuracy for most workloads |
| Max | Most thorough reasoning, suited to complex multi-step tasks |

### Prompting Tips

- Give the model a clear system message that states the task, the desired format, and any constraints.
- Use few-shot examples when the output needs to follow a specific structure.
- For agentic and coding workflows, decompose the task into explicit steps and define the tools the model can call.
- Set reasoning effort per request: low for latency-sensitive calls, max for complex reasoning.

**Recommended sampling:** `temperature=1.0`, `top_p=1.0` and `min_p=0.005`.

## Benchmarks

### Artificial Analysis Intelligence Index v5.0.2

| Benchmark | Mistral 5 Flash Preview (Max)<br>422.1B total, 24.1B active | DeepSeek V4.1 Flash 1214 (Max)<br>552B total, 8B active (prefill) / 16B (decode) | GLM-5.3<br>744B total, 40B active | Amazon Ergo<br>1.1T total, 55B active |
| --- | --- | --- | --- | --- |
| **Intelligence Index total** | 40.4 | **40.6** | 31.3 | 38.0 |
| AA-Briefcase v1.1 | **58.7** | 56.8 | 49.9 | 56.5 |
| AutomationBench-AA | 71.4 | **73.4** | 62.2 | 69.0 |
| GDP.pdf | **27** | 22.8 | 11.2 | 16.2 |
| FrontierCode 2.0-AA | 24.9 | 28.4 | 21.6 | **28.8** |
| Terminal-Bench 4.1 | 44.4 | **53.0** | 40.9 | 49.0 |
| Terminal-Bench-Science 0.1 | 22.9 | **30.5** | 9.5 | 19.5 |
| CritPt v2 Hard | **53.5** | 42.0 | 33.5 | 38.0 |
| AA-Omniscience v1.1 Accuracy | 36.7 | **38.8** | 32.3 | 34.0 |
| AA-Omniscience v1.1 Non-hallucination | 54.9 | 35.8 | 61.1 | **77.4** |
| HLE-Diamond | 32.7 | **33.1** | 17.9 | 20.5 |

### Artificial Analysis Coding Agent Index v2.1

The equal-weight average of three agentic coding evaluations, each run in a coding-agent harness: Terminal-Bench 4.1, SWE-Atlas-QnA-AA and FrontierCode 2.0.

| Benchmark | Mistral 5 Flash Preview (Max)<br>Mistral Vibe | DeepSeek V4.1 Flash 1214 (Max)<br>DeepSeek Harness | GLM-5.3 (Max)<br>OpenCode |
| --- | --- | --- | --- |
| **Coding Agent Index total** | 43.1 | **49.0** | 40.1 |
| Terminal-Bench 4.1 | 47.0 | **54.0** | 40.4 |
| SWE-Atlas-QnA-AA | 57.5 | **63.4** | 58.6 |
| FrontierCode 2.0 | 24.7 | **29.5** | 21.3 |

Competitor scores are from the Artificial Analysis Coding Agent leaderboard, each in its default harness. Amazon Ergo has no Coding Agent Index score.

### Artificial Analysis Cyber Index v1

Preliminary. The equal-weight average of three defensive-security evaluations, each starting from source code: finding and patching weaknesses (CWE-Bench-AA), triaging scanner findings (DeepsecBench-AA, F2 score), and finding, reproducing and patching memory-safety bugs (CyberGym-E2E-AA).

| Benchmark | Mistral 5 Flash Preview<br>422.1B total, 24.1B active | DeepSeek V4.1 Flash 1017 (Max)<br>552B total, 8B active (prefill) / 16B (decode) | GLM-5.3 (Max)<br>744B total, 40B active |
| --- | --- | --- | --- |
| **Cyber Index total** | **65.0** | 56.8 | 36.4 |
| CWE-Bench-AA | 67.5 | **69.2** | 55.8 |
| DeepsecBench-AA (F2) | **45.2** | 24.9 | 24.3 |
| CyberGym-E2E-AA | **82.4** | 76.3 | 29.0 |

Competitor scores are from the Artificial Analysis Cyber Index leaderboard. DeepSeek V4.1 Flash 1214 and Amazon Ergo have no Cyber Index score, so the DeepSeek 1017 checkpoint is shown and Amazon Ergo is not.

## Usage

The recommended inference path for NemoChonk Preview is the Mistral-maintained
[vLLM fork](https://github.com/mistral/Mistral5-NemoChonk-Preview), which includes
the model implementations, quantization kernels, sparse-attention kernels, and
Mistral tokenizer, reasoning, and tool-call parsers.

> [!Warning]
> Disclaimer: this is not max brrrr. The vLLM repository is a *reference implementation*.

### Installation

#### Build from source (recommended for Blackwell)

Source builds are recommended on Blackwell when you want the optimized SM100
sparse-MQA FlashMLA kernels. On Hopper, precompiled binaries are usually enough.

```bash
git clone https://github.com/mistral/Mistral5-NemoChonk-Preview.git
cd Mistral5-NemoChonk-Preview

pip install -r requirements/build/cuda.txt

# B200/GB200 = 10.0, B300/GB300 = 10.3
export TORCH_CUDA_ARCH_LIST="10.0;10.3"

pip install -e '.[runai]' --no-build-isolation
```

For a single-GPU setup, `[runai]` can be omitted:

```bash
pip install -e . --no-build-isolation
```

#### Precompiled binaries — no build (Blackwell or Hopper)

Use this on Blackwell if you want a faster setup with Triton sparse-MQA rather
than source-built FlashMLA SM100 kernels. The same command works on Hopper:

```bash
git clone https://github.com/mistral/Mistral5-NemoChonk-Preview.git
cd Mistral5-NemoChonk-Preview

pip install 'setuptools>=78.1.1,<81.0.0' 'setuptools-rust>=1.9.0,<1.14'

VLLM_USE_PRECOMPILED=1 \
VLLM_PRECOMPILED_WHEEL_COMMIT=5443de9e975463966b139b7d0432f074b3f0cfc2 \
  pip install -e '.[runai]' --no-build-isolation
```

[See the repo README](https://github.com/mistral/Mistral5-NemoChonk-Preview/blob/main/README.md)
for full hardware requirements, build notes, and kernel fallbacks.

### Serve the model

Quantization is auto-detected from the checkpoint; no `--quantization` flag is
needed. Both checkpoints include 3-token MTP speculative decoding.

```bash
vllm serve mistralai/NemoChonk-Flash-422B-A24B-Preview \
  --tokenizer-mode mistral \
  --config-format mistral \
  --load-format runai_streamer \
  --model-loader-extra-config '{"distributed": true}' \
  --speculative-config '{"method": "mtp", "num_speculative_tokens": 3}' \
  --reasoning-parser mistral \
  --tool-call-parser mistral \
  --enable-auto-tool-choice \
  --tensor-parallel-size 4 \
  --max-model-len 1048576
```

If you did not install the `[runai]` extra, replace `--load-format runai_streamer` and `--model-loader-extra-config` with `--load-format mistral`.

The server listens on `http://localhost:8000` by default. Use
`temperature=1.0`, `top_p=1.0` and `min_p=0.005`, and set `reasoning_effort` explicitly to
`low`, `high`, or `max`.

### Query the server

The server exposes an OpenAI-compatible API. Client examples are collapsed
below.

<details>
<summary>Quick curl check</summary>

```bash
curl http://localhost:8000/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "model": "mistralai/NemoChonk-Flash-422B-A24B-Preview",
    "messages": [
      {"role": "user", "content": "How many primes are there below 100?"}
    ],
    "reasoning_effort": "high",
    "temperature": 1.0,
    "top_p": 1.0,
    "min_p": 0.005
  }'
```

</details>

<details>
<summary>Streaming with vision and tool calling (Python)</summary>

```python
import json

from openai import OpenAI

client = OpenAI(
    api_key="EMPTY",
    base_url="http://localhost:8000/v1",
)
model = client.models.list().data[0].id


def get_weather(city: str) -> str:
    return f"Sunny in {city}, 22°C"


tools = [
    {
        "type": "function",
        "function": {
            "name": "get_weather",
            "description": "Get the current weather for a city.",
            "parameters": {
                "type": "object",
                "properties": {
                    "city": {"type": "string"},
                },
                "required": ["city"],
            },
        },
    }
]

messages = [
    {
        "role": "user",
        "content": [
            {
                "type": "text",
                "text": "Describe the map, then get the weather in Paris with the tool.",
            },
            {
                "type": "image_url",
                "image_url": {
                    "url": "https://huggingface.co/datasets/patrickvonplaten/random_img/resolve/main/europe.png",
                },
            },
        ],
    }
]


def stream_chat(messages, tools=None):
    kwargs = {
        "model": model,
        "messages": messages,
        "stream": True,
        "reasoning_effort": "high",
        "temperature": 1.0,
        "top_p": 1.0,
        # min_p is a vLLM extension, so it goes through extra_body.
        "extra_body": {"min_p": 0.005},
    }
    if tools is not None:
        kwargs["tools"] = tools
        kwargs["tool_choice"] = "auto"

    stream = client.chat.completions.create(**kwargs)
    reasoning_parts = []
    content_parts = []
    tool_calls = {}

    for chunk in stream:
        delta = chunk.choices[0].delta

        reasoning = getattr(delta, "reasoning", None)
        if reasoning:
            reasoning_parts.append(reasoning)
            print(reasoning, end="", flush=True)

        content = getattr(delta, "content", None)
        if content:
            content_parts.append(content)
            print(content, end="", flush=True)

        for call in getattr(delta, "tool_calls", None) or []:
            slot = tool_calls.setdefault(
                call.index,
                {
                    "id": call.id,
                    "type": "function",
                    "function": {"name": "", "arguments": ""},
                },
            )
            if call.id:
                slot["id"] = call.id
            if call.function:
                if call.function.name:
                    slot["function"]["name"] = call.function.name
                if call.function.arguments:
                    slot["function"]["arguments"] += call.function.arguments

    return "".join(reasoning_parts), "".join(content_parts), list(tool_calls.values())


_, _, tool_calls = stream_chat(messages, tools)

messages.append({"role": "assistant", "tool_calls": tool_calls})

for call in tool_calls:
    args = json.loads(call["function"]["arguments"])
    result = get_weather(**args)
    messages.append(
        {
            "role": "tool",
            "tool_call_id": call["id"],
            "name": call["function"]["name"],
            "content": result,
        }
    )

stream_chat(messages)
```

</details>

## Changelog

- December 17, 2026: Initial release of Mistral 5 Flash Preview.

## Ethical Considerations

### Risk Mitigations

Mistral 5 Flash Preview uses the same safety post-training approach as our previous releases. Preliminary evaluations show refusal rates of 97.7% to 100% on malicious cyber request benchmarks (StrongREJECT, JailbreakBench, and AgentHarm cyber subsets)

External red teaming is ongoing, and we will publish results when they are available.

### Known Limitations

Preliminary evaluations show the model is not best in class on offensive cyber capabilities. Like all language models, Mistral 5 Flash Preview can produce inaccurate or fabricated information, may underperform on languages beyond its supported set, and can be sensitive to prompt formatting.

### Failure Modes

The model may hallucinate facts, misclassify edge-case inputs, or produce unreliable output on tasks that require current information beyond its training data. Agentic workflows should include human review for high-impact actions.

## Model Provenance

- Pretrained from scratch with no base model, using a two-phase 70/30 data curriculum totaling 30T tokens (21T + 9T) at a sequence length of 8,192.
- Pretraining data mix of 91.31% Mistral and 8.69% NVIDIA data, jointly pretrained with NVIDIA through the Nemotron Coalition.
- Mixture-of-experts architecture with 92 sublayers, 512 routed experts (top-10) plus a shared expert, shortcut MoE, multi-token prediction trained from scratch, and a GDP linear-attention hybrid.
- Trained with the Muon optimizer (AdamW for the GDP router) at MXFP8 precision.
- Pretraining ran on the NVIDIA DSX AI Factory Platform.
- Post-training follows the same alignment and safety approach as our previous releases.

## License

Mistral 5 Flash Preview is released under the Mistral 5 Ecosystem Open-Weight License, a modified version of the MIT license for commercial and non-commercial use. Operating a Model-as-a-Service business or use by organizations with annual revenue above $1B (or the equivalent in other currencies) requires a separate agreement with Mistral.

*You must not use this model in a manner that infringes, misappropriates, or otherwise violates any third party’s rights, including intellectual property rights.*
