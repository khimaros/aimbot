---
license: apache-2.0
library_name: llama.cpp
tags:
- language
- granite-5.0
- gguf
base_model:
- ibm-granite/granite-speech-5.0-2b
---

### granite-speech-5.0-2b (GGUF)

> [!NOTE]
> This repository contains models that have been converted to the GGUF format with various quantizations from an IBM Granite base model.
>
> Please reference the base model's full model card here:
> https://huggingface.co/ibm-granite/granite-speech-5.0-2b

### Running with llama.cpp

The examples below use the `Q8_0` quantization (`granite-speech-5.0-2b-Q8_0.gguf`) together with the audio projector model (`mmproj-model-f16.gguf`) from this repository. See the [llama.cpp documentation](https://github.com/ggml-org/llama.cpp) for complete usage and options, including the [`llama cli`](https://github.com/ggml-org/llama.cpp/blob/master/tools/cli/README.md) and [`llama serve`](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md) flag references.

The sample audio file `OSR_us_000_0010_8k.wav` is from the [Open Speech Repository](https://www.voiptroubleshooter.com/open_speech/american.html), published by [voiptroubleshooter.com](https://www.voiptroubleshooter.com/).

**example: llama cli**

```bash
llama cli -m granite-speech-5.0-2b-Q8_0.gguf --mmproj mmproj-model-f16.gguf --audio OSR_us_000_0010_8k.wav -p "Transcribe this audio file." --single-turn
```

Example output:

```
the birch canoe slid on the smooth planks glue the sheet to the dark blue background it is easy to tell the depth of a well these days a chicken leg is a rare dish rice is often served in round bowls the juice of lemons makes fine punch the box was thrown beside the parked truck the hogs were fed chopped corn and garbage four hours of steady work faced us a large size in stockings is hard to sell
```

---

**example: llama serve using OpenAI API**

1. Start llama serve with the speech model and projector model

```bash
llama serve -m granite-speech-5.0-2b-Q8_0.gguf \
  --mmproj mmproj-model-f16.gguf \
  --port 8080
```

2. Base64 encode the audio file

```bash
AUDIO_B64=$(base64 < OSR_us_000_0010_8k.wav | tr -d '\n')

cat > request.json <<EOF
{
  "messages": [
    {
      "role": "user",
      "content": [
        { "type": "input_audio", "input_audio": { "data": "${AUDIO_B64}", "format": "wav" } },
        { "type": "text", "text": "Transcribe this audio file." }
      ]
    }
  ]
}
EOF
```

3. Send the audio file to the llama serve /v1/chat/completions endpoint

The audio is sent base64-encoded inside an `input_audio` content part, alongside the text prompt:

```bash
curl http://localhost:8080/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d @request.json
```

The response is a JSON message with the text transcript in the `choices[0].message.content` field. The relevant fields of the JSON response are shown here:

```json
{
  "choices": [
    {
      "finish_reason": "stop",
      "index": 0,
      "message": {
        "role": "assistant",
        "content": "the birch canoes slid on the smooth planks glued the sheet to the dark blue background ..."
      }
    }
  ],
  "model": "granite-speech-5.0-2b-Q8_0.gguf"
}
```

---

#### Build Information

- **llama.cpp build tag:** `b11669`
- **Transformers version:** `5.8.0`