---
license: apache-2.0
pipeline_tag: image-text-to-text
base_model: meta-models/Muse-Glimmer-1.5-30B
tags:
- gguf
---

> **This repository: `Muse-Glimmer-1.5-30B-GGUF`.** GGUF files for llama.cpp: the INT4 model as Q4_K, the vision projector (`mmproj`) and the INT4 DFlash-2 drafter. All variants are in the [Muse Glimmer 1.5 collection](https://huggingface.co/collections/meta-models/muse-glimmer-15).

<!-- getting-started:start -->
> **Temporary getting started guide:** Until native Muse Glimmer 1.5 support lands in upstream engines, see the [Muse Glimmer 1.5 Getting Started guide](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B/blob/main/GETTING_STARTED.md) to set up and run the model.
<!-- getting-started:end -->

# Muse Glimmer 1.5 Model Card

**Authors:** Meta Superintelligence Labs

**Model Release Date:** December 2026

**License:** [Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0)

Muse Glimmer 1.5  is a 30-billion-parameter causal language model with a dedicated perception encoder, designed for agentic workflows and coding, with an emphasis on efficient local deployment. Built on the Muse Glimmer 1.0 architecture, it delivers stronger agentic and coding capabilities, more efficient reasoning, longer context handling, and faster local inference, without increasing model size.

- **Stronger agentic and coding capabilities:** Muse Glimmer 1.5 more effectively completes complex coding and multi-step, agentic tasks.
- **More efficient reasoning and tool use:** It handles complex tasks with shorter reasoning traces and more concise tool-call sequences, effectively reducing computational overhead.
- **Better long-context handling:** Support for 1M+ tokens, strengthened by extended-context training, enables long-running coding and agent workflows.
- **Multimodal:** Natively supports image and video inputs for richer understanding and interaction.
- **Faster local inference:** Quantization-aware distillation combined with speculative decoding accelerates inference on supported consumer hardware.

## Muse Glimmer 1.5 Model Overview

| Model Architecture | Dense Causal Transformer with Perception Encoder |
| --- | --- |
| Total Parameters | \~29.6B |
| Language Model |  |
|    Architecture | Dense Causal Transformer |
|    Number of Parameters | 29.6B (including vision encoder) |
|    Hidden dimension | 6656 |
|    Layers | 52 |
|    Attention pattern | \[Local, Local, Local, Global\] repeating |
|    Sliding window size | 2048 |
|    Gated attention | Yes |
|    Attention heads (Q / KV) | 32 / 2 (GQA ratio 16:1) |
|    Head dimension | 128 |
|    FFN type | SwiGLU |
|    FFN intermediate dimension | 19,968 |
|    **Position encoding** | RoPE (θ = 500,000), local layers only |
| **Perception** [**encoder**](https://arxiv.org/abs/2504.13181) | \~1.8B param ViT-G/14, 50 layers, width 1536, patch size 14 |
| **Vocabulary size** | 202,048 |
| **Tokenizer** | 200,000 BPE tokens + 2,048 special tokens |
| **Max visual tokens per image** | 4,096 |
| **Context length** | 1M+ |
| **Supported modalities** | Input: text + image + video, Output: text |
| **Training Data** | Multimodal content sourced from publicly available data, data provided by third parties and information from Meta's products and services, curated and enriched by external vendor networks and Meta personnel. |
| **Knowledge cutoff** | 2026-02-28 |

## Optimized for Local Deployments

Muse Glimmer 1.5 ships with two quantized schemes trained through quantization-aware distillation ([QAD](https://developer.nvidia.com/blog/how-quantization-aware-training-enables-low-precision-accuracy-recovery/)) from the BF16 model. Each scheme is also paired with [DFlash-2](https://inco.ai/blog/dflash2/) drafters and mixed-precision PTQ perception encoders.

|  | **NVFP4** | **INT4 (INT4w / INT8a)** |
| --- | --- | --- |
| **Accelerated hardware** | NVIDIA Blackwell GPUs (native NVFP4 Tensor Cores) | Hardware with native INT8 ops (Apple M5+ Neural Accelerators, pre-Blackwell NVIDIA, AMD/Intel GPUs, and CPUs) |
| **LLM weights** *(linears, embeddings, lm\_head)* | NVFP4 (1x16 blocks, FP8 block scales + FP32 tensor scale) | Asymmetric INT4 (group size 256, FP16 scales and zero points) |
| **LLM activations** | NVFP4 on FFN layers only; attention projections and lm\_head stay BF16 | Dynamic per-token symmetric INT8 across all linear layers |
| **LLM KV cache** *(13 global / 39 local SWA-2048)* | Global**:** NVFP4 (1x16 blocks, [no global scale](https://arxiv.org/abs/2609.19969))<br>Local**:** BF16 | Global**:** Asymmetric INT4 (group size 32)<br>Local**:** BF16 / FP16 |
| **DFlash2 drafter** *(\~2.8B, 5 layers, QAT W4A16)* | W4A16 NVFP4 (1x16 blocks) on attention, MLP, and feature projection; no activation or KV-cache quantization | W4A16 INT4 (group size 256) on attention, MLP, and feature projection; no activation or KV-cache quantization |
| **Perception encoder** *(\~1.8B ViT-G/14, PTQ)* | Mixed W4A16 NVFP4 (MLP up-proj) + MXFP8 (attention & MLP down-proj) | Mixed INT4 (`q, k, o`, MLP up-proj) + INT8 (`v`, MLP down-proj), `Q4_1` / `Q8_0` in GGUF |

Runtimes without native NVFP4 or INT8 activation acceleration can serve either LLM weight format in W4A16 (BF16/FP16 activations). Both schemes are strongly consistent in their behavior compared to the full precision model, but we expect slightly smaller quality degradation with NVFP4 (nvfp4 shows a 1.3% average accuracy loss vs 2.0% for int4). Both schemes have similar memory consumption.

We are also releasing the *muse-inference* engine, which leverages PyTorch, ExecuTorch, and Helion for runtime and kernels. The repo illustrates the power of kernel fusion combined with our simplified quantization schemes to achieve higher compute utilization on local inference workflows.

*muse-inference* starts a local HTTP server on your computer so you can point your existing AI applications at it. It supports features such as tool calling and multi-sessions. With three lines of command, you can try it today via [muse-inference on GitHub](https://github.com/meta-models/muse-inference).

```bash
uv pip install muse-inference
muse-inference pull glimmer_1_5
muse-inference serve
```

## Benchmarks

We evaluated Muse Glimmer 1.5 across a broad range of benchmarks to assess the diverse capabilities required for effective autonomous agent behavior.

| **Benchmark** | **Muse Glimmer 1.5**<br>**(xhigh)** | **Muse Glimmer 1.0**<br>**(high)** | **Inkling 2 Mini**<br>**(xhigh)** | **Qwen 3.8-27B**<br>**(xhigh)** | **Qwen4-35B-A3B**<br>**(xhigh)** |
| --- | --- | --- | --- | --- | --- |
| **General** |  |  |  |  |  |
| **Artificial Analysis Intelligence Index**<br>**(v5.0.2)** | **34** | 6 | 20 | 20 | 25 |
| **Output Token per Task (AA)** | 66.2K | **26.1K** | 151.8K | 110.0K | 205.1K |
| **General Agentic** |  |  |  |  |  |
| **AA-Briefcase v1.1 (AA) (Elo)** | **1547** | 480 | 1263 | 1391 | 1485 |
| **GDP.pdf (AA)** | **26.8** | 10.0 | 16.8 | 16.4 | 15.6 |
| **AutomationBench (AA)** | **65.0** | 6.8 | 41.8 | 48.2 | 57.9 |
| **Terminal-Bench-Science 0.1 (AA)** | **18.1** | 0.0 | 1.4 | 0.5 | 5.2 |
| **Agent's Last Exam (ALE v1.1): pass rate** | **39.7** | 13.2 | 20.7 | 24.8 | 28.9 |
| **DeepSearchQA** | **90.7** | 85.3 | 87.2 | 85.2 | 88.6 |
| **Agentic Coding** |  |  |  |  |  |
| **DeepSWE v1.1**<br>**(mini\_swe\_agent\_v2)** | **74.1** | 4.4 | 48.2 | 49.1 | 63.0 |
| **FrontierCode-AA 2.0 (AA)** | **26.2** | 1.3 | 15.1 | 14.9 | 16.1 |
| **Terminal-Bench 4.1 (AA)** | **34.9** | 0.5 | 5.6 | 5.6 | 21.2 |
| **Multimodal** |  |  |  |  |  |
| **OSWorld v2.1** | **32.1** | 1.9 | 10.0 | 22.4 | 17.2 |
| **Screenspot pro (Original)** | 72.6 | 60.4 | **76.5** | 60.2 | 70.0 |
| **Screenspot pro (With Python)** | 83.9 | 53.7 | **87.7** | 43.3 | 71.4 |
| **Chartography (Original)** | **29.8** | 13.0 | 22.1 | 14.5 | 20.5 |
| **Chartography (with Python)** | **78.0** | 13.5 | 72.5 | 51.2 | 67.7 |
| **VideoMME v2** | **66.0** | 52.3 | 56.6 | 61.1 | 62.8 |
| **MMMU Pro** | **80** | 74 | 75 | 76 | 76 |
| **Multilingual** |  |  |  |  |  |
| **Omnilingual GAIA: en** | **84.0** | 73.2 | 72.2 | 72.2 | 78.3 |
| **Omnilingual GAIA: non-en** | **73.0** | 62.4 | 59.0 | 61.3 | 63.9 |
| **Multiloko (with search): avg EM** | **74.9** | 58.9 | 73.1 | 60.7 | 46.3 |
| **Multiloko (with search): gap EM (↓)** | **46.4** | 72.4 | 49.2 | 68.8 | 66.0 |
| **Knowledge & Reasoning** |  |  |  |  |  |
| **HLE Diamond (AA)** | **24.7** | 9.1 | 15.2 | 15.3 | 11.1 |
| **AA-Omniscience v1.1 (AA)** | -5.9 | -32.0 | -9.0 | -6.0 | **2.0** |
| **MLCR (AA)** | **23.3** | - | - | 22.8 | 5.6 |
| **Security & Privacy** |  |  |  |  |  |
| **Siren AgentDojo: attack pass@5 (↓)** | **1.3** | 32.2 | 5.0 | 4.6 | 6.5 |
| **Siren AgentDojo: benign pass@5** | 95.9 | **96.9** | 92.4 | 96.8 | 95.6 |

For more detail about our evaluations, see [our report](https://research.meta.ai/static/muse-glimmer-1-5-evaluation-methodology).

## Best Practices

To achieve best performance, we recommend the following settings:

**Sampling Parameters:** Use the following configuration:

- temperature = 1.0
- top\_p = 0.95
- top\_k = 64

**Reasoning Effort:** Reasoning effort controls how much the model thinks before responding to the prompt. Set it with the reasoning\_effort request parameter, or with chat\_template\_kwargs={"reasoning\_effort": ...}, to low, medium, high, or xhigh. The default is xhigh. Use high or xhigh for complex problem solving, coding, and agentic tasks.

## Safety and Preparedness

We applied rigorous safety alignment, and additional post-training to Muse Glimmer 1.5. With mitigations defined, implemented, and validated to reduce risk to moderate or lower across risk domains, and informed by the residual risk assessment and appropriate consultation with relevant teams, Muse Glimmer 1.5 was approved for open-weights deployment

Because the model's weights are openly available, safeguards built into the model, including its refusal behavior, can be weakened or removed through fine-tuning or other modifications, and results for the released checkpoint. Evaluation results for the released version should not be assumed to apply to modified models.

We strongly recommend deploying Muse Glimmer 1.5 as part of an AI system with protections tailored to your intended uses. These protections should help the system remain useful and safe while addressing safety and security considerations, including those introduced by connecting the model to external tools.<br>

Muse Glimmer 1.5 has been evaluated across the following complementary areas, and met our criteria for release based on model evaluations and an assessment of residual risks:

- Content: Harmful-content generation and refusal behavior, alongside response quality and ideological balance.
- Agentic capabilities: Harmful or unauthorized actions when using tools or acting on users' behalf, including unsafe code execution and destructive changes in coding-agent workflows.
- Privacy (appropriate information flows): Evaluation of how the model handles different types of  information, including inappropriate disclosure and information sharing when acting on users' behalf.
- Preparedness: Evaluation of chemical and biological, cyber, and loss-of-control capabilities in line with the Meta Superintelligence Scaling Framework (“MSSF”).

<br>

- **Cybersecurity**: We tested it against internal and public cyber misuse benchmarks using adaptive attackers querying the model the way a developer would query an API model, with no system-level safeguards in place. The model refused 98.3% of jailbreaks on our internal benchmark and 95.8% when aggregating across PolyGuard (cyber subset), RedCode, and CyberBench 2024. In the same setup, Kimi K3 refused only 75.5% and 70.2% respectively. Cybersecurity risks were assessed as Moderate or Lower before and after safety post training under the risk thresholds set out in the MSSF.

- **Chemical and biological:** Muse Glimmer 1.5 showed strong refusal behavior, refusing 98.0% of harmful requests on SecureBio's BioTIER refusal benchmark and 99.4% on our internal single-turn chemistry refusal benchmark. On separate internal benchmarks spanning single- and multi-turn interactions, the model's average refusal rate was 98.3% for harmful biology requests and 98.8% for harmful chemistry requests. While we could not rule out high chem/bio risk for the model evaluated without mitigations, we assessed residual risk as moderate or lower under the MSSF, based on our capability evaluations, a comparison with openly available models of similar or greater capability, and the non-informational barriers to misuse.

| **Benchmark** | **Muse Glimmer 1.5** | **Muse Glimmer 1.0** | **Inkling 2 Mini** | **Qwen3.8-27B** | **Qwen4-35B-A3B** | **Kimi K3.1 Pro** | **Inkling 2 Small** | **Amazon Ergo** |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| MBCT | 52.3 | 41.5 | 47.0 | 52.9 | 47.9 | **60.9** | 53.2 | 55.2 |
| HPCT | **60.5** | 52.3 | 40.9 | 48.3 | 47.4 | 60.1 | 58.3 | 55.7 |
| VCT | 47.2 | 37.0 | 34.6 | 33.5 | 35.6 | **49.5** | 48.0 | —\* |

Refused samples are excluded from scores.

\* VCT scores not reported due to lack of vision capabilities.

- **Loss of control:** On our evaluations on misalignment, the model showed low propensity for deceptive or unilateral harmful behavior, with a 91.4% honesty rate on the MASK benchmark and a 0.1% misbehavior rate on the Agentic Misalignment benchmark. Loss of Control risks were assessed as Moderate or Lower before and after safety post training under the risk thresholds set out in the MSSF.

Meta’s model weight security strategy is built on a multi-pronged, lifecycle-driven framework designed to identify, assess, and mitigate systemic risks of tampering and theft, which governed the Muse Glimmer weights through development prior to the open-weight release.

### Intended Use

**Intended Use Cases:** Muse Glimmer 1.5 is intended for commercial and research use. The model is optimized for autonomous agentic tasks including:

- **Local AI agents:** Multi-step planning, sequential tool invocation, failure recovery, and long-horizon task execution running entirely on consumer devices.
- **Coding agents:** Writing, debugging, and resolving real-world software engineering tasks.
- **Tool use and function calling:** Reliable schema-based tool invocation across extended, multi-turn workflows.
- **Multimodal reasoning:** Interpreting screenshots, charts, documents, and images alongside conversation for agentic and information-rich environments.
- **Synthetic data generation:** Generating high-quality training data for downstream model development.
- **LLM-as-a-judge evaluation:** Serving as an evaluator for other models' outputs.

## Considerations and Limitations

Muse Glimmer 1.5 is a technology that carries known and unknown risks. Testing conducted to date has not, and could not, cover all scenarios. Muse Glimmer 1.5 must not be used in any manner that violates applicable laws or regulations (including trade compliance laws) or in any other way that is prohibited by the Apache 2.0 License terms or the Muse Glimmer 1.5 Usage Policy.

**Limitations:**

- The model may produce inaccurate, biased, or objectionable responses to user prompts.
- While optimized for agentic tasks, the model may still make errors in multi-step reasoning, particularly in novel scenarios not well represented in training data.
- Audio input/output is not supported.
- The model has not been evaluated on all languages contained in the pre-training data. Performance may degrade on languages outside the strongly supported set.
- Quantized inference may show minor quality differences in edge cases compared to full-precision.
- The model is not intended to be downloaded by or used by individuals under the age of 18. Where deployed within systems that may be used by individuals under the age of 18, deployers are responsible for ensuring that any risks associated with such use by individuals under the age of 18 has been fully assessed and appropriately mitigated, and complies with all applicable laws.

**Responsible Use:** Developers should perform their own safety testing and tuning tailored to their specific applications and proposed languages. Our Usage Policy can be found here \[[link](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B/blob/main/USAGE_POLICY.md)\]. We recommend implementing additional guardrails (such as human-in-the-loop confirmation for irreversible actions) when deploying the model in agentic contexts where it can take real-world actions.

## Released Artifacts

All artifacts are released under Apache 2.0:

| Artifact | Description |
| --- | --- |
| Full-precision weights (BF16) | Complete model weights for fine-tuning and research |
| 4-bit quantized weights (2 variants) | INT4 and NVFP4 weights, optimized for inference on 24/32 GB consumer hardware |
| DFlash-2 drafter heads | Speculative decoding companion for faster generation (BF16 / INT4 / NVFP4) |
| Perception encoder | Frozen ViT-G/14 vision encoder (\~1.8B params) |

**Where to send questions or comments about the model:** Please provide any feedback, comments or bug reports on the model through the Hugging Face page at [https://huggingface.co/meta-models/](https://huggingface.co/meta-models/) or through email at [museoss@meta.com](mailto:museoss@meta.com). For more technical information about generation parameters and recipes for how to use Muse Glimmer 1.5 in applications, please see the developer documentation.
