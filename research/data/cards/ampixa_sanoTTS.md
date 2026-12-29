---
license: gpl-3.0
language:
- ace
- ach
- af
- ak
- am
- ar
- as
- ay
- az
- ba
- ban
- bcl
- bem
- bg
- bm
- bn
- bo
- ca
- ceb
- cs
- cv
- cy
- da
- de
- doi
- dyu
- ee
- el
- en
- es
- et
- eu
- fa
- ff
- fi
- fj
- fon
- fr
- gn
- gu
- ha
- he
- hi
- hil
- ht
- hu
- hy
- id
- ilo
- is
- it
- ja
- jv
- ki
- kk
- km
- kn
- ko
- kok
- ks
- ku
- ky
- lb
- lg
- lo
- lt
- lv
- mad
- mai
- mg
- min
- ml
- mn
- mos
- mr
- ms
- my
- ne
- nl
- no
- ny
- om
- or
- pa
- pl
- pt
- quh
- quy
- rn
- ro
- ru
- rw
- sa
- sd
- sg
- si
- sk
- sl
- sm
- sn
- so
- sq
- st
- su
- sv
- sw
- ta
- te
- teo
- tg
- th
- tl
- tn
- tpi
- tr
- ts
- tt
- uk
- ur
- vi
- war
- xh
- yo
- zh
pipeline_tag: text-to-speech
tags:
- text-to-speech
- tts
- tiny
- microcontroller
- esp32
- arduino
- wasm
- browser
- multilingual
- harmonic-plus-noise
- distillation
library_name: sanotts
---

# sanoTTS — Tiny Streaming Neural TTS Across 124 Languages

***sano*** (सानो) — Nepali for **"small."**

A family of tiny, streaming neural text-to-speech voices — from **8,979 parameters inside a single QR code (`2,795 bytes`)** to **~102k–110k studio voices (`~169–204 KB`)** across **124 languages** — running locally with **no cloud, no GPU, and no NPU**: pure NumPy on CPU, WebAssembly/JavaScript in the browser, or C99 on microcontrollers like ESP32-S3, RP2040, and Arduino.

**[▶ Live Playground (107 languages in your browser)](https://ampixa.com/playground/#/sanotts)** · **[📱 1-QR Neural TTS (`8,979` params)](https://ampixa.com/Q)** · **[GitHub](https://github.com/Ampixa/sanoTTS)** · **[PyPI (`sanotts`)](https://pypi.org/project/sanotts/)** · **[npm (`sanotts-web`)](https://www.npmjs.com/package/sanotts-web)**

---

## Model Tiers at a Glance (`sanotts 0.11.0` / `sanotts-web 0.8.0`)

| Tier | Languages | Params / Voice | Download Size | Architecture & Frontend | Quality / Speed |
| --- | ---: | ---: | ---: | --- | --- |
| **`9k` in 1 QR** | 1 (EN) | **8,979** | **2,795 B** (V40-L QR) | All neural weights + 80 DSP synth phases inside one scannable QR ([ampixa.com/Q](https://ampixa.com/Q)) | WER 11.04%, UTMOS 2.46 |
| **`en-hfc-26k`** | 1 (EN) | **26,435** | **53 KB** (`f16`) | Direct phoneme → harmonic-plus-noise controls; Arduino/ESP32/browser | WER 4.23%, UTMOS 3.69 |
| **`heart-nano`** | 1 (EN) | **104,215** | **187 KB** (`q8/f16`) | Streaming int8 front + f16 DSP decoder + 96k OOV G2P | **2.1 ms TTFA p50**, RTFx 173, WER 0.92%, UTMOS 3.88 |
| **Clean Studio Nano** | **69** | **102k–110k** | **169–204 KB** | Self-contained 24 kHz per-voice DSP decoder (60 Piper studio + 9 AI4Bharat Rasa `CC-BY-4.0` 48 kHz studio) | Studio quality across 69 languages |
| **Zero-eSpeak Long-Tail** | **55** | **~150k** front | **~180 KB** + 761 KB shared DSP | Pure-character MMS front end (`54/55` pure NumPy / zero-WASM) + 1 shared `universal-mms-s128` DSP vocoder (`CC-BY-NC-4.0`) | Instant zero-eSpeak coverage |
| **`heart`** | 1 (EN) | **888,097** | **3.44 MB** | Streaming harmonic-plus-noise decoder (higher-capacity English voice) | WER 2.83%, UTMOS 4.05 |

**Totals in `sanotts 0.11.0` (`voices-v7`):**
- **Python (`pip install sanotts`), Home Assistant (`0.11.0`), & Hugging Face:** **124 languages** (**69 clean studio** + **55 MMS long-tail**, **`158` total registered voices** including classic `piperlite` voices).
- **Browser (`sanotts-web 0.8.0`, GitHub Pages, Ampixa Playground):** **107 languages** live client-side (**53 clean studio** + **54 zero-WASM MMS**, `111` tiny voices, zero server calls).

---

## Quick Start

### Python (pure NumPy core — no PyTorch, no ONNX Runtime)

```bash
pip install sanotts                  # MIT pure NumPy: heart, heart-nano, en-hfc-26k, zh-nano + 54 zero-espeak MMS languages
pip install "sanotts[piper]"         # adds 59 Piper ~110k clean studio voices (piper-tts >= 1.9.2, GPL-3.0)
pip install "sanotts[uroman]"        # adds 9 CC-BY-4.0 studio Indian voices (pa, doi, sd, sa, or, as, kok, ks, mai) + Amharic (am)
pip install "sanotts[ja]"            # Japanese (ja-nano, pyopenjtalk-plus)
pip install "sanotts[th]"            # Thai (th-nano, tltk)

sanotts say "Hello from a 104k voice." --voice heart-nano -o hello.wav
sanotts say "नमस्ते! आज मौसम धेरै राम्रो छ।" --voice ne-nano -o nepali.wav
sanotts say "ਸਤ ਸ੍ਰੀ ਅਕਾਲ! ਅੱਜ ਮੌਸਮ ਬਹੁਤ ਵਧੀਆ ਹੈ।" --voice pa-nano -o punjabi.wav
sanotts say "сайн байна уу өнөөдөр цаг агаар маш сайхан байна" --voice mn-nano -o mongolian.wav
```

```python
import sanotts

# Single call
res = sanotts.synthesize("Hello world!", voice="heart-nano")  # float32 NumPy array @ 24 kHz

# True chunk-by-chunk streaming (2.1 ms time to first audio on CPU)
syn = sanotts.Synthesizer("heart-nano")
for chunk in syn.synthesize_stream("Streaming speech from 104,215 parameters."):
    ...
```

Voices download automatically from this Hugging Face repo into `~/.cache/sanotts/` with SHA-256 verification and fall back to [GitHub Releases (`voices-v1`..`voices-v7`)](https://github.com/Ampixa/sanoTTS/releases).

### Browser (`sanotts-web`)

```bash
npm install sanotts-web
```

```js
import { SanoTTS } from 'sanotts-web';

const tts = await SanoTTS.load();
const { samples, sampleRate } = await tts.synthesize('Hello from the browser!', { voice: 'hfc-nano' });
```

---

## Audio Samples

### `heart-nano` (104,215 voice params + 96,511 OOV G2P = 200,726 params total, 24 kHz)

| # | Text | Sample |
| --- | --- | --- |
| 1 | Hello! I am heart nano, a whole English voice in about two hundred thousand parameters, small enough to run almost anywhere. | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/english-heart-nano-201k-1.mp3"></audio> |
| 2 | The old lighthouse keeper climbed the spiral stairs every evening, lit the lamp, and watched the ships slip quietly past the rocks. | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/english-heart-nano-201k-2.mp3"></audio> |
| 3 | Can you believe the train left at 7:05, two minutes early, with 312 passengers on board? | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/english-heart-nano-201k-3.mp3"></audio> |
| 4 | Doctor Okonkwo flew from Reykjavik to Ouagadougou on Tuesday, then took the overnight bus to Timbuktu. | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/english-heart-nano-201k-4.mp3"></audio> |

### Multilingual & Hardware Samples

| Voice | Language | Sample |
| --- | --- | --- |
| `heart` | English 🇺🇸 | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/english-heart-1.mp3"></audio> |
| `amy` | English 🇺🇸 | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/english-amy-1.mp3"></audio> |
| `hfc` | English 🇺🇸 | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/english-hfc-1.mp3"></audio> |
| ESP32-S3 on-device (`567k` int8) | English 🇺🇸 | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/mcu-567k.mp3"></audio> |
| Nepali (`ne-nano`) | नेपाली 🇳🇵 | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/nepali-1.mp3"></audio> |
| Hindi (`hi-nano`) | हिन्दी 🇮🇳 | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/hindi-1.mp3"></audio> |
| Chinese (`zh-nano`) | 中文 🇨🇳 | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/chinese-1.mp3"></audio> |
| Indonesian (`id-nano`) | Bahasa 🇮🇩 | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/indonesian-1.mp3"></audio> |
| Vietnamese (`vi-nano`) | Tiếng Việt 🇻🇳 | <audio controls src="https://huggingface.co/ampixa/sanoTTS/resolve/main/samples/vietnamese-1.mp3"></audio> |

---

## Benchmarks & Open TTS Leaderboard

### Open TTS Leaderboard (CPU Streaming, Single Thread)

Evaluated independently by the [Open TTS Leaderboard](https://huggingface.co/spaces/hf-audio/open_tts_leaderboard?streaming-cpu=) maintainers on HF Jobs (`cpu-upgrade`, 1 thread, batch 1; [PR #69](https://github.com/huggingface/open-tts-leaderboard/pull/69), [PR #53](https://github.com/huggingface/open-tts-leaderboard/pull/53)). `heart-nano` holds the **fastest time to first audio in the CPU streaming category**:

| Voice | Params | TTFA p50 | TTFA p95 | RTFx (1-thread CPU) | Composite WER | Composite UTMOS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **`heart-nano`** | **104k** | **2.1 ms** | **2.8 ms** | **173×** | **0.92 %** | **3.88** |
| `heart` (2.27M legacy) | 2.27M | 4.3 ms | 6.3 ms | 131× | 0.91 % | 3.26 |
| `amy` (piperlite) | 1.46M | 22.7 ms | 36.3 ms | 15× | 1.12 % | 3.99 |

### Extreme Compression Scaling (200 Held-Out English Sentences, Qwen3-ASR 1.7B & UTMOS22)

| Model | Params | Stored Size | WER | UTMOS22 | Notes |
| --- | ---: | ---: | ---: | ---: | --- |
| `hfc-nano` | 110,143 | 203 KB (`q8/f16`) | 3.89 % | 4.19 | Standard studio nano class |
| `en-hfc-26k` | 26,435 | 53.3 KB (`f16`) | 4.23 % | 3.69 | Compiles into ESP32 / RP2040 / Teensy flash |
| `9.0k` baseline (`f16`) | 8,979 | 18.3 KB (`f16`) | 6.09 % | 2.92 | Uncompressed 16-bit reference |
| **`9.0k` in 1 QR** | **8,979** | **2,795 B (`V40-L QR`)** | **11.04 %** | **2.46** | Live zero-network decode at [ampixa.com/Q](https://ampixa.com/Q) |

---

## Complete 124-Language Voice Catalog (`sanotts 0.11.0`)

<details open>
<summary><strong>Part 1 — 60 Clean Studio Languages (62 Piper / Kokoro ~104k–110k self-contained voices)</strong></summary>

| Alias | Package Folder | Locale | Params | Archive | Runtimes | Source / Notes |
| --- | --- | --- | ---: | ---: | --- | --- |
| `af-nano` | `af-google-nano` | `af_ZA` | 110,143 | ~184 KB | Browser + Python | Afrikaans (110,143 params, streaming DSP decoder, CC-BY-SA-4.0) |
| `amy-nano` | `en-amy-nano` | `en_US` | 110,143 | ~211 KB | Browser + Python |  |
| `ar-nano` | `ar-kareem-nano` | `ar_JO` | 109,744 | ~210 KB | Browser + Python |  |
| `bg-nano` | `bg-dimitar-nano` | `bg_BG` | 110,143 | ~184 KB | Browser + Python | Bulgarian (110,143 params, streaming DSP decoder, CC0) |
| `bn-nano` | `bn-google-nano` | `bn_BD` | 110,143 | ~184 KB | Browser + Python |  |
| `ca-nano` | `ca-ona-nano` | `ca_ES` | 110,143 | ~184 KB | Browser + Python | Catalan (110,143 params, streaming DSP decoder, CC-BY-SA-3.0) |
| `cs-nano` | `cs-jirka-nano` | `cs_CZ` | 110,143 | ~213 KB | Browser + Python |  |
| `cy-nano` | `cy-gwryw-nano` | `cy_GB` | 109,630 | ~181 KB | Browser + Python | Welsh (109,630 params, streaming DSP decoder, CC0) |
| `da-nano` | `da-talesyntese-nano` | `da_DK` | 109,459 | ~181 KB | Browser + Python | Danish (109,459 params, streaming DSP decoder, CC0) |
| `de-nano` | `de-thorsten-nano` | `de_DE` | 110,143 | ~211 KB | Browser + Python |  |
| `el-nano` | `el-rapunzelina-nano` | `el_GR` | 110,143 | ~184 KB | Browser + Python |  |
| `es-nano` | `es-davefx-nano` | `es_ES` | 110,143 | ~211 KB | Browser + Python |  |
| `et-nano` | `et-news-nano` | `et_EE` | 110,143 | ~184 KB | Browser + Python | Estonian (110,143 params, streaming DSP decoder, CC-BY) |
| `eu-nano` | `eu-antton-nano` | `eu_ES` | 110,143 | ~184 KB | Browser + Python | Basque (110,143 params, streaming DSP decoder, CC-BY-4.0) |
| `fa-nano` | `fa-amir-nano` | `fa_IR` | 110,143 | ~184 KB | Browser + Python |  |
| `fi-nano` | `fi-harri-nano` | `fi_FI` | 110,143 | ~184 KB | Browser + Python | Finnish (110,143 params, streaming DSP decoder, CC0) |
| `fr-nano` | `fr-siwis-nano` | `fr_FR` | 110,143 | ~211 KB | Browser + Python |  |
| `gu-nano` | `gu-google-nano` | `gu_IN` | 110,143 | ~184 KB | Browser + Python | Gujarati (110,143 params, streaming DSP decoder, CC-BY-SA-4.0) |
| `he-nano` | `he-saspeech-nano` | `he_IL` | 110,143 | ~184 KB | Python (`sanotts[piper]`) |  |
| `hfc-nano` | `en-hfc-nano` | `en_US` | 110,143 | ~211 KB | Browser + Python |  |
| `hi-nano` | `hi-pratham-nano` | `hi_IN` | 109,630 | ~209 KB | Browser + Python |  |
| `hu-nano` | `hu-anna-nano` | `hu_HU` | 110,143 | ~184 KB | Browser + Python | Hungarian (110,143 params, streaming DSP decoder, CC0) |
| `hy-nano` | `hy-gor-nano` | `hy_AM` | 109,630 | ~182 KB | Browser + Python | Armenian (109,630 params, streaming DSP decoder, GPL-2.0) |
| `id-nano` | `id-newstts-nano` | `id_ID` | 109,858 | ~210 KB | Browser + Python |  |
| `is-nano` | `is-bui-nano` | `is_IS` | 108,091 | ~176 KB | Browser + Python | Icelandic (108,091 params, streaming DSP decoder, CC-BY-4.0) |
| `it-nano` | `it-serena-nano` | `it_IT` | 110,143 | ~211 KB | Browser + Python |  |
| `ja-nano` | `ja-kokoro-nano` | `ja_JP` | 110,143 | ~184 KB | Python (`sanotts[ja]`) |  |
| `kk-nano` | `kk-issai-nano` | `kk_KZ` | 108,091 | ~176 KB | Browser + Python | Kazakh (108,091 params, streaming DSP decoder, CC-BY-4.0) |
| `kn-nano` | `kn-google-nano` | `kn_IN` | 110,143 | ~184 KB | Browser + Python | Kannada (110,143 params, streaming DSP decoder, CC-BY-SA-4.0) |
| `ko-nano` | `ko-kss-nano` | `ko_KR` | 110,143 | ~184 KB | Browser + Python |  |
| `kristin-nano` | `en-kristin-nano` | `en_US` | 109,630 | ~209 KB | Browser + Python |  |
| `ku-nano` | `ku-berfin-nano` | `ku_TR` | 109,858 | ~182 KB | Browser + Python | Kurdish (109,858 params, streaming DSP decoder, CC-BY-NC-4.0 (non-commercial)) |
| `lb-nano` | `lb-marylux-nano` | `lb_LU` | 110,143 | ~184 KB | Browser + Python | Luxembourgish (110,143 params, streaming DSP decoder, CC-BY-NC-SA-4.0 (non-commercial)) |
| `lt-nano` | `lt-reginute-nano` | `lt_LT` | 110,200 | ~183 KB | Python (`sanotts[piper]`) | Lithuanian (110,200 params, streaming DSP decoder, CC-BY-4.0) |
| `lv-nano` | `lv-aivars-nano` | `lv_LV` | 109,630 | ~181 KB | Browser + Python | Latvian (109,630 params, streaming DSP decoder, CC0) |
| `ml-nano` | `ml-arjun-nano` | `ml_IN` | 110,143 | ~184 KB | Browser + Python | Malayalam (110,143 params, streaming DSP decoder, CC-BY-4.0) |
| `mr-nano` | `mr-google-nano` | `mr_IN` | 110,143 | ~184 KB | Browser + Python |  |
| `ne-nano` | `ne-chitwan-nano` | `ne_NP` | 110,143 | ~211 KB | Browser + Python |  |
| `nl-nano` | `nl-pim-nano` | `nl_NL` | 110,143 | ~184 KB | Browser + Python |  |
| `no-nano` | `no-talesyntese-nano` | `no_NO` | 110,143 | ~184 KB | Browser + Python | Norwegian (110,143 params, streaming DSP decoder, CC0) |
| `pl-nano` | `pl-gosia-nano` | `pl_PL` | 110,143 | ~213 KB | Browser + Python |  |
| `pt-nano` | `pt-cadu-nano` | `pt_BR` | 110,143 | ~213 KB | Browser + Python |  |
| `ro-nano` | `ro-mihai-nano` | `ro_RO` | 110,143 | ~213 KB | Browser + Python |  |
| `ru-nano` | `ru-irina-nano` | `ru_RU` | 109,288 | ~207 KB | Browser + Python |  |
| `si-nano` | `si-google-nano` | `si_LK` | 110,143 | ~184 KB | Browser + Python | Sinhala (110,143 params, streaming DSP decoder, CC-BY-SA-4.0) |
| `sk-nano` | `sk-lili-nano` | `sk_SK` | 110,143 | ~184 KB | Browser + Python | Slovak (110,143 params, streaming DSP decoder, CC0) |
| `sl-nano` | `sl-artur-nano` | `sl_SI` | 109,630 | ~182 KB | Browser + Python | Slovenian (109,630 params, streaming DSP decoder, CC-BY-4.0) |
| `sq-nano` | `sq-edon-nano` | `sq_AL` | 110,143 | ~184 KB | Browser + Python | Albanian (110,143 params, streaming DSP decoder, CC0) |
| `st-nano` | `st-google-nano` | `st_ZA` | 110,143 | ~184 KB | Python (`sanotts[piper]`) | Southern Sotho (110,143 params, streaming DSP decoder, CC-BY-SA-4.0) |
| `sv-nano` | `sv-nst-nano` | `sv_SE` | 108,091 | ~176 KB | Browser + Python |  |
| `sw-nano` | `sw-lanfrica-nano` | `sw_CD` | 110,143 | ~184 KB | Browser + Python | Swahili (110,143 params, streaming DSP decoder, CC-BY-4.0) |
| `ta-nano` | `ta-google-nano` | `ta_IN` | 110,143 | ~184 KB | Browser + Python |  |
| `te-nano` | `te-padmavathi-nano` | `te_IN` | 109,630 | ~182 KB | Browser + Python |  |
| `th-nano` | `th-tsync2-nano` | `th_TH` | 110,143 | ~184 KB | Python (`sanotts[th]`) | Thai (110,143 params, streaming DSP decoder, CC-BY-NC-SA-3.0 (non-commercial)) (install with `pip install "sanotts[th]"`) |
| `tn-nano` | `tn-google-nano` | `tn_ZA` | 110,143 | ~184 KB | Python (`sanotts[piper]`) | Tswana (110,143 params, streaming DSP decoder, CC-BY-SA-4.0) |
| `tr-nano` | `tr-dfki-nano` | `tr_TR` | 110,143 | ~213 KB | Browser + Python |  |
| `tt-nano` | `tt-issai-nano` | `tt_RU` | 110,143 | ~184 KB | Browser + Python | Tatar (110,143 params, streaming DSP decoder, CC-BY-4.0) |
| `uk-nano` | `uk-mykyta-nano` | `uk_UA` | 109,459 | ~181 KB | Browser + Python |  |
| `ur-nano` | `ur-aegis-nano` | `ur_PK` | 110,143 | ~184 KB | Browser + Python |  |
| `vi-nano` | `vi-vais1000-nano` | `vi_VN` | 110,143 | ~211 KB | Browser + Python |  |
| `xh-nano` | `xh-google-nano` | `xh_ZA` | 110,143 | ~184 KB | Python (`sanotts[piper]`) | Xhosa (110,143 params, streaming DSP decoder, CC-BY-SA-4.0) |
| `zh-nano` | `zh-xiaoya-nano` | `zh_CN` | 104,842 | ~189 KB | Browser + Python |  |

</details>

<details open>
<summary><strong>Part 2 — 9 Clean Studio Indian Languages (AI4Bharat Rasa 48 kHz human studio · CC-BY-4.0 · 102k params · zero espeak-ng)</strong></summary>

Trained directly on real 48 kHz single-speaker studio human recordings from [AI4Bharat Rasa](https://huggingface.co/datasets/ai4bharat/Rasa) (`CC-BY-4.0`, commercial-friendly) using `MMS_FA` forced alignment and a 33-token `uroman` vocabulary — **zero `espeak-ng` and zero GPL runtime dependency**:

| Alias | Package Folder | Locale | Params | Archive | Runtimes | Source & License |
| --- | --- | --- | ---: | ---: | --- | --- |
| `as-nano` | `as-rasa-nano` | `as_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`, zero espeak-ng) | AI4Bharat Rasa 48 kHz studio (**CC-BY-4.0**) |
| `doi-nano` | `doi-rasa-nano` | `doi_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`, zero espeak-ng) | AI4Bharat Rasa 48 kHz studio (**CC-BY-4.0**) |
| `kok-nano` | `kok-rasa-nano` | `kok_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`, zero espeak-ng) | AI4Bharat Rasa 48 kHz studio (**CC-BY-4.0**) |
| `ks-nano` | `ks-rasa-nano` | `ks_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`, zero espeak-ng) | AI4Bharat Rasa 48 kHz studio (**CC-BY-4.0**) |
| `mai-nano` | `mai-rasa-nano` | `mai_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`, zero espeak-ng) | AI4Bharat Rasa 48 kHz studio (**CC-BY-4.0**) |
| `or-nano` | `or-rasa-nano` | `or_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`, zero espeak-ng) | AI4Bharat Rasa 48 kHz studio (**CC-BY-4.0**) |
| `pa-nano` | `pa-rasa-nano` | `pa_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`, zero espeak-ng) | AI4Bharat Rasa 48 kHz studio (**CC-BY-4.0**) |
| `sa-nano` | `sa-rasa-nano` | `sa_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`, zero espeak-ng) | AI4Bharat Rasa 48 kHz studio (**CC-BY-4.0**) |
| `sd-nano` | `sd-rasa-nano` | `sd_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`, zero espeak-ng) | AI4Bharat Rasa 48 kHz studio (**CC-BY-4.0**) |

</details>

<details>
<summary><strong>Part 3 — 55 Zero-eSpeak Long-Tail Languages (MMS · CC-BY-NC-4.0 · ~180 KB front end + 1 shared 761 KB DSP vocoder)</strong></summary>

All 55 languages share a single 24 kHz harmonic-plus-noise universal DSP vocoder ([`universal-mms-s128/`](https://huggingface.co/ampixa/sanoTTS/tree/main/universal-mms-s128), `382,738` params, `761 KB`, downloaded once and cached automatically). **54 of 55 require zero optional extras in Python (pure NumPy) and zero WASM in the browser** (`am-nano` uses `sanotts[uroman]`):

| Alias | Package Folder | Locale | Params | Archive | Runtimes | Source & License |
| --- | --- | --- | ---: | ---: | --- | --- |
| `ace-nano` | `mms-ace-nano` | `ace_ID` | 165,243 + shared DSP | ~171 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ach-nano` | `mms-ach-nano` | `ach_UG` | 164,207 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ak-nano` | `mms-aka-nano` | `ak_GH` | 164,355 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `am-nano` | `mms-amh-nano` | `am_ET` | 164,207 + shared DSP | ~167 KB | Python (`sanotts[uroman]`) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ay-nano` | `mms-ayr-nano` | `ay_BO` | 165,169 + shared DSP | ~170 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `az-nano` | `mms-azj-script_latin-nano` | `az_AZ` | 165,243 + shared DSP | ~171 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ba-nano` | `mms-bak-nano` | `ba_RU` | 165,613 + shared DSP | ~172 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ban-nano` | `mms-ban-nano` | `ban_ID` | 163,985 + shared DSP | ~167 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `bcl-nano` | `mms-bcl-nano` | `bcl_PH` | 164,429 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `bem-nano` | `mms-bem-nano` | `bem_ZM` | 164,577 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `bm-nano` | `mms-bam-nano` | `bm_ML` | 164,799 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `bo-nano` | `mms-bod-nano` | `bo_CN` | 166,575 + shared DSP | ~176 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ceb-nano` | `mms-ceb-nano` | `ceb_PH` | 165,169 + shared DSP | ~170 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `cv-nano` | `mms-chv-nano` | `cv_RU` | 165,021 + shared DSP | ~170 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `dyu-nano` | `mms-dyu-nano` | `dyu_CI` | 164,503 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ee-nano` | `mms-ewe-nano` | `ee_GH` | 165,909 + shared DSP | ~173 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ff-nano` | `mms-ful-nano` | `ff_SN` | 165,169 + shared DSP | ~170 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `fj-nano` | `mms-fij-nano` | `fj_FJ` | 164,799 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `fon-nano` | `mms-fon-nano` | `fon_BJ` | 165,539 + shared DSP | ~172 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `gn-nano` | `mms-grn-nano` | `gn_PY` | 166,057 + shared DSP | ~173 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ha-nano` | `mms-hau-nano` | `ha_NG` | 164,651 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `hil-nano` | `mms-hil-nano` | `hil_PH` | 165,243 + shared DSP | ~171 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ht-nano` | `mms-hat-nano` | `ht_HT` | 164,503 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ilo-nano` | `mms-ilo-nano` | `ilo_PH` | 165,169 + shared DSP | ~170 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `jv-nano` | `mms-jav-nano` | `jv_ID` | 164,059 + shared DSP | ~167 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ki-nano` | `mms-kik-nano` | `ki_KE` | 164,873 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `km-nano` | `mms-khm-nano` | `km_KH` | 167,611 + shared DSP | ~180 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ky-nano` | `mms-kir-nano` | `ky_KG` | 164,947 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `lg-nano` | `mms-lug-nano` | `lg_UG` | 164,355 + shared DSP | ~167 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `lo-nano` | `mms-lao-nano` | `lo_LA` | 165,909 + shared DSP | ~173 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `mad-nano` | `mms-mad-nano` | `mad_ID` | 164,651 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `mg-nano` | `mms-mlg-nano` | `mg_MG` | 164,355 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `min-nano` | `mms-min-nano` | `min_ID` | 164,725 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `mn-nano` | `mms-mon-nano` | `mn_MN` | 166,871 + shared DSP | ~177 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `mos-nano` | `mms-mos-nano` | `mos_BF` | 164,725 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ms-nano` | `mms-zlm-nano` | `ms_MY` | 164,651 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `my-nano` | `mms-mya-nano` | `my_MM` | 166,353 + shared DSP | ~175 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ny-nano` | `mms-nya-nano` | `ny_MW` | 165,021 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `om-nano` | `mms-orm-nano` | `om_ET` | 164,281 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `quh-nano` | `mms-quh-nano` | `quh_BO` | 165,317 + shared DSP | ~171 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `quy-nano` | `mms-quy-nano` | `quy_PE` | 164,799 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `rn-nano` | `mms-run-nano` | `rn_BI` | 164,281 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `rw-nano` | `mms-kin-nano` | `rw_RW` | 165,391 + shared DSP | ~171 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `sg-nano` | `mms-sag-nano` | `sg_CF` | 165,095 + shared DSP | ~170 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `sm-nano` | `mms-smo-nano` | `sm_WS` | 164,059 + shared DSP | ~166 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `sn-nano` | `mms-sna-nano` | `sn_ZW` | 164,577 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `so-nano` | `mms-som-nano` | `so_SO` | 164,133 + shared DSP | ~167 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `su-nano` | `mms-sun-nano` | `su_ID` | 164,873 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `teo-nano` | `mms-teo-nano` | `teo_UG` | 164,133 + shared DSP | ~167 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `tg-nano` | `mms-tgk-nano` | `tg_TJ` | 165,169 + shared DSP | ~170 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `tl-nano` | `mms-tgl-nano` | `tl_PH` | 165,317 + shared DSP | ~169 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `tpi-nano` | `mms-tpi-nano` | `tpi_PG` | 164,873 + shared DSP | ~170 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `ts-nano` | `mms-tso-nano` | `ts_ZA` | 164,355 + shared DSP | ~168 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `war-nano` | `mms-war-nano` | `war_PH` | 165,243 + shared DSP | ~170 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |
| `yo-nano` | `mms-yor-nano` | `yo_NG` | 165,317 + shared DSP | ~170 KB | Browser (zero-WASM) + Python (pure NumPy) | Meta MMS (**CC-BY-NC-4.0**, non-commercial) |

</details>

---

## How It Works & Repository Layout

Every `nano` voice runs a compact 3-stage local-context pipeline at **24 kHz** (100% pure NumPy / JavaScript / C99):
1. **Duration predictor** (int8 Conv1D, local context) → frame counts per phoneme/character.
2. **Acoustic predictor** (int8 Conv1D, local context) → 100-bin log-mel spectrogram.
3. **Harmonic-plus-noise DSP decoder** (float16 ConvNeXt1D, `47k` params per studio voice or `383k` shared universal vocoder for MMS long-tail) → predicts pitch, voicing, harmonic amplitudes, and minimum-phase noise filters, synthesized directly into 24 kHz PCM audio with **2.1 ms streaming TTFA**.

### Files in this Repository
- **Top-level voice folders** (`heartnano-f16/`, `heart-dsp/`, `en-hfc-26k/`, `*-nano/`, `mms-*-nano/`): consumed by `pip install sanotts` and the C99 runtime. Each contains `meta.json` (SHA-256 digests), `front_q8.bin`, `nano_q8_meta.h`, `dsp_decoder.npz` (or `shared_vocoder: "universal-mms-s128"`), and its phoneme/vocab config.
- **`universal-mms-s128/`**: shared `761 KB` float16 harmonic-plus-noise DSP vocoder used by all `mms-*-nano` voices.
- **`web/voices/` & `web/g2p-lazy/espeak/`**: browser mirror consumed by `sanotts-web`, GitHub Pages, and Ampixa Playground (on-demand lazy eSpeak dictionaries + zero-WASM MMS voice folders).
- **`samples/` & `evidence/`**: embedded MP3 clips and reproducible benchmark reports.

---

## License & Commercial Use

- **Repository & bundled runtimes:** **GPL-3.0** ([`LICENSE`](https://github.com/Ampixa/sanoTTS/blob/master/LICENSE)).
- **Core Python runtime (`sanotts`):** **MIT** (pure NumPy; optional `piper` extra uses `piper-tts` GPL-3.0; optional `uroman` extra is Apache-2.0).
- **Per-voice source dataset licenses:** each voice folder's `README.md` documents its exact upstream dataset license (`CC0`, `CC-BY-4.0`, `CC-BY-SA-4.0`, `MIT`, `Apache-2.0`, `GPL-2.0`, or **non-commercial `CC-BY-NC-*`** where applicable).
- **Commercial licensing & custom voices:** contact **Ampixa Labs** — **ashish@ampixa.com** · [https://ampixa.com](https://ampixa.com).

Copyright © 2026 Ampixa Labs.
