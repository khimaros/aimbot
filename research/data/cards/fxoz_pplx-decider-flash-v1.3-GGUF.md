---
license: apache-2.0
base_model: perplexity-ai/pplx-decider-flash-v1.3
base_model_relation: quantized
pipeline_tag: text-classification
tags:
  - gguf
  - llama.cpp
  - classification
  - multimodal
  - decider
---

# Perplexity Decider Flash v1.3 — Q4_K_M GGUF

Community conversion by [fxoz](https://huggingface.co/fxoz) of [Perplexity's pplx-decider-flash-v1.3](https://huggingface.co/perplexity-ai/pplx-decider-flash-v1.3), based on Qwen3.5-4B. Perplexity trained the source model; this release converts and quantizes it for llama.cpp. It is not an official Perplexity release.

This is a **decision/classification model**. It returns probabilities for supplied choices, yes/no questions (`noul`), and ordered scores. Use llama.cpp's **`/v1/systemone` endpoint**, rather than a chat-completions endpoint.

| File | Size | Purpose |
| --- | ---: | --- |
| `pplx-decider-flash-v1.3-Q4_K_M.gguf` | 3.55 GiB | Calibrated Q4_K_M backbone with F16 output matrix |
| `mmproj-pplx-decider-flash-v1.3-F16.gguf` | 0.63 GiB | F16 vision projector; optional for text |

Most quantized tensors use Q4_K, with selected tensors in Q6_K. The output matrix stays in F16. The native 255-row decision head is expanded into its corresponding vocabulary rows, with zeros elsewhere. Keeping that expanded matrix in F16 increases file size; the overall weight storage is about 6.29 bits per weight. See `manifest.json` for exact sizes, tensor types, hashes, and provenance.

## Run locally

Install a llama.cpp build supporting Qwen3.5, noncausal full attention, and the `pplx-decider` decision endpoint. The tested runtime is **0.9.0-dev, build 12182, commit `fd27b2034`**, on Windows x86-64, with Vulkan on an AMD RX 6750 XT and CPU inference on a Ryzen 5 5600X. Other builds and applications have not been validated. The Python launcher is portable, but Linux and macOS execution have not been tested.

With the repository files downloaded together, open a terminal in this folder:

```sh
python run_server.py
```

It listens at `http://127.0.0.1:8080`. Python 3.10+ and llama.cpp on PATH are sufficient; the runtime helpers require no third-party Python packages. If needed, specify `--executable /path/to/llama-server` (or `/path/to/llama`).

Useful options:

```sh
python run_server.py --cpu --no-vision
python run_server.py --port 8081 --context 8192
```

On Windows, `./start-decider.ps1` is an alternative launcher, with `-Port`, `-Context`, `-Cpu`, and `-NoVision` options. Stop the server with Ctrl+C.

In another terminal, run:

```sh
python demo.py
```

Or use the included client:

```python
from decider_client import decide

response = decide({
    "state": "The integration fails with a 401 after rotating our API key.",
    "questions": {
        "route": {
            "type": "choice",
            "instructions": "Which team should handle this request?",
            "criteria": {
                "billing": "Charges and refunds",
                "support": "Technical integration errors",
                "sales": "Buying a product",
            },
        },
    },
})
print(response["answers"]["route"])
```

For a different port, pass `url="http://127.0.0.1:8081"` to `decide`. For images, add `"images": ["picture.png"]` to the request. Data URLs also work; PIL images require Pillow. The client preserves the original Python JSON serialization, optional-instruction defaults, and special-token escaping. Keep `special_tokens.json` beside `decider_client.py`.

Equivalent direct llama.cpp command (add `serve` after `llama` if using the unified executable):

```sh
llama-server -m pplx-decider-flash-v1.3-Q4_K_M.gguf --mmproj mmproj-pplx-decider-flash-v1.3-F16.gguf --host 127.0.0.1 --port 8080 -ngl 99 -np 1 -c 4096 -b 4096 -ub 4096 --cache-ram 0
```

## Compatibility and limits

- **Keep `-np 1`.** The tested runtime otherwise attempts causal prefix sharing for this decision type. Questions here must be evaluated independently.
- Full attention is **noncausal**; linear attention remains causal. The entire prompt must fit in a single physical batch. Increase `-c`, `-b`, and `-ub` together; the launchers do this automatically. The default is 4096 tokens. Input beyond that configured limit is not supported by this setup.
- This package uses the source runtime's default **`separate` mode**. `isolated` mode is unsupported.
- The separate **Locate span-extraction adapter is unsupported**. The Python client rejects Locate requests.
- The tested stock server accepts 1–255 choice options and 2–10 score levels. `noul` returns P(true).
- There is no verified compatibility claim for Ollama, LM Studio, or generic GGUF chat interfaces.
- Quantization and backend arithmetic can change close decisions and probability calibration. Evaluate thresholds on your own workload.

## Validation

Compared with the official source runtime loaded as FP32 on CPU. These are **small synthetic smoke tests**, not a representative accuracy benchmark.

| Configuration | Top-answer agreement | Mean absolute option-probability error | Maximum absolute error |
| --- | ---: | ---: | ---: |
| F16 GGUF, Vulkan, text | 27/27 | 0.000666 | 0.006094 |
| Calibrated Q4_K_M, Vulkan, text | 27/27 | 0.003715 | 0.064618 |
| Calibrated Q4_K_M, Vulkan, images | 2/2 | 0.000056 | 0.000159 |
| Calibrated Q4_K_M, CPU, text | 26/27 | 0.003780 | 0.059516 |

Probability errors use the 0–1 scale. The CPU mismatch is a near-boundary noul result: 0.4670 in the reference versus 0.5265 on CPU. Text tests cover multi-question requests, choices, scores, noul, Unicode, JSON state, special-token escaping, trailing whitespace, and a 40-option request. The image test uses one synthetic two-color image and two questions; it does not measure general vision quality.

The adapted prompt matched the official token IDs for all 27 text questions. All 15 text requests and the image request matched reference input-token usage. Additional checks confirmed repeated-call stability, question-order independence, single versus multi-question consistency, and acceptance of 255 options. See `validation/` for fixtures and results. The release preparation check also reruns text and image comparisons from this standalone folder.

To rerun comparisons with a local server:

```sh
python validation/validate.py compare --output text-comparison.json
python validation/validate.py compare --reference validation/reference-images.json --output image-comparison.json
```

## Provenance and rebuilding

Source revision: `d06fb3f2d97e0a52325a0d463c450cf0338f44fe` of `perplexity-ai/pplx-decider-flash-v1.3`.

Converter revision: `b79696f1f556cb30b0c184838115007d929baca8` of `ggml-org/llama.cpp`.

The wrapper replaces the older Decider prompt with the exact protocol-v4 chunked prompt, writes noncausal full-attention metadata, and disables converter tensor fusions absent from the tested runtime. The upstream converter checkout and source checkpoint are not modified.

Importance statistics were collected from 25 synthetic calibration requests, separate from the validation fixtures, using the native noncausal FP32 runtime. The statistics cover 248 linear weight tensors. Linear-attention output-feature statistics are reordered to match the GGUF tensor conversion. The saved importance matrix and requests are included in `reproduce/`.

See [reproduce/README.md](reproduce/README.md) for the rebuild procedure. No original Safetensors weights, development environment, or compiler checkout is needed to run this release.

## Integrity and license

```sh
python verify_checksums.py
```

`SHA256SUMS` covers the uploaded package files, excluding itself. License: Apache-2.0, retained from the upstream model. See `LICENSE` and `NOTICE`. The modifications and added packaging scripts are supplied under Apache-2.0 as part of this community conversion. The source model's intended uses and limitations still apply; consult its model card.
