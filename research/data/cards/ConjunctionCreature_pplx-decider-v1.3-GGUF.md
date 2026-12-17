---
license: apache-2.0
license_link: https://huggingface.co/perplexity-ai/pplx-decider-v1.3/blob/1e8da83870a39a7213293b152d895c69ca8182e1/LICENSE
base_model: perplexity-ai/pplx-decider-v1.3
base_model_relation: quantized
library_name: gguf
pipeline_tag: text-classification
language:
  - en
tags:
  - gguf
  - gufo
  - decider
---

# pplx-decider-v1.3 GGUF

> **Runs only with [gufo](https://github.com/gufo-org/gufo) and the
> [pplx-decider gufo extension](https://github.com/ConjunctionCreature/pplx-decider-gufo-extension).** Stock llama.cpp won't run these
> files: the model reads its text in both directions and answers through a
> decision head, not by writing text.

[perplexity-ai/pplx-decider-v1.3](https://huggingface.co/perplexity-ai/pplx-decider-v1.3), converted to GGUF. It answers `noul`, `choice`,
`score` and `locate` questions about a text, with or without pictures.
This is an unofficial conversion, not made or endorsed by Perplexity.

## Quick start

With the extension installed:

```sh
gufo model install pplx-decider-v1.3
gufo serve decision --model pplx-decider-v1.3 --decider-mode isolated
```

The install also fetches the vision file and the `locate-span` folder.
The extension's README says how to install it and ask a question.

## Files

| File | Size | What it is |
|---|---|---|
| `pplx-decider-v1.3-Q8_0-bf16out.gguf` | 29.8 GB | The model: 8-bit layers, 16-bit output layer |
| `mmproj-pplx-decider-v1.3-BF16.gguf` | 0.93 GB | The vision file, for pictures (`--mmproj`) |

`locate` questions also need the [`locate-span` folder](https://huggingface.co/perplexity-ai/pplx-decider-v1.3/tree/1e8da83870a39a7213293b152d895c69ca8182e1/locate-span)
from Perplexity's own repository. We don't copy it here: `gufo model install`
fetches it from there, pinned to revision `1e8da83870a39a7213293b152d895c69ca8182e1`.

The other size: [ConjunctionCreature/pplx-decider-flash-v1.3-GGUF](https://huggingface.co/ConjunctionCreature/pplx-decider-flash-v1.3-GGUF),
the small model of the family.

## How close it comes

Answers are checked against Perplexity's own code on the extension's test
requests. Answers and refusals match; some numbers differ by a few
hundredths. The extension's [fidelity notes](https://github.com/ConjunctionCreature/pplx-decider-gufo-extension/blob/main/docs/fidelity.md)
have the details. Perplexity's model card, including its limits, still applies.

## Conversion

Converted from `perplexity-ai/pplx-decider-v1.3` at revision `1e8da83870a39a7213293b152d895c69ca8182e1`: the weights in 8-bit
(Q8_0), the output layer in 16-bit (BF16). Built with help from AI agents.

## License

Apache License 2.0, the same as Perplexity's weights. `NOTICE` carries
Perplexity's notice and says what we changed.
