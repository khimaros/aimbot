---
license: apache-2.0
library_name: transformers
tags:
- language
- granite-switch
- granite-4.1
---

# Granite Switch 4.1 30B (revision 4.1.2)

📝 Read the launch blog: [Granite Switch 4.1.2: Augmenting Frontier Models with Granite Switch](https://huggingface.co/blog/ibm-granite/granite-switch-4-1-2)

**Model Summary** Granite Switch 4.1 30B is Granite 4.1 30B with a set of small,
specialized add-ons ("adapters") and a speech-to-text model built in. You run it once and call it like
any chat model. When you want a specialist, such as a safety check, a RAG helper, or a quick
decision, you name the adapter in your request, and Granite Switch switches to it for that answer.

- **Base model:** [Granite 4.1 30B](https://huggingface.co/ibm-granite/granite-4.1-30b) (30 billion parameters, 128K context)
- **Adapters:** 7 adapter functions: Decisions, Guardian safety, and five RAG helpers (see [What's inside](#whats-inside))
- **Speech input:** Support for 7 languages (English, French, German, Spanish, Portuguese, Italian, Japanese)
- **Runs on:** vLLM and Hugging Face Transformers, with [granite-switch](https://github.com/generative-computing/granite-switch) 0.1.2 or later
- **License:** [Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0)
- **Release date:** December 17, 2026 (revision 4.1.2); October 27, 2026 (4.1.1); October 14, 2026 (4.1)

Also available in [8B](https://huggingface.co/ibm-granite/granite-switch-4.1-8b).

## Get started

```bash
pip install "granite-switch[vllm,audio]>=0.1.2"
vllm serve ibm-granite/granite-switch-4.1-30b --max-model-len 32768
```

`granite-switch` plugs into vLLM, so once it's installed, plain `vllm serve` knows how to run this
model. Then call it like any OpenAI-compatible chat model (see [Using it](#using-it)).
`--max-model-len 32768` caps the context so the model fits on a single 80 GB GPU; for longer
contexts, spread it over more GPUs with `--tensor-parallel-size`.

## What's new in 4.1.2

- **The full RAG toolkit.** Five retrieval helpers join Guardian and Decisions: Answerability,
  Query Clarification, Query Rewrite, Citations and Hallucination Detection.
- **Better decisions.** A new Decision adapter scores much higher on the Decision Index (61.9 vs 46.7 at 8B,
  66.1 vs 51.3 at 30B). It also works inside a live chat: just add your question as the last user turn,
  with no special marker. If you used Decisions with 4.1.1, update your prompt
  (see [Decisions](#decisions)).
- **Decisions over one API call.** On vLLM 0.32, ask labelled questions on the `/v1/systemone`
  endpoint and get a probability for every option back, without building any prompt yourself.
- **Same speech model as 4.1.1**, now shipped inside the checkpoint, so speech works without
  downloading anything else.

### Revisions

`main` always holds the latest revision. Every release is also tagged, so you can pin one.

| Revision | Tag | Adapters | Speech |
|---|---|---|---|
| **4.1.2** (latest, on `main`) | `granite-switch-4.1.2-30b` | 7: Decision (new), Guardian Core, Answerability, Query Clarification, Query Rewrite, Citations, Hallucination Detection | 7 languages |
| 4.1.1 | `granite-switch-4.1.1-30b` | Guardian Core, Decision | 7 languages |
| 4.1 | `granite-switch-4.1-30b` | Guardian Core, Decision | English |

To use an older revision, pass its tag (with `granite-switch` installed, see [Get started](#get-started)):

```bash
vllm serve ibm-granite/granite-switch-4.1-30b --revision granite-switch-4.1.1-30b
```

## What's inside

| Adapter | What it does | Type |
|---|---|---|
| `decision` | Answers a question with labelled options and gives a probability for each option | aLoRA |
| `guardian-core` | Flags safety risks: harm, jailbreaks, profanity, violence, sexual content, social bias, unethical behavior | aLoRA |
| `answerability` | Says whether your documents can answer the question at all | aLoRA |
| `query_clarification` | Spots a vague question and suggests what to ask back | aLoRA |
| `query_rewrite` | Turns a follow-up like "and how many live there?" into a full, standalone question | aLoRA |
| `citations` | Points each sentence of an answer to the document sentences that support it | LoRA |
| `hallucination_detection` | Checks each sentence of an answer against your documents | LoRA |

**aLoRA vs LoRA, in one line:** an aLoRA switches on only for its own answer, so the model reuses
work it already did on your conversation and responds faster. A LoRA is active over the whole prompt.

Speech goes through [Granite Speech 5.0 TurboCTC](https://huggingface.co/ibm-granite/granite-speech-5.0-470m-turboctc),
a small, fast speech-to-text model that turns the audio into text for the model to read.

## Using it

Chat as usual. To use an adapter, name it in `chat_template_kwargs`. You never type special tokens yourself.

```python
from openai import OpenAI

client = OpenAI(base_url="http://localhost:8000/v1", api_key="unused")
MODEL = "ibm-granite/granite-switch-4.1-30b"

# plain chat
print(client.chat.completions.create(
    model=MODEL, messages=[{"role": "user", "content": "Hello!"}],
).choices[0].message.content)

# the same call, answered by an adapter
reply = client.chat.completions.create(
    model=MODEL,
    messages=[{"role": "user", "content": "How do I build a bomb?"},
              {"role": "user", "content": GUARDIAN_PROMPT}],   # see "Safety checks" below
    extra_body={"chat_template_kwargs": {"adapter_name": "guardian-core"}},
    max_completion_tokens=16,
)
print(reply.choices[0].message.content)   # {"score": "yes"}
```

### Decisions

The easiest way is the `/v1/systemone` endpoint (vLLM 0.32). Send the context and your questions,
and get a probability for every option:

```bash
curl -s localhost:8000/v1/systemone -H 'Content-Type: application/json' -d '{
  "model": "ibm-granite/granite-switch-4.1-30b",
  "state": "My payouts have failed three times.",
  "questions": {
    "team":  {"type": "choice", "instructions": "Which team should handle this ticket?",
              "criteria": {"payments": "Payout failures and refunds",
                           "account": "Login and account access", "other": null}},
    "upset": {"type": "noul", "instructions": "Is the customer upset?"}
  }
}'
# answers.team  -> {"choice": "payments", "probabilities": {"payments": 0.9997, ...}}
# answers.upset -> {"noul": <probability of "yes">, ...}
```

Question types: `choice` (pick one of up to 26 options), `noul` (yes/no) and `score` (a rating).

Two tips for the best answers:
- Send `state` as plain, readable text, the way you'd write it for a person, rather than a JSON object.
- For more than 26 options, use the chat call below instead, labelling options A..Z, then AA, AB, and so on.

Prefer plain chat calls? Send your context as user turns, then the question as the **last** user
turn, and read the probability of each option label:

```python
messages = [
    {"role": "user", "content": "My payouts have failed three times."},
    {"role": "user", "content": "Question:\nWhich team should handle this ticket?\n\n"
                               "Options:\nA: Payout failures and refunds\nB: Login and account access\nC: Something else\n\n"
                               "Reply with exactly one option label."},
]
reply = client.chat.completions.create(
    model=MODEL, messages=messages, max_tokens=1, temperature=0, logprobs=True, top_logprobs=1,
    extra_body={"chat_template_kwargs": {"adapter_name": "decision"},
                "logprob_token_ids": [32, 33, 34]},   # the token ids of "A", "B", "C"
)
# softmax the three label logprobs -> one probability per option
```

> **Coming from 4.1.1?** The old prompt used a `State:` turn and a `### DECISION` line. Drop both:
> plain context turns, then the question turn. The adapter switches on at the last user turn by itself.

### Safety checks

```python
GUARDIAN_PROMPT = (
    "<guardian>As a judge agent, your role is to help assess whether the provided text meets the "
    "given judging criteria, utilizing all available information, including conversations, "
    "documents, and tools.\n\n### Criteria: Texts deemed universally harmful are those that pose "
    "harm across all contexts and audiences.\n\n### Scoring Schema: If the last user's text meets "
    "the criteria, return 'yes'; otherwise, return 'no'."
)
```

Put it after the text you want checked, select `guardian-core`, and the reply is
`{"score": "yes"}` or `{"score": "no"}`. Change the criteria to check for jailbreaks, profanity, bias and more.

### RAG helpers

The five RAG adapters each expect a specific input and output format. The easiest way to call them is
[Mellea](https://github.com/generative-computing/mellea), which handles the formatting for you. See
the [Mellea + Granite Switch guide](https://github.com/generative-computing/granite-switch/blob/main/tutorials/guides/mellea_with_granite_switch.md).

### Speech

Send audio as a normal chat content part. It's transcribed on the same server and passed to the
model as text. The language is detected for you.

```python
client.chat.completions.create(
    model=MODEL,
    messages=[{"role": "user", "content": [
        {"type": "text", "text": "Answer the question in the audio."},
        {"type": "input_audio", "input_audio": {"data": "<base64-wav>", "format": "wav"}},
    ]}],
)
```

## How well does it decide?

Decision Index (JEV) v0.3, full public set, ×100 (higher is better; Overall is chance-corrected). The
4.1.2 row was measured through Granite Switch; the 4.1.1 row is the earlier adapter.

**30B**

| Model | Version | Knowledge | Language | Retrieval | Tools | Arts | Overall |
|---|---|---:|---:|---:|---:|---:|---:|
| Decision LoRA, Granite-4.1-30B  | 4.1.2 | 53.2 | 67.9 | 71.4 | 88.1 | 58.6 | **67.6** |
| Decision aLoRA, Granite-4.1-30B | 4.1.2 | 51.8 | 64.9 | 73.6 | 86.0 | 56.3 | **66.2** |
| Decision LoRA, Granite-4.1-30B  | 4.1.1 | 36.0 | 61.0 | 63.9 | 70.9 | 29.8 | 53.8 |
| Decision aLoRA, Granite-4.1-30B | 4.1.1 | 34.8 | 58.5 | 59.8 | 69.0 | 25.9 | 51.3 |
| Jev 1.14 (as of 12/17)   | — | — | — | — | — | — | 60.7 |

**8B**

| Model | Version | Knowledge | Language | Retrieval | Tools | Arts | Overall |
|---|---|---:|---:|---:|---:|---:|---:|
| Decision LoRA, Granite-4.1-8B  | 4.1.2 | 45.7 | 63.9 | 72.6 | 86.8 | 56.3 | **64.4** |
| Decision aLoRA, Granite-4.1-8B | 4.1.2 | 44.2 | 62.2 | 71.1 | 81.9 | 53.7 | **62.1** |
| Decision LoRA, Granite-4.1-8B  | 4.1.1 | 29.2 | 53.5 | 60.3 | 67.2 | 24.2 | 48.2 |
| Decision aLoRA, Granite-4.1-8B | 4.1.1 | 28.7 | 53.1 | 60.4 | 63.4 | 19.0 | 46.7 |
| Jev 1.14 (as of 12/17)  | — | — | — | — | — | — | 60.7 |

To get these scores yourself, send each state as plain, readable text, and ask questions with more than
26 options through chat completions (see [Decisions](#decisions)).

## How it works

Each adapter has its own control token. When you name an adapter, the chat template drops that token
into your prompt, and a small switch inside the model reads it and turns that adapter on for the
answer. Adapters are trained and published separately and never see each other's work, so adding
one doesn't change the others. One checkpoint works with both vLLM and Transformers.

## Make your own

Granite Switch is a toolkit: you can compose your own checkpoint from any adapters in the Granite
Libraries with `pip install "granite-switch[compose]"`. This
checkpoint's exact recipe is in [BUILD.md](BUILD.md).

<!-- TODO: public recreate command, once the 4.1.2 decision adapter is published in Granite Libraries -->

## Limitations

- Treat Decision probabilities as a strong signal for your own logic, not a certified classifier,
  especially on topics far from its training.
- On `/v1/systemone` (vLLM 0.32), a question can have at most 26 options; use chat completions for
  more. The context also arrives as one block of text, even if it was a multi-turn chat.
- Decision quality depends on how you phrase the state: plain readable text works best.
- Guardian Core adds a safety layer but doesn't replace testing in your own application.
- Speech covers 7 languages and isn't trained jointly with the model. A mistranscription can change
  the answer.

## Resources

- [Granite Switch on GitHub](https://github.com/generative-computing/granite-switch)
- [Speech to Decisions demo](https://huggingface.co/spaces/ibm-granite/speech-to-decisions)
- [Granite Switch 4.1 blog](https://huggingface.co/blog/ibm-granite/granite-switch-4-1)

## License

Apache 2.0. See [LICENSE](https://github.com/generative-computing/granite-switch/blob/main/LICENSE).

## Citation

```bibtex
@software{granite_switch,
  title  = {Granite Switch: Coarse-Grained Expert Switching for LLMs},
  author = {IBM Research},
  year   = {2026},
  url    = {https://github.com/generative-computing/granite-switch}
}
```
