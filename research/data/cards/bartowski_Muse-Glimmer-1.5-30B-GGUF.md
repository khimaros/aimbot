---
quantized_by: bartowski
pipeline_tag: image-text-to-text
base_model: meta-models/Muse-Glimmer-1.5-30B
license: apache-2.0
base_model_relation: quantized
---

## Llamacpp imatrix Quantizations of Muse-Glimmer-1.5-30B by meta-models

Using <a href="https://github.com/ggml-org/llama.cpp/">llama.cpp</a> release <a href="https://github.com/ggml-org/llama.cpp/releases/tag/b13436">b13436</a> for quantization.

Original model: https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B

<p>A vision-language chat model from Meta Superintelligence Labs built on the Muse Glimmer 1.0 architecture, with a perception encoder for images and video, intended for agentic workflows, tool use and coding. Video input is not merged across frames: the vision projector takes single frames, so video reaches the model as separate images. <em>(AI generated)</em></p>

**Model details:**
- Parameter count: 30B (source checkpoint)
- Input support: text, image (with mmproj file) - [details](#multimodal)
- Speculative decoding: yes (dflash draft model) - [details](#speculative-decoding)
- imatrix: yes - [details](#imatrix)

[How to run](#how-to-run)

## Prompt format

```
<|begin_of_text|><|start|>system<|message|>You are an open source large language model trained by Meta Superintelligence Labs

Knowledge cutoff: 2026-02-28.

Current date: 2026-12-18.

{system_prompt}

Reasoning strength: 512.

Use the appropriate recipient for each message:

- "self": private reasoning and tool planning.
- "commentary": user-visible intermediate updates while the assistant will continue working, including messages sent to the user before or between tool calls.
- "user": messages that end the assistant turn, such as a completed response or clarification question that waits for the user's reply; do not use for pre-tool updates or partial responses.

# Valid recipients: "self", "commentary", "user".<|eot|><|start|>user<|message|>{prompt}<|eot|><|start|>assistant
```

<details><summary>Prompt format with tool definitions</summary>

```
<|begin_of_text|><|start|>system<|message|>You are an open source large language model trained by Meta Superintelligence Labs

Knowledge cutoff: 2026-02-28.

Current date: 2026-12-18.

{system_prompt}

In this environment you have access to a set of tools you can use to answer the user's question.

You can invoke a function by writing a "<atem:function_calls>" block like the following:
<atem:function_calls>
<atem:invoke name="$FUNCTION_NAME">
<atem:parameter name="$PARAMETER_NAME">$PARAMETER_VALUE</atem:parameter>
...
</atem:invoke>
</atem:function_calls>

String and scalar parameters should be specified as is, while lists and objects should use JSON format. Note that spaces for string values are not stripped. The output is not expected to be valid XML and is parsed with regular expressions.
Here are the functions available in JSONSchema format:
// Tool metadata
{"name": "", "description": ""}
// Function schemas
{"name": "get_stock_price", "description": "Get the current stock price", "parameters": {"type": "object", "properties": {"symbol": {"type": "string", "description": "The stock symbol, e.g. AAPL, GOOG"}}, "required": ["symbol"], "additionalProperties": false}}

Here are examples of how to call functions in the tool set. To make parallel tool calls, emit each call as its own message (one tool call per message) in consecutive messages, as shown below:
(If the tool namespace is not specified, invoke the function directly as `example_function_name_1` rather than `example_tool_name_1.example_function_name_1`)

to=example_tool_name_1.example_function_name_1

<atem:function_calls>
<atem:invoke name="example_tool_name_1.example_function_name_1">
<atem:parameter name="example_parameter_1">value_1</atem:parameter>
</atem:invoke>
</atem:function_calls>

to=example_tool_name_2.example_function_name_2

<atem:function_calls>
<atem:invoke name="example_tool_name_2.example_function_name_2">
<atem:parameter name="example_parameter_2">This is the value for the second parameter
that can span
"multiple" lines
</atem:parameter>
<atem:parameter name="example_parameter_3">value_3</atem:parameter>
</atem:invoke>
</atem:function_calls>

Tool Use Constraints:
You can only invoke one tool call in a single message. To invoke multiple tools in parallel, emit them across separate messages in the same assistant turn, one per message.

Reasoning strength: 512.

Use the appropriate recipient for each message:

- "self": private reasoning and tool planning.
- "commentary": user-visible intermediate updates while the assistant will continue working, including messages sent to the user before or between tool calls.
- "tool" or "[tool name]": the name of the tool to call.
- "user": messages that end the assistant turn, such as a completed response or clarification question that waits for the user's reply; do not use for pre-tool updates or partial responses.

# Valid recipients: "self", "commentary", "[func_name] (e.g., get_stock_price)", "user".<|eot|><|start|>user<|message|>{prompt}<|eot|><|start|>assistant
```

</details>

**Don't know which to choose?** Grab [Q4_K_M](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q4_K_M.gguf) (17.31GB) - usually a good mix of size and performance. Download instructions available [here](#downloading-using-the-hugging-face-cli)

## Available files:

| Filename | Quant type | File Size | Description |
| -------- | ---------- | --------- | ----------- |
| [Muse-Glimmer-1.5-30B-bf16.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/tree/main/Muse-Glimmer-1.5-30B-bf16) | bf16 | 55.73GB ✂️ | Full BF16 weights. |
| [Muse-Glimmer-1.5-30B-Q8_0.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q8_0.gguf) | Q8_0 | 29.61GB | Extremely high quality, generally unneeded but max available quant. |
| [Muse-Glimmer-1.5-30B-Q6_K_L.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q6_K_L.gguf) | Q6_K_L | 24.07GB | Uses Q8_0 for embed and output weights. Very high quality, near perfect, *recommended*. |
| [Muse-Glimmer-1.5-30B-Q6_K.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q6_K.gguf) | Q6_K | 23.41GB | Very high quality, near perfect, *recommended*. |
| [Muse-Glimmer-1.5-30B-Q5_K_M.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q5_K_M.gguf) | Q5_K_M | 20.11GB | High quality, *recommended*. |
| [Muse-Glimmer-1.5-30B-Q5_K_S.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q5_K_S.gguf) | Q5_K_S | 19.44GB | High quality, *recommended*. |
| [Muse-Glimmer-1.5-30B-Q4_K_L.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q4_K_L.gguf) | Q4_K_L | 18.30GB | Uses Q8_0 for embed and output weights. Good quality, *recommended*. |
| [Muse-Glimmer-1.5-30B-Q4_1.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q4_1.gguf) | Q4_1 | 17.83GB | Legacy format, similar performance to Q4_K_S but with improved tokens/watt on Apple silicon. |
| [Muse-Glimmer-1.5-30B-Q4_K_M.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q4_K_M.gguf) | Q4_K_M | 17.31GB | Good quality, default size for most use cases, *recommended*. |
| [Muse-Glimmer-1.5-30B-Q4_K_S.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q4_K_S.gguf) | Q4_K_S | 16.32GB | Slightly lower quality with more space savings, *recommended*. |
| [Muse-Glimmer-1.5-30B-Q4_0.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q4_0.gguf) | Q4_0 | 16.27GB | Legacy format, kept for compatibility with older tools. |
| [Muse-Glimmer-1.5-30B-IQ4_NL.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-IQ4_NL.gguf) | IQ4_NL | 16.24GB | Similar to IQ4_XS, but slightly larger. |
| [Muse-Glimmer-1.5-30B-IQ4_XS.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-IQ4_XS.gguf) | IQ4_XS | 15.44GB | Decent quality, smaller than Q4_K_S with similar performance, *recommended*. |
| [Muse-Glimmer-1.5-30B-Q3_K_L.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q3_K_L.gguf) | Q3_K_L | 14.78GB | Lower quality but usable, good for low RAM availability. |
| [Muse-Glimmer-1.5-30B-Q3_K_M.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q3_K_M.gguf) | Q3_K_M | 13.96GB | Low quality. |
| [Muse-Glimmer-1.5-30B-IQ3_M.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-IQ3_M.gguf) | IQ3_M | 13.11GB | Medium-low quality, new method with decent performance comparable to Q3_K_M. |
| [Muse-Glimmer-1.5-30B-Q3_K_S.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q3_K_S.gguf) | Q3_K_S | 12.79GB | Low quality, *not* recommended. |
| [Muse-Glimmer-1.5-30B-IQ3_XS.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-IQ3_XS.gguf) | IQ3_XS | 12.32GB | Lower quality, new method with decent performance, slightly better than Q3_K_S. |
| [Muse-Glimmer-1.5-30B-IQ3_XXS.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-IQ3_XXS.gguf) | IQ3_XXS | 11.55GB | Lower quality, new method with decent performance, comparable to Q3 quants. |
| [Muse-Glimmer-1.5-30B-Q2_K.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-Q2_K.gguf) | Q2_K | 11.04GB | Very low quality but surprisingly usable. |
| [Muse-Glimmer-1.5-30B-IQ2_M.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-IQ2_M.gguf) | IQ2_M | 10.66GB | Relatively low quality, uses SOTA techniques to be surprisingly usable. |
| [Muse-Glimmer-1.5-30B-IQ2_S.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-IQ2_S.gguf) | IQ2_S | 10.04GB | Low quality, uses SOTA techniques to be usable. |
| [Muse-Glimmer-1.5-30B-IQ2_XS.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-IQ2_XS.gguf) | IQ2_XS | 9.58GB | Low quality, uses SOTA techniques to be usable. |
| [Muse-Glimmer-1.5-30B-IQ2_XXS.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-IQ2_XXS.gguf) | IQ2_XXS | 8.92GB | Very low quality, uses SOTA techniques to be usable. |

Download a specific file:

```
hf download bartowski/Muse-Glimmer-1.5-30B-GGUF --include "Muse-Glimmer-1.5-30B-Q4_K_M.gguf" --local-dir ./
```

## Downloading using the Hugging Face CLI

<details>
  <summary>Click to view download instructions</summary>

First, make sure you have the Hugging Face CLI installed:

```
pip install -U "huggingface_hub[cli]"
```

Download a specific file:

```
hf download bartowski/Muse-Glimmer-1.5-30B-GGUF --include "Muse-Glimmer-1.5-30B-Q4_K_M.gguf" --local-dir ./
```

The files marked ✂️ in the table above are stored as multiple parts in a folder. To download all the parts to a local folder, run:

```
hf download bartowski/Muse-Glimmer-1.5-30B-GGUF --include "Muse-Glimmer-1.5-30B-bf16/*" --local-dir ./
```

You can either specify a new local-dir (Muse-Glimmer-1.5-30B-bf16) or download them all in place (./)

</details>

## How to run

These quants run with [llama.cpp](https://github.com/ggml-org/llama.cpp) - installable in one line via [llama.app](https://llama.app/):

```
curl -LsSf https://llama.app/install.sh | sh
llama-server -hf bartowski/Muse-Glimmer-1.5-30B-GGUF:Q4_K_M
```

llama-server includes a built-in chat web UI, served at http://localhost:8080 by default.

These quants were made with llama.cpp release b13436 - if this model's architecture is newly supported, you'll need that release or newer to run them.

They also work in: [LM Studio](https://lmstudio.ai/) · [koboldcpp](https://github.com/LostRuins/koboldcpp) · [ramalama](https://github.com/containers/ramalama) · [Jan AI](https://www.jan.ai/) · [Text Generation Web UI](https://github.com/oobabooga/text-generation-webui) · [LoLLMs](https://github.com/ParisNeo/lollms) · [Atomic Chat](https://atomic.chat/)

## Multimodal

This model supports image input. Alongside the quants, this repo includes the multimodal projector files [mmproj-Muse-Glimmer-1.5-30B-bf16.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/mmproj-Muse-Glimmer-1.5-30B-bf16.gguf) and [mmproj-Muse-Glimmer-1.5-30B-f16.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/mmproj-Muse-Glimmer-1.5-30B-f16.gguf), which pair with any quant above.

llama.cpp downloads the mmproj automatically when using `-hf` as shown above; if you're loading files manually, pass it with `--mmproj`.

## Speculative decoding

This repo includes a DFlash draft model, converted from [meta-models/Muse-Glimmer-1.5-30B-assistant](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B-assistant) and shipped here as the `dflash-` prefixed files: [dflash-Muse-Glimmer-1.5-30B-bf16.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/dflash-Muse-Glimmer-1.5-30B-bf16.gguf), [dflash-Muse-Glimmer-1.5-30B-Q8_0.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/dflash-Muse-Glimmer-1.5-30B-Q8_0.gguf), [dflash-Muse-Glimmer-1.5-30B-Q4_0.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/dflash-Muse-Glimmer-1.5-30B-Q4_0.gguf).

To use it, add `--spec-type draft-dflash` to the llama-server command shown above - llama.cpp finds the draft in this repo by its filename and downloads it alongside the quant:

```
llama-server -hf bartowski/Muse-Glimmer-1.5-30B-GGUF:Q4_K_M --spec-type draft-dflash
```

If you're loading files manually, download one of the `dflash-` files (Q8_0 recommended) and pass it with `-md` - llama.cpp detects the speculative decoding type from the file's metadata, so no extra flags are needed:

```
-md dflash-Muse-Glimmer-1.5-30B-Q8_0.gguf
```

## imatrix

All quants made using imatrix option, with a calibration corpus rendered through this model's own chat template. The corpus pairs plain prose with tool-calling and reasoning conversations ([corpus source data](https://gist.github.com/bartowski1182/e26453c0404e24eb317543ec5360f87a)), encoded exactly as this model sees them at inference and processed with `--parse-special`, so chat-format special tokens contribute to the importance matrix. The corpus rendered for this model is included in this repo: [Muse-Glimmer-1.5-30B-calibration-v6.txt](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-calibration-v6.txt). The imatrix is available here: [Muse-Glimmer-1.5-30B-imatrix.gguf](https://huggingface.co/bartowski/Muse-Glimmer-1.5-30B-GGUF/blob/main/Muse-Glimmer-1.5-30B-imatrix.gguf).

<details>
<summary>Calibration render details</summary>

```json
{
  "recipe": "calibration-v6",
  "encoder": "chat_template",
  "library_versions": {
    "transformers": "5.20.2",
    "tokenizers": "0.23.3",
    "tiktoken": "0.14.0",
    "blobfile": "3.3.0",
    "huggingface_hub": "1.31.0"
  },
  "chunk_size": 512,
  "prose_chunks": 208,
  "tool_chunks": 459,
  "total_chunks": 667,
  "n_conversations": 137,
  "conversation_token_lengths": [
    957,
    1953,
    1666,
    1893,
    1564,
    1767,
    3616,
    1235,
    1648,
    1787,
    1450,
    2417,
    1259,
    1668,
    3238,
    1651,
    1491,
    1367,
    1124,
    1067,
    1727,
    1496,
    1830,
    1551,
    2296,
    1836,
    2081,
    1361,
    1855,
    2014,
    1973,
    1597,
    1670,
    1404,
    1146,
    2095,
    1973,
    1521,
    867,
    2225,
    1658,
    1512,
    1769,
    2418,
    2506,
    1743,
    1933,
    1314,
    3396,
    1432,
    3323,
    1163,
    1442,
    1422,
    991,
    1082,
    2833,
    1347,
    1469,
    1453,
    1651,
    1531,
    1382,
    1638,
    1535,
    1923,
    1349,
    1916,
    2542,
    1225,
    469,
    1506,
    3683,
    3184,
    1086,
    1373,
    1467,
    1515,
    1736,
    1458,
    1604,
    1231,
    1618,
    1495,
    1673,
    1965,
    1773,
    2452,
    1272,
    1092,
    3210,
    762,
    1770,
    2039,
    2277,
    1556,
    1029,
    1671,
    1179,
    2089,
    2266,
    2152,
    1232,
    1460,
    1441,
    3304,
    1118,
    1159,
    1166,
    1776,
    1434,
    1907,
    1144,
    488,
    447,
    3070,
    1474,
    1496,
    1999,
    2478,
    3148,
    3130,
    1245,
    1368,
    1226,
    1413,
    1642,
    1445,
    1224,
    1785,
    1203,
    1095,
    2165,
    1411,
    1299,
    1763,
    1864
  ]
}
```

</details>

## Embed/output weights

Some of these quants (Q3_K_XL, Q4_K_L etc) are the standard quantization method with the embeddings and output weights quantized to Q8_0 instead of what they would normally default to.

## ARM/AVX information

llama.cpp automatically "repacks" weights into an interleaved layout at load time for faster inference on ARM and AVX machines - details in [this PR](https://github.com/ggml-org/llama.cpp/pull/9921). This once required downloading special Q4_0_4_4/4_8/8_8 files; those are long gone. Online repacking now covers Q4_0, IQ4_NL, and most K-quants, so no special quant choice is needed for CPU inference.

## Which file should I choose?

<details>
  <summary>Click here for details</summary>

An older (early 2024) but still useful write-up with charts comparing quant performances is provided by Artefact2 [here](https://gist.github.com/Artefact2/b5f810600771265fc1e39442288e8ec9)

The first thing to figure out is how big a model you can run. To do this, you'll need to figure out how much RAM and/or VRAM you have.

If you want your model running as FAST as possible, you'll want to fit the whole thing on your GPU's VRAM. Aim for a quant with a file size 1-2GB smaller than your GPU's total VRAM.

If you want the absolute maximum quality, add both your system RAM and your GPU's VRAM together, then similarly grab a quant with a file size 1-2GB Smaller than that total.

Hugging Face can also do this math for you: add your hardware in your [Local Apps settings](https://huggingface.co/settings/local-apps) and the model page will show which files fit.

Next, you'll need to decide if you want to use an 'I-quant' or a 'K-quant'.

If you don't want to think too much, grab one of the K-quants. These are in format 'QX_K_X', like Q5_K_M.

If you want to get more into the weeds, you can check out this extremely useful feature chart:

[llama.cpp feature matrix](https://github.com/ggml-org/llama.cpp/wiki/Feature-matrix)

But basically, if you're aiming for below Q4, and you're running cuBLAS (Nvidia) or rocBLAS (AMD), you should look towards the I-quants. These are in format IQX_X, like IQ3_M. These are newer and offer better performance for their size.

These I-quants can also be used on CPU, but will be slower than their K-quant equivalent, so speed vs performance is a tradeoff you'll have to decide.

</details>

## Credits

Thank you kalomaze and Dampf for assistance in creating the imatrix calibration dataset.

Thank you ZeroWw for the inspiration to experiment with embed/output.

Want to support my work? Visit my ko-fi page here: https://ko-fi.com/bartowski
