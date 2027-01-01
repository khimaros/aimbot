---
license: gpl-3.0
language:
- aca
- acd
- ace
- acf
- ach
- acn
- acr
- acu
- ade
- adj
- aeu
- af
- agd
- agg
- agn
- agr
- agu
- agx
- ahk
- aia
- ak
- akb
- ake
- akp
- alp
- alt
- alz
- am
- ame
- amf
- ami
- amk
- apb
- apr
- ar
- arl
- as
- ata
- atb
- atg
- ati
- ava
- avu
- awa
- awb
- ay
- az
- azb
- azg
- azz
- ba
- ban
- bao
- bba
- bbb
- bbc
- bcl
- bdh
- bdv
- bem
- bfz
- bg
- bgc
- bgr
- bgt
- bht
- bib
- bim
- bis
- biv
- bjr
- bjv
- bjz
- bkd
- blh
- blz
- bm
- bmr
- bmu
- bn
- bno
- bnp
- bo
- boa
- boj
- box
- bpr
- bps
- bqc
- bqp
- bru
- brx
- bsq
- bss
- btd
- bts
- btx
- bud
- bus
- bvz
- bwu
- byr
- bzh
- bzj
- ca
- caa
- cab
- cac
- cak
- cap
- car
- cas
- cax
- cbc
- cbi
- cbr
- cbs
- cbt
- cbu
- cbv
- cce
- cco
- ceb
- ceg
- cek
- cfm
- cgc
- che
- chf
- chz
- cjo
- cjp
- cjs
- cko
- cle
- cme
- cmo
- cnh
- cni
- cnl
- cnt
- coe
- cof
- cok
- con
- cot
- cpa
- cpb
- cpu
- crh
- crk
- crn
- crs
- cs
- cso
- ctd
- cto
- ctu
- cuc
- cui
- cuk
- cv
- cwe
- cwt
- cy
- cya
- da
- daa
- dah
- dar
- de
- ded
- des
- dga
- dgi
- dgr
- dig
- dik
- div
- djk
- dnj
- doi
- dop
- dso
- dtp
- dts
- dug
- dwr
- dyi
- dyo
- dyu
- dzo
- ee
- el
- emp
- en
- enb
- es
- ese
- et
- eu
- eza
- fa
- fal
- fao
- far
- ff
- fi
- fj
- fon
- fr
- frd
- gag
- gai
- gam
- gbi
- gbo
- gde
- geb
- gil
- gkn
- glk
- gmv
- gn
- gnd
- gng
- gof
- gog
- gor
- gqr
- grc
- grt
- gso
- gu
- gub
- guc
- guh
- guk
- gum
- guo
- gux
- gvc
- gvl
- gwi
- gym
- gyr
- ha
- hag
- hak
- hay
- he
- heh
- hi
- hif
- hig
- hil
- hlt
- hnn
- hns
- hoy
- ht
- hto
- hu
- hub
- hui
- hus
- huu
- huv
- hvn
- hwc
- hy
- iba
- icr
- id
- ifb
- ifk
- ifu
- ify
- ign
- ikk
- ilo
- imo
- inb
- iou
- ipi
- iqw
- irk
- is
- it
- itv
- ixl
- izr
- izz
- ja
- jac
- jam
- jbu
- jic
- jiv
- juy
- jv
- jvn
- kaa
- kab
- kac
- kao
- kaq
- kbp
- kbq
- kbr
- kca
- kcg
- kdc
- kde
- ki
- kk
- km
- kn
- ko
- kok
- ks
- ku
- ky
- lat
- lb
- lg
- lo
- lt
- lv
- mad
- mai
- mg
- mhr
- min
- ml
- mn
- mni
- mos
- mr
- ms
- my
- myv
- ne
- new
- nl
- no
- ny
- om
- or
- oss
- pa
- pam
- pap
- pcm
- pis
- pl
- pt
- quh
- quy
- quz
- rn
- ro
- ru
- rw
- sa
- sah
- sat
- sd
- sg
- si
- sk
- sl
- sm
- sn
- so
- sq
- srn
- st
- su
- sv
- sw
- ta
- taq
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
- udm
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

# sanoTTS — Tiny Streaming Neural TTS Across 401 Languages

***sano*** (सानो) — Nepali for **"small."**

A family of tiny, streaming neural text-to-speech voices — from **8,979 parameters inside a single QR code (`2,795 bytes`)** to **~102k–110k clean studio voices (`~169–204 KB`)** and **~150k zero-eSpeak long-tail voices (`~180 KB`)** across **401 unique ISO-639-3 languages** (**449 registered voices**, including **343 script/dialect varieties**) — running locally with **no cloud, no GPU, and no NPU**: pure NumPy on CPU, WebAssembly/JavaScript in the browser, or C99 on microcontrollers like ESP32-S3, RP2040, and Arduino.

**[▶ Live Playground (380 languages in your browser)](https://ampixa.com/playground/#/sanotts)** · **[🌐 Web Demo](https://ampixa.com/sanotts/)** · **[📱 1-QR Neural TTS (`8,979` params)](https://ampixa.com/Q)** · **[GitHub](https://github.com/Ampixa/sanoTTS)** · **[PyPI (`sanotts`)](https://pypi.org/project/sanotts/)** · **[npm (`sanotts-web`)](https://www.npmjs.com/package/sanotts-web)**

---

## Model Tiers at a Glance (`sanotts 0.12.0` / `sanotts-web 0.9.0`)

| Tier | Unique Languages | Params / Voice | Download Size | Architecture & Frontend | Quality / License |
| --- | ---: | ---: | ---: | --- | --- |
| **`9k` in 1 QR** | 1 (EN) | **8,979** | **2,795 B** (V40-L QR) | All neural weights + 80 DSP synth phases inside one scannable QR ([ampixa.com/Q](https://ampixa.com/Q)) | WER 11.04%, UTMOS 2.46 |
| **`en-hfc-26k`** | 1 (EN) | **26,435** | **53 KB** (`f16`) | Direct phoneme → harmonic-plus-noise controls; Arduino/ESP32/browser | WER 4.23%, UTMOS 3.69 |
| **`heart-nano`** | 1 (EN) | **104,215** | **187 KB** (`q8/f16`) | Streaming int8 front + f16 DSP decoder + 96k OOV G2P | **2.1 ms TTFA p50**, RTFx 173, WER 0.92%, UTMOS 3.88 |
| **Clean Studio Nano (Piper / Kokoro)** | **60** | **105k–110k** | **176–213 KB** | Self-contained 24 kHz per-voice DSP decoder (`espeak-ng` / `pinyin` / `pyopenjtalk` / `tltk` / `rules`) | Studio quality; per-voice upstream license (mix of CC0, CC-BY, CC-BY-SA, MIT, Apache-2.0, GPL-2.0, and a few NC) |
| **Clean Studio Indian (AI4Bharat Rasa)** | **12** | **102,562** | **~169 KB** | Self-contained 24 kHz DSP decoder distilled from 48 kHz studio speech; zero `espeak-ng` (`uroman`) | **All 22 official Eighth Schedule Indian languages** now live in studio quality (`CC-BY-4.0`) |
| **Zero-eSpeak Long-Tail (MMS)** | **329** (343 varieties) | **~150k–175k** front | **~180 KB** + 761 KB shared DSP | Pure-character MMS front end (341/343 pure NumPy & zero-WASM) + 1 shared `universal-mms-s128` DSP vocoder | **CC-BY-NC-4.0 (non-commercial)**; instant zero-eSpeak global coverage |
| **`heart`** | 1 (EN) | **888,097** | **3.44 MB** | Streaming harmonic-plus-noise decoder (higher-capacity English voice) | WER 2.83%, UTMOS 4.05 |

**Totals in `sanotts 0.12.0` (`voices-v8`):**
- **Python (`pip install sanotts`), Home Assistant (`0.12.0`), & Hugging Face:** **401 strict unique ISO-639-3 languages** (**72 clean studio** + **329 MMS long-tail** across 343 script/dialect varieties; **`449` total registered voices** including classic `piperlite` voices).
- **Browser (`sanotts-web 0.9.0`, GitHub Pages, Ampixa Playground):** **380 unique languages** live client-side (**53 clean studio** + **341 zero-WASM MMS voices**, `396` tiny nano voices, zero server calls).
- **Licensing Honesty:** The `sanotts` runtime (`pypkg`, `mcu`, `web`) is **MIT**. Individual voice weights inherit their upstream teacher/dataset licenses — **all 343 MMS long-tail voices are `CC-BY-NC-4.0` (non-commercial)**, and each voice's `README.md` states its exact upstream license. For commercial licensing inquiries: **ashish@ampixa.com**.

---

## Quick Start

### Python (pure NumPy core — no PyTorch, no ONNX Runtime)

```bash
pip install sanotts                  # MIT pure NumPy: heart, heart-nano, en-hfc-26k, zh-nano + 341 zero-espeak MMS voices
pip install "sanotts[piper]"         # adds 59 Piper ~110k clean studio voices (piper-tts >= 1.9.2, GPL-3.0)
pip install "sanotts[uroman]"        # adds 12 CC-BY-4.0 studio Indian Rasa voices (pa, doi, sd, sa, or, as, kok, ks, mai, mni, brx, sat) + Amharic (am) + Gumuz (guk)
pip install "sanotts[ja]"            # Japanese (ja-nano, pyopenjtalk-plus)
pip install "sanotts[th]"            # Thai (th-nano, tltk)

sanotts say "Hello from a 104k voice." --voice heart-nano -o hello.wav
sanotts say "नमस्ते! आज मौसम धेरै राम्रो छ।" --voice ne-nano -o nepali.wav
sanotts say "Khulumbai, dinwi barua mwdai gwdan." --voice brx-nano -o bodo.wav
sanotts say "सत्ताय् केन्द्रीत जूगुलिं सार्वभौम संविधानसभा" --voice new-nano -o newari.wav
```

Voices download automatically from this Hugging Face repo into `~/.cache/sanotts/` with SHA-256 verification and fall back to [GitHub Releases (`voices-v1`..`voices-v8`)](https://github.com/Ampixa/sanoTTS/releases).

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

## Complete 401-Language Voice Catalog (`sanotts 0.12.0`)

<details open>
<summary><strong>Part 1 — 60 Clean Studio Languages (66 Piper / Kokoro ~104k–110k self-contained voices)</strong></summary>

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
| `heart` | `heart-dsp` | `en_US` | 888,097 | ~3363 KB | Browser + Python |  |
| `heart-2p27m` | `heart` | `en_US` | 2,272,145 | ~0 KB | Browser + Python |  |
| `heart-nano` | `heartnano-f16` | `en_US` | 104,215 | ~0 KB | Browser + Python |  |
| `heart-nano-s` | `heartnano-f16` | `en_US` | 104,215 | ~0 KB | Browser + Python |  |
| `hfc-nano` | `en-hfc-nano` | `en_US` | 110,143 | ~211 KB | Browser + Python |  |
| `hi-nano` | `hi-pratham-nano` | `hi_IN` | 109,630 | ~209 KB | Browser + Python |  |
| `hu-nano` | `hu-anna-nano` | `hu_HU` | 110,143 | ~184 KB | Browser + Python | Hungarian (110,143 params, streaming DSP decoder, CC0) |
| `hy-nano` | `hy-gor-nano` | `hy_AM` | 109,630 | ~182 KB | Browser + Python | Armenian (109,630 params, streaming DSP decoder, GPL-2.0) |
| `id-nano` | `id-newstts-nano` | `id_ID` | 109,858 | ~210 KB | Browser + Python |  |
| `is-nano` | `is-bui-nano` | `is_IS` | 108,091 | ~176 KB | Browser + Python | Icelandic (108,091 params, streaming DSP decoder, CC-BY-4.0) |
| `it-nano` | `it-serena-nano` | `it_IT` | 110,143 | ~211 KB | Browser + Python |  |
| `ja-nano` | `ja-kokoro-nano` | `ja_JP` | 110,143 | ~184 KB | Python (`sanotts[piper]`) |  |
| `kk-nano` | `kk-issai-nano` | `kk_KZ` | 108,091 | ~176 KB | Browser + Python | Kazakh (108,091 params, streaming DSP decoder, CC-BY-4.0) |
| `kn-nano` | `kn-google-nano` | `kn_IN` | 110,143 | ~184 KB | Browser + Python | Kannada (110,143 params, streaming DSP decoder, CC-BY-SA-4.0) |
| `ko-nano` | `ko-kss-nano` | `ko_KR` | 110,143 | ~184 KB | Browser + Python |  |
| `kristin-nano` | `en-kristin-nano` | `en_US` | 109,630 | ~209 KB | Browser + Python |  |
| `ku-nano` | `ku-berfin-nano` | `ku_TR` | 109,858 | ~182 KB | Browser + Python | Kurdish (109,858 params, streaming DSP decoder, CC-BY-NC-4.0 (non-commercial)) |
| `lb-nano` | `lb-marylux-nano` | `lb_LU` | 110,143 | ~184 KB | Browser + Python | Luxembourgish (110,143 params, streaming DSP decoder, CC-BY-NC-SA-4.0 (non-commercial)) |
| `lt-nano` | `lt-reginute-nano` | `lt_LT` | 110,200 | ~183 KB | Python (`sanotts[piper]`) | Lithuanian (110,200 params, streaming DSP decoder, CC-BY-4.0; teacher voice: Reginutė `lt_LT-reginute1-medium` by [RobertasTa](https://huggingface.co/RobertasTa/lt_LT-reginute1-medium), modified: distilled into a smaller model) |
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
| `th-nano` | `th-tsync2-nano` | `th_TH` | 110,143 | ~184 KB | Python (`sanotts[piper]`) | Thai (110,143 params, streaming DSP decoder, CC-BY-NC-SA-3.0 (non-commercial)) (install with `pip install "sanotts[th]"`) |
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
<summary><strong>Part 2 — 12 Clean Studio Indian Languages (12 AI4Bharat Rasa CC-BY-4.0 voices — completing all 22 official Indian languages)</strong></summary>

| Alias | Package Folder | Locale | Params | Archive | Runtimes | Source / Notes |
| --- | --- | --- | ---: | ---: | --- | --- |
| `as-nano` | `as-rasa-nano` | `as_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Assamese (102,562 params, streaming DSP decoder, CC-BY-4.0) (zero espeak-ng; install `pip install "sanotts[uroman]"`) |
| `brx-nano` | `brx-rasa-nano` | `brx_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Bodo (102,562 params, 24 kHz studio AI4Bharat Rasa CC-BY-4.0, zero espeak-ng — install `pip install "sanotts[uroman]"`) |
| `doi-nano` | `doi-rasa-nano` | `doi_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Dogri (102,562 params, streaming DSP decoder, CC-BY-4.0) (zero espeak-ng; install `pip install "sanotts[uroman]"`) |
| `kok-nano` | `kok-rasa-nano` | `kok_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Konkani (102,562 params, streaming DSP decoder, CC-BY-4.0) (zero espeak-ng; install `pip install "sanotts[uroman]"`) |
| `ks-nano` | `ks-rasa-nano` | `ks_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Kashmiri (102,562 params, streaming DSP decoder, CC-BY-4.0) (zero espeak-ng; install `pip install "sanotts[uroman]"`) |
| `mai-nano` | `mai-rasa-nano` | `mai_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Maithili (102,562 params, streaming DSP decoder, CC-BY-4.0) (zero espeak-ng; install `pip install "sanotts[uroman]"`) |
| `mni-nano` | `mni-rasa-nano` | `mni_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Manipuri (Meitei) (102,562 params, 24 kHz studio AI4Bharat Rasa CC-BY-4.0, zero espeak-ng — install `pip install "sanotts[uroman]"`) |
| `or-nano` | `or-rasa-nano` | `or_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Odia (102,562 params, streaming DSP decoder, CC-BY-4.0) (zero espeak-ng; install `pip install "sanotts[uroman]"`) |
| `pa-nano` | `pa-rasa-nano` | `pa_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Punjabi (102,562 params, streaming DSP decoder, CC-BY-4.0) (zero espeak-ng; install `pip install "sanotts[uroman]"`) |
| `sa-nano` | `sa-rasa-nano` | `sa_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Sanskrit (102,562 params, streaming DSP decoder, CC-BY-4.0) (zero espeak-ng; install `pip install "sanotts[uroman]"`) |
| `sat-nano` | `sat-rasa-nano` | `sat_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Santali (102,562 params, 24 kHz studio AI4Bharat Rasa CC-BY-4.0, zero espeak-ng — install `pip install "sanotts[uroman]"`) |
| `sd-nano` | `sd-rasa-nano` | `sd_IN` | 102,562 | ~155 KB | Python (`sanotts[uroman]`) | Sindhi (102,562 params, streaming DSP decoder, CC-BY-4.0) (zero espeak-ng; install `pip install "sanotts[uroman]"`) |

</details>

<details>
<summary><strong>Part 3 — 329 Zero-eSpeak Long-Tail Languages (343 MMS CC-BY-NC-4.0 voices sharing 761 KB <code>universal-mms-s128</code>)</strong></summary>

| Alias | Package Folder | ISO-639-3 | Front Params | Archive | Runtimes | Source / Notes |
| --- | --- | --- | ---: | ---: | --- | --- |
| `aca-nano` | `mms-aca-nano` | `aca` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Achagua (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `acd-nano` | `mms-acd-nano` | `acd` | 104,999 | ~168 KB | Browser + Python (pure NumPy) | Gikyode (104,999 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ace-nano` | `mms-ace-nano` | `ace_ID` | 165,243 | ~171 KB | Browser + Python (pure NumPy) | Acehnese (165,243 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `acf-nano` | `mms-acf-nano` | `acf` | 105,369 | ~168 KB | Browser + Python (pure NumPy) | Saint Lucian Creole French (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ach-nano` | `mms-ach-nano` | `ach_UG` | 164,207 | ~168 KB | Browser + Python (pure NumPy) | Acholi (164,207 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `acn-nano` | `mms-acn-nano` | `acn` | 105,665 | ~170 KB | Browser + Python (pure NumPy) | Achang (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `acr-nano` | `mms-acr-nano` | `acr` | 105,665 | ~169 KB | Browser + Python (pure NumPy) | Achi (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `acu-nano` | `mms-acu-nano` | `acu` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Achuar-Shiwiar (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ade-nano` | `mms-ade-nano` | `ade` | 105,887 | ~170 KB | Browser + Python (pure NumPy) | Adele (105,887 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `adj-nano` | `mms-adj-nano` | `adj` | 106,331 | ~172 KB | Browser + Python (pure NumPy) | Adioukrou (106,331 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `aeu-nano` | `mms-aeu-nano` | `aeu` | 104,777 | ~167 KB | Browser + Python (pure NumPy) | Akeu (104,777 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `agd-nano` | `mms-agd-nano` | `agd` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Agarabi (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `agg-nano` | `mms-agg-nano` | `agg` | 105,369 | ~168 KB | Browser + Python (pure NumPy) | Angor (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `agn-nano` | `mms-agn-nano` | `agn` | 105,887 | ~170 KB | Browser + Python (pure NumPy) | Agutaynen (105,887 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `agr-nano` | `mms-agr-nano` | `agr` | 105,739 | ~169 KB | Browser + Python (pure NumPy) | Aguaruna (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `agu-nano` | `mms-agu-nano` | `agu` | 105,887 | ~170 KB | Browser + Python (pure NumPy) | Aguacateco (105,887 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `agx-nano` | `mms-agx-nano` | `agx` | 105,443 | ~169 KB | Browser + Python (pure NumPy) | Aghul (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ahk-nano` | `mms-ahk-nano` | `ahk` | 105,147 | ~169 KB | Browser + Python (pure NumPy) | Akha (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `aia-nano` | `mms-aia-nano` | `aia` | 105,073 | ~168 KB | Browser + Python (pure NumPy) | Arosi (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ak-nano` | `mms-aka-nano` | `ak_GH` | 164,355 | ~168 KB | Browser + Python (pure NumPy) | Akan (164,355 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `akb-nano` | `mms-akb-nano` | `akb` | 105,443 | ~169 KB | Browser + Python (pure NumPy) | Batak Angkola (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ake-nano` | `mms-ake-nano` | `ake` | 105,295 | ~168 KB | Browser + Python (pure NumPy) | Akawaio (105,295 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `akp-nano` | `mms-akp-nano` | `akp` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Siwu (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `alp-nano` | `mms-alp-nano` | `alp` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Alune (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `alt-nano` | `mms-alt-nano` | `alt` | 106,331 | ~172 KB | Browser + Python (pure NumPy) | Southern Altai (106,331 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `alz-nano` | `mms-alz-nano` | `alz` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Alur (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `am-nano` | `mms-amh-nano` | `am_ET` | 164,207 | ~167 KB | Python (`sanotts[uroman]`) | Amharic (164,207 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (install `pip install "sanotts[uroman]"`) |
| `ame-nano` | `mms-ame-nano` | `ame` | 105,813 | ~170 KB | Browser + Python (pure NumPy) | Yanesha' (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `amf-nano` | `mms-amf-nano` | `amf` | 104,999 | ~167 KB | Browser + Python (pure NumPy) | Hamer-Banna (104,999 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ami-nano` | `mms-ami-nano` | `ami` | 104,851 | ~167 KB | Browser + Python (pure NumPy) | Amis (104,851 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `amk-nano` | `mms-amk-nano` | `amk` | 105,517 | ~168 KB | Browser + Python (pure NumPy) | Ambai (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `apb-nano` | `mms-apb-nano` | `apb` | 105,739 | ~170 KB | Browser + Python (pure NumPy) | Sa'a (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `apr-nano` | `mms-apr-nano` | `apr` | 105,221 | ~168 KB | Browser + Python (pure NumPy) | Arop-Lokep (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `arl-nano` | `mms-arl-nano` | `arl` | 105,443 | ~169 KB | Browser + Python (pure NumPy) | Arabela (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ata-nano` | `mms-ata-nano` | `ata` | 105,369 | ~169 KB | Browser + Python (pure NumPy) | Pele-Ata (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `atb-nano` | `mms-atb-nano` | `atb` | 106,627 | ~173 KB | Browser + Python (pure NumPy) | Zaiwa (106,627 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `atg-nano` | `mms-atg-nano` | `atg` | 106,627 | ~173 KB | Browser + Python (pure NumPy) | Ivbie North-Okpela-Arhe (106,627 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ati-nano` | `mms-ati-nano` | `ati` | 105,221 | ~168 KB | Browser + Python (pure NumPy) | Attié (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ava-nano` | `mms-ava-nano` | `ava` | 105,665 | ~169 KB | Browser + Python (pure NumPy) | Avaric (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `avu-nano` | `mms-avu-nano` | `avu` | 107,145 | ~175 KB | Browser + Python (pure NumPy) | Avokaya (107,145 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `awa-nano` | `mms-awa-nano` | `awa` | 108,699 | ~182 KB | Browser + Python (pure NumPy) | Awadhi (108,699 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `awb-nano` | `mms-awb-nano` | `awb` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Awa (Papua New Guinea) (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ay-nano` | `mms-ayr-nano` | `ay_BO` | 165,169 | ~170 KB | Browser + Python (pure NumPy) | Aymara (165,169 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `az-nano` | `mms-azj-script_latin-nano` | `az_AZ` | 165,243 | ~171 KB | Browser + Python (pure NumPy) | Azerbaijani (165,243 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `azb-nano` | `mms-azb-nano` | `azb` | 105,813 | ~169 KB | Browser + Python (pure NumPy) | South Azerbaijani (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `azg-nano` | `mms-azg-nano` | `azg` | 105,813 | ~169 KB | Browser + Python (pure NumPy) | San Pedro Amuzgos Amuzgo (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `azj-cyrillic-nano` | `mms-azj-script_cyrillic-nano` | `azj` | 105,665 | ~170 KB | Browser + Python (pure NumPy) | North Azerbaijani (Cyrillic) (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `azz-nano` | `mms-azz-nano` | `azz` | 105,369 | ~168 KB | Browser + Python (pure NumPy) | Highland Puebla Nahuatl (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ba-nano` | `mms-bak-nano` | `ba_RU` | 165,613 | ~172 KB | Browser + Python (pure NumPy) | Bashkir (165,613 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ban-nano` | `mms-ban-nano` | `ban_ID` | 163,985 | ~167 KB | Browser + Python (pure NumPy) | Balinese (163,985 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bao-nano` | `mms-bao-nano` | `bao` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Waimaha (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bba-nano` | `mms-bba-nano` | `bba` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Baatonum (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bbb-nano` | `mms-bbb-nano` | `bbb` | 104,555 | ~165 KB | Browser + Python (pure NumPy) | Barai (104,555 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bbc-nano` | `mms-bbc-nano` | `bbc` | 105,073 | ~168 KB | Browser + Python (pure NumPy) | Batak Toba (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bcl-nano` | `mms-bcl-nano` | `bcl_PH` | 164,429 | ~168 KB | Browser + Python (pure NumPy) | Central Bikol (164,429 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bdh-nano` | `mms-bdh-nano` | `bdh` | 105,813 | ~171 KB | Browser + Python (pure NumPy) | Baka (South Sudan) (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bdv-nano` | `mms-bdv-nano` | `bdv` | 105,813 | ~170 KB | Browser + Python (pure NumPy) | Bodo Parja (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bem-nano` | `mms-bem-nano` | `bem_ZM` | 164,577 | ~168 KB | Browser + Python (pure NumPy) | Bemba (164,577 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bfz-nano` | `mms-bfz-nano` | `bfz` | 107,589 | ~177 KB | Browser + Python (pure NumPy) | Mahasu Pahari (107,589 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bgc-nano` | `mms-bgc-nano` | `bgc` | 107,589 | ~176 KB | Browser + Python (pure NumPy) | Haryanvi (107,589 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bgr-nano` | `mms-bgr-nano` | `bgr` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Bawm Chin (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bgt-nano` | `mms-bgt-nano` | `bgt` | 104,777 | ~167 KB | Browser + Python (pure NumPy) | Bughotu (104,777 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bht-nano` | `mms-bht-nano` | `bht` | 107,885 | ~177 KB | Browser + Python (pure NumPy) | Bhattiyali (107,885 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bib-nano` | `mms-bib-nano` | `bib` | 105,443 | ~169 KB | Browser + Python (pure NumPy) | Bissa (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bim-nano` | `mms-bim-nano` | `bim` | 105,221 | ~168 KB | Browser + Python (pure NumPy) | Bimoba (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bis-nano` | `mms-bis-nano` | `bis` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Bislama (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `biv-nano` | `mms-biv-nano` | `biv` | 105,739 | ~170 KB | Browser + Python (pure NumPy) | Southern Birifor (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bjr-nano` | `mms-bjr-nano` | `bjr` | 105,813 | ~170 KB | Browser + Python (pure NumPy) | Binumarien (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bjv-nano` | `mms-bjv-nano` | `bjv` | 105,221 | ~168 KB | Browser + Python (pure NumPy) | Bedjond (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bjz-nano` | `mms-bjz-nano` | `bjz` | 106,405 | ~171 KB | Browser + Python (pure NumPy) | Baruga (106,405 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bkd-nano` | `mms-bkd-nano` | `bkd` | 106,035 | ~170 KB | Browser + Python (pure NumPy) | Binukid (106,035 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `blh-nano` | `mms-blh-nano` | `blh` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Kuwaa (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `blz-nano` | `mms-blz-nano` | `blz` | 104,999 | ~168 KB | Browser + Python (pure NumPy) | Balantak (104,999 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bm-nano` | `mms-bam-nano` | `bm_ML` | 164,799 | ~169 KB | Browser + Python (pure NumPy) | Bambara (164,799 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bmr-nano` | `mms-bmr-nano` | `bmr` | 105,147 | ~167 KB | Browser + Python (pure NumPy) | Muinane (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bmu-nano` | `mms-bmu-nano` | `bmu` | 105,813 | ~170 KB | Browser + Python (pure NumPy) | Somba-Siawari (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bno-nano` | `mms-bno-nano` | `bno` | 105,369 | ~169 KB | Browser + Python (pure NumPy) | Bantoanon (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bnp-nano` | `mms-bnp-nano` | `bnp` | 105,443 | ~169 KB | Browser + Python (pure NumPy) | Bola (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bo-nano` | `mms-bod-nano` | `bo_CN` | 166,575 | ~176 KB | Browser + Python (pure NumPy) | Tibetan (166,575 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `boa-nano` | `mms-boa-nano` | `boa` | 106,257 | ~171 KB | Browser + Python (pure NumPy) | Bora (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `boj-nano` | `mms-boj-nano` | `boj` | 105,739 | ~170 KB | Browser + Python (pure NumPy) | Anjam (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `box-nano` | `mms-box-nano` | `box` | 106,553 | ~174 KB | Browser + Python (pure NumPy) | Buamu (106,553 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bpr-nano` | `mms-bpr-nano` | `bpr` | 105,887 | ~170 KB | Browser + Python (pure NumPy) | Koronadal Blaan (105,887 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bps-nano` | `mms-bps-nano` | `bps` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Sarangani Blaan (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bqc-nano` | `mms-bqc-nano` | `bqc` | 106,405 | ~173 KB | Browser + Python (pure NumPy) | Boko (Benin) (106,405 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bqp-nano` | `mms-bqp-nano` | `bqp` | 107,219 | ~175 KB | Browser + Python (pure NumPy) | Busa (107,219 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bru-nano` | `mms-bru-nano` | `bru` | 106,479 | ~173 KB | Browser + Python (pure NumPy) | Eastern Bru (106,479 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bsq-nano` | `mms-bsq-nano` | `bsq` | 107,367 | ~176 KB | Browser + Python (pure NumPy) | Bassa (107,367 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bss-nano` | `mms-bss-nano` | `bss` | 107,293 | ~176 KB | Browser + Python (pure NumPy) | Akoose (107,293 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `btd-nano` | `mms-btd-nano` | `btd` | 105,739 | ~170 KB | Browser + Python (pure NumPy) | Batak Dairi (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bts-nano` | `mms-bts-nano` | `bts` | 104,999 | ~167 KB | Browser + Python (pure NumPy) | Batak Simalungun (104,999 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `btx-nano` | `mms-btx-nano` | `btx` | 105,517 | ~168 KB | Browser + Python (pure NumPy) | Batak Karo (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bud-nano` | `mms-bud-nano` | `bud` | 106,701 | ~174 KB | Browser + Python (pure NumPy) | Ntcham (106,701 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bus-nano` | `mms-bus-nano` | `bus` | 106,479 | ~173 KB | Browser + Python (pure NumPy) | Bokobaru (106,479 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bvz-nano` | `mms-bvz-nano` | `bvz` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Bauzi (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bwu-nano` | `mms-bwu-nano` | `bwu` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Buli (Ghana) (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `byr-nano` | `mms-byr-nano` | `byr` | 105,665 | ~170 KB | Browser + Python (pure NumPy) | Baruya (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bzh-nano` | `mms-bzh-nano` | `bzh` | 105,961 | ~171 KB | Browser + Python (pure NumPy) | Mapos Buang (105,961 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `bzj-nano` | `mms-bzj-nano` | `bzj` | 105,073 | ~168 KB | Browser + Python (pure NumPy) | Belize Kriol English (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `caa-nano` | `mms-caa-nano` | `caa` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Chortí (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cab-nano` | `mms-cab-nano` | `cab` | 105,369 | ~169 KB | Browser + Python (pure NumPy) | Garifuna (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cac-sanmateoixtatan-nano` | `mms-cac-dialect_sanmateoixtatan-nano` | `cac` | 106,183 | ~172 KB | Browser + Python (pure NumPy) | Chuj (San Mateo Ixtatan) (106,183 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cac-sansebastiancoatan-nano` | `mms-cac-dialect_sansebastiancoatan-nano` | `cac` | 106,405 | ~172 KB | Browser + Python (pure NumPy) | Chuj (San Sebastian Coatan) (106,405 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cak-central-nano` | `mms-cak-dialect_central-nano` | `cak` | 106,257 | ~171 KB | Browser + Python (pure NumPy) | Kaqchikel (Central) (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cak-santamariadejesus-nano` | `mms-cak-dialect_santamariadejesus-nano` | `cak` | 105,517 | ~168 KB | Browser + Python (pure NumPy) | Kaqchikel (Santa Maria de Jesus) (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cak-santodomingoxenacoj-nano` | `mms-cak-dialect_santodomingoxenacoj-nano` | `cak` | 106,331 | ~172 KB | Browser + Python (pure NumPy) | Kaqchikel (Santo Domingo Xenacoj) (106,331 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cak-southcentral-nano` | `mms-cak-dialect_southcentral-nano` | `cak` | 105,517 | ~168 KB | Browser + Python (pure NumPy) | Kaqchikel (South Central) (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cak-western-nano` | `mms-cak-dialect_western-nano` | `cak` | 105,591 | ~168 KB | Browser + Python (pure NumPy) | Kaqchikel (Western) (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cak-yepocapa-nano` | `mms-cak-dialect_yepocapa-nano` | `cak` | 105,073 | ~167 KB | Browser + Python (pure NumPy) | Kaqchikel (Yepocapa) (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cap-nano` | `mms-cap-nano` | `cap` | 106,183 | ~172 KB | Browser + Python (pure NumPy) | Chipaya (106,183 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `car-nano` | `mms-car-nano` | `car` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Galibi Carib (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cas-nano` | `mms-cas-nano` | `cas` | 107,293 | ~175 KB | Browser + Python (pure NumPy) | Tsimané (107,293 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cax-nano` | `mms-cax-nano` | `cax` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Chiquitano (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cbc-nano` | `mms-cbc-nano` | `cbc` | 106,109 | ~171 KB | Browser + Python (pure NumPy) | Carapana (106,109 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cbi-nano` | `mms-cbi-nano` | `cbi` | 106,405 | ~173 KB | Browser + Python (pure NumPy) | Chachi (106,405 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cbr-nano` | `mms-cbr-nano` | `cbr` | 105,739 | ~170 KB | Browser + Python (pure NumPy) | Cashibo-Cacataibo (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cbs-nano` | `mms-cbs-nano` | `cbs` | 106,331 | ~172 KB | Browser + Python (pure NumPy) | Cashinahua (106,331 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cbt-nano` | `mms-cbt-nano` | `cbt` | 105,073 | ~168 KB | Browser + Python (pure NumPy) | Chayahuita (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cbu-nano` | `mms-cbu-nano` | `cbu` | 106,183 | ~172 KB | Browser + Python (pure NumPy) | Candoshi-Shapra (106,183 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cbv-nano` | `mms-cbv-nano` | `cbv` | 106,405 | ~173 KB | Browser + Python (pure NumPy) | Cacua (106,405 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cce-nano` | `mms-cce-nano` | `cce` | 105,221 | ~168 KB | Browser + Python (pure NumPy) | Chopi (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cco-nano` | `mms-cco-nano` | `cco` | 106,405 | ~172 KB | Browser + Python (pure NumPy) | Comaltepec Chinantec (106,405 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ceb-nano` | `mms-ceb-nano` | `ceb_PH` | 165,169 | ~170 KB | Browser + Python (pure NumPy) | Cebuano (165,169 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ceg-nano` | `mms-ceg-nano` | `ceg` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Chamacoco (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cek-nano` | `mms-cek-nano` | `cek` | 105,665 | ~169 KB | Browser + Python (pure NumPy) | Eastern Khumi Chin (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cfm-nano` | `mms-cfm-nano` | `cfm` | 105,443 | ~168 KB | Browser + Python (pure NumPy) | Falam Chin (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cgc-nano` | `mms-cgc-nano` | `cgc` | 105,221 | ~168 KB | Browser + Python (pure NumPy) | Kagayanen (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `che-nano` | `mms-che-nano` | `che` | 105,591 | ~168 KB | Browser + Python (pure NumPy) | Chechen (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `chf-nano` | `mms-chf-nano` | `chf` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Tabasco Chontal (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `chz-nano` | `mms-chz-nano` | `chz` | 106,701 | ~174 KB | Browser + Python (pure NumPy) | Ozumacín Chinantec (106,701 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cjo-nano` | `mms-cjo-nano` | `cjo` | 105,591 | ~168 KB | Browser + Python (pure NumPy) | Ashéninka Pajonal (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cjp-nano` | `mms-cjp-nano` | `cjp` | 106,109 | ~171 KB | Browser + Python (pure NumPy) | Cabécar (106,109 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cjs-nano` | `mms-cjs-nano` | `cjs` | 105,813 | ~170 KB | Browser + Python (pure NumPy) | Shor (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cko-nano` | `mms-cko-nano` | `cko` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Anufo (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cle-nano` | `mms-cle-nano` | `cle` | 106,183 | ~172 KB | Browser + Python (pure NumPy) | Lealao Chinantec (106,183 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cme-nano` | `mms-cme-nano` | `cme` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Cerma (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cmo-khmer-nano` | `mms-cmo-script_khmer-nano` | `cmo` | 107,071 | ~175 KB | Browser + Python (pure NumPy) | Central Mnong (Khmer) (107,071 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cmo-latin-nano` | `mms-cmo-script_latin-nano` | `cmo` | 106,479 | ~173 KB | Browser + Python (pure NumPy) | Central Mnong (Latin) (106,479 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cnh-nano` | `mms-cnh-nano` | `cnh` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Hakha Chin (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cni-nano` | `mms-cni-nano` | `cni` | 105,221 | ~168 KB | Browser + Python (pure NumPy) | Asháninka (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cnl-nano` | `mms-cnl-nano` | `cnl` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Lalana Chinantec (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cnt-nano` | `mms-cnt-nano` | `cnt` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Tepetotutla Chinantec (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `coe-nano` | `mms-coe-nano` | `coe` | 106,035 | ~171 KB | Browser + Python (pure NumPy) | Koreguaje (106,035 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cof-nano` | `mms-cof-nano` | `cof` | 105,443 | ~168 KB | Browser + Python (pure NumPy) | Colorado (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cok-nano` | `mms-cok-nano` | `cok` | 105,665 | ~169 KB | Browser + Python (pure NumPy) | Santa Teresa Cora (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `con-nano` | `mms-con-nano` | `con` | 105,665 | ~169 KB | Browser + Python (pure NumPy) | Cofán (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cot-nano` | `mms-cot-nano` | `cot` | 106,035 | ~170 KB | Browser + Python (pure NumPy) | Caquinte (106,035 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cpa-nano` | `mms-cpa-nano` | `cpa` | 106,035 | ~170 KB | Browser + Python (pure NumPy) | Palantla Chinantec (106,035 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cpb-nano` | `mms-cpb-nano` | `cpb` | 106,331 | ~172 KB | Browser + Python (pure NumPy) | Ucayali-Yurúa Ashéninka (106,331 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cpu-nano` | `mms-cpu-nano` | `cpu` | 106,183 | ~169 KB | Browser + Python (pure NumPy) | Pichis Ashéninka (106,183 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `crh-nano` | `mms-crh-nano` | `crh` | 106,183 | ~170 KB | Browser + Python (pure NumPy) | Crimean Tatar (106,183 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `crk-latin-nano` | `mms-crk-script_latin-nano` | `crk` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Plains Cree (Latin) (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `crk-syllabics-nano` | `mms-crk-script_syllabics-nano` | `crk` | 108,773 | ~181 KB | Browser + Python (pure NumPy) | Plains Cree (Syllabics) (108,773 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `crn-nano` | `mms-crn-nano` | `crn` | 105,665 | ~170 KB | Browser + Python (pure NumPy) | El Nayar Cora (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `crs-nano` | `mms-crs-nano` | `crs` | 105,591 | ~168 KB | Browser + Python (pure NumPy) | Seselwa Creole French (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cso-nano` | `mms-cso-nano` | `cso` | 105,813 | ~171 KB | Browser + Python (pure NumPy) | Sochiapam Chinantec (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ctd-nano` | `mms-ctd-nano` | `ctd` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Tedim Chin (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cto-nano` | `mms-cto-nano` | `cto` | 106,035 | ~171 KB | Browser + Python (pure NumPy) | Emberá-Catío (106,035 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ctu-nano` | `mms-ctu-nano` | `ctu` | 105,665 | ~169 KB | Browser + Python (pure NumPy) | Chol (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cuc-nano` | `mms-cuc-nano` | `cuc` | 105,887 | ~171 KB | Browser + Python (pure NumPy) | Usila Chinantec (105,887 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cui-nano` | `mms-cui-nano` | `cui` | 105,739 | ~169 KB | Browser + Python (pure NumPy) | Cuiba (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cuk-nano` | `mms-cuk-nano` | `cuk` | 105,591 | ~168 KB | Browser + Python (pure NumPy) | San Blas Kuna (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cv-nano` | `mms-chv-nano` | `cv_RU` | 165,021 | ~170 KB | Browser + Python (pure NumPy) | Chuvash (165,021 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cwe-nano` | `mms-cwe-nano` | `cwe` | 105,221 | ~168 KB | Browser + Python (pure NumPy) | Kwere (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cwt-nano` | `mms-cwt-nano` | `cwt` | 105,369 | ~169 KB | Browser + Python (pure NumPy) | Kuwaataay (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `cya-nano` | `mms-cya-nano` | `cya` | 105,665 | ~170 KB | Browser + Python (pure NumPy) | Nopala Chatino (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `daa-nano` | `mms-daa-nano` | `daa` | 105,221 | ~169 KB | Browser + Python (pure NumPy) | Dangaléat (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dah-nano` | `mms-dah-nano` | `dah` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Gwahatike (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dar-nano` | `mms-dar-nano` | `dar` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Dargwa (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ded-nano` | `mms-ded-nano` | `ded` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Dedua (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `des-nano` | `mms-des-nano` | `des` | 106,331 | ~172 KB | Browser + Python (pure NumPy) | Desano (106,331 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dga-nano` | `mms-dga-nano` | `dga` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Southern Dagaare (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dgi-nano` | `mms-dgi-nano` | `dgi` | 106,849 | ~174 KB | Browser + Python (pure NumPy) | Northern Dagara (106,849 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dgr-nano` | `mms-dgr-nano` | `dgr` | 106,183 | ~171 KB | Browser + Python (pure NumPy) | Tlicho (106,183 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dig-nano` | `mms-dig-nano` | `dig` | 105,295 | ~168 KB | Browser + Python (pure NumPy) | Digo (105,295 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dik-nano` | `mms-dik-nano` | `dik` | 105,369 | ~169 KB | Browser + Python (pure NumPy) | Southwestern Dinka (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `div-nano` | `mms-div-nano` | `div` | 106,849 | ~174 KB | Browser + Python (pure NumPy) | Dhivehi (106,849 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `djk-nano` | `mms-djk-nano` | `djk` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Eastern Maroon Creole (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dnj-blowowest-nano` | `mms-dnj-dialect_blowowest-nano` | `dnj` | 105,295 | ~169 KB | Browser + Python (pure NumPy) | Dan (Blowo West) (105,295 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dnj-gweetaawueast-nano` | `mms-dnj-dialect_gweetaawueast-nano` | `dnj` | 105,591 | ~170 KB | Browser + Python (pure NumPy) | Dan (Gweetaawu East) (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dop-nano` | `mms-dop-nano` | `dop` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Lukpa (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dso-nano` | `mms-dso-nano` | `dso` | 105,369 | ~168 KB | Browser + Python (pure NumPy) | Desiya (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dtp-nano` | `mms-dtp-nano` | `dtp` | 105,295 | ~168 KB | Browser + Python (pure NumPy) | Kadazan Dusun (105,295 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dts-nano` | `mms-dts-nano` | `dts` | 104,999 | ~167 KB | Browser + Python (pure NumPy) | Toro So Dogon (104,999 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dug-nano` | `mms-dug-nano` | `dug` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Duruma (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dwr-nano` | `mms-dwr-nano` | `dwr` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Dawro (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dyi-nano` | `mms-dyi-nano` | `dyi` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Djimini Senoufo (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dyo-nano` | `mms-dyo-nano` | `dyo` | 105,443 | ~169 KB | Browser + Python (pure NumPy) | Jola-Fonyi (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dyu-nano` | `mms-dyu-nano` | `dyu_CI` | 164,503 | ~168 KB | Browser + Python (pure NumPy) | Dyula (164,503 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `dzo-nano` | `mms-dzo-nano` | `dzo` | 107,219 | ~176 KB | Browser + Python (pure NumPy) | Dzongkha (107,219 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ee-nano` | `mms-ewe-nano` | `ee_GH` | 165,909 | ~173 KB | Browser + Python (pure NumPy) | Ewe (165,909 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `emp-nano` | `mms-emp-nano` | `emp` | 107,145 | ~175 KB | Browser + Python (pure NumPy) | Northern Emberá (107,145 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `enb-nano` | `mms-enb-nano` | `enb` | 105,221 | ~168 KB | Browser + Python (pure NumPy) | Markweeta (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ese-nano` | `mms-ese-nano` | `ese` | 106,331 | ~173 KB | Browser + Python (pure NumPy) | Ese Ejja (106,331 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `eza-nano` | `mms-eza-nano` | `eza` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Ezaa (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `fal-nano` | `mms-fal-nano` | `fal` | 105,739 | ~170 KB | Browser + Python (pure NumPy) | South Fali (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `fao-nano` | `mms-fao-nano` | `fao` | 105,665 | ~168 KB | Browser + Python (pure NumPy) | Faroese (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `far-nano` | `mms-far-nano` | `far` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Fataleka (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ff-nano` | `mms-ful-nano` | `ff_SN` | 165,169 | ~170 KB | Browser + Python (pure NumPy) | Fula (165,169 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `fj-nano` | `mms-fij-nano` | `fj_FJ` | 164,799 | ~169 KB | Browser + Python (pure NumPy) | Fijian (164,799 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `fon-nano` | `mms-fon-nano` | `fon_BJ` | 165,539 | ~172 KB | Browser + Python (pure NumPy) | Fon (165,539 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `frd-nano` | `mms-frd-nano` | `frd` | 105,073 | ~168 KB | Browser + Python (pure NumPy) | Fordata (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gag-cyrillic-nano` | `mms-gag-script_cyrillic-nano` | `gag` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Gagauz (Cyrillic) (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gag-latin-nano` | `mms-gag-script_latin-nano` | `gag` | 105,739 | ~169 KB | Browser + Python (pure NumPy) | Gagauz (Latin) (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gai-nano` | `mms-gai-nano` | `gai` | 105,369 | ~168 KB | Browser + Python (pure NumPy) | Borei (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gam-nano` | `mms-gam-nano` | `gam` | 105,295 | ~168 KB | Browser + Python (pure NumPy) | Kandawo (105,295 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gbi-nano` | `mms-gbi-nano` | `gbi` | 105,443 | ~169 KB | Browser + Python (pure NumPy) | Galela (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gbo-nano` | `mms-gbo-nano` | `gbo` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Northern Grebo (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gde-nano` | `mms-gde-nano` | `gde` | 105,739 | ~169 KB | Browser + Python (pure NumPy) | Gude (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `geb-nano` | `mms-geb-nano` | `geb` | 105,443 | ~168 KB | Browser + Python (pure NumPy) | Kire (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gil-nano` | `mms-gil-nano` | `gil` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Gilbertese (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gkn-nano` | `mms-gkn-nano` | `gkn` | 106,997 | ~174 KB | Browser + Python (pure NumPy) | Gokana (106,997 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `glk-nano` | `mms-glk-nano` | `glk` | 105,813 | ~170 KB | Browser + Python (pure NumPy) | Gilaki (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gmv-nano` | `mms-gmv-nano` | `gmv` | 105,221 | ~168 KB | Browser + Python (pure NumPy) | Gamo (105,221 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gn-nano` | `mms-grn-nano` | `gn_PY` | 166,057 | ~173 KB | Browser + Python (pure NumPy) | Guaraní (166,057 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gnd-nano` | `mms-gnd-nano` | `gnd` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Zulgo-Gemzek (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gng-nano` | `mms-gng-nano` | `gng` | 106,183 | ~172 KB | Browser + Python (pure NumPy) | Ngangam (106,183 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gof-latin-nano` | `mms-gof-script_latin-nano` | `gof` | 105,073 | ~168 KB | Browser + Python (pure NumPy) | Gofa (Latin) (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gog-nano` | `mms-gog-nano` | `gog` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Gogo (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gor-nano` | `mms-gor-nano` | `gor` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Gorontalo (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gqr-nano` | `mms-gqr-nano` | `gqr` | 105,073 | ~168 KB | Browser + Python (pure NumPy) | Gor (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `grc-nano` | `mms-grc-nano` | `grc` | 111,733 | ~192 KB | Browser + Python (pure NumPy) | Ancient Greek (to 1453) (111,733 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `grt-nano` | `mms-grt-nano` | `grt` | 107,589 | ~177 KB | Browser + Python (pure NumPy) | Garo (107,589 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gso-nano` | `mms-gso-nano` | `gso` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Southwest Gbaya (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gub-nano` | `mms-gub-nano` | `gub` | 105,295 | ~168 KB | Browser + Python (pure NumPy) | Guajajára (105,295 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `guc-nano` | `mms-guc-nano` | `guc` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Wayuu (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `guh-nano` | `mms-guh-nano` | `guh` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Guahibo (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `guk-nano` | `mms-guk-nano` | `guk` | 104,999 | ~167 KB | Python (`sanotts[uroman]`) | Gumuz (104,999 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (install `pip install "sanotts[uroman]"`) |
| `gum-nano` | `mms-gum-nano` | `gum` | 106,109 | ~171 KB | Browser + Python (pure NumPy) | Guambiano (106,109 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `guo-nano` | `mms-guo-nano` | `guo` | 105,739 | ~170 KB | Browser + Python (pure NumPy) | Guayabero (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gux-nano` | `mms-gux-nano` | `gux` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Gourmanchéma (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gvc-nano` | `mms-gvc-nano` | `gvc` | 106,109 | ~170 KB | Browser + Python (pure NumPy) | Guanano (106,109 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gvl-nano` | `mms-gvl-nano` | `gvl` | 106,849 | ~174 KB | Browser + Python (pure NumPy) | Gulay (106,849 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gwi-nano` | `mms-gwi-nano` | `gwi` | 106,331 | ~172 KB | Browser + Python (pure NumPy) | Gwichʼin (106,331 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gym-nano` | `mms-gym-nano` | `gym` | 106,479 | ~173 KB | Browser + Python (pure NumPy) | Ngäbere (106,479 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `gyr-nano` | `mms-gyr-nano` | `gyr` | 106,183 | ~172 KB | Browser + Python (pure NumPy) | Guarayu (106,183 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ha-nano` | `mms-hau-nano` | `ha_NG` | 164,651 | ~169 KB | Browser + Python (pure NumPy) | Hausa (164,651 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hag-nano` | `mms-hag-nano` | `hag` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Hanga (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hak-nano` | `mms-hak-nano` | `hak` | 106,109 | ~171 KB | Browser + Python (pure NumPy) | Hakka Chinese (106,109 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hay-nano` | `mms-hay-nano` | `hay` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Haya (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `heh-nano` | `mms-heh-nano` | `heh` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Hehe (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hif-nano` | `mms-hif-nano` | `hif` | 105,887 | ~170 KB | Browser + Python (pure NumPy) | Fiji Hindi (105,887 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hig-nano` | `mms-hig-nano` | `hig` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Kamwe (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hil-nano` | `mms-hil-nano` | `hil_PH` | 165,243 | ~171 KB | Browser + Python (pure NumPy) | Hiligaynon (165,243 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hlt-nano` | `mms-hlt-nano` | `hlt` | 104,999 | ~167 KB | Browser + Python (pure NumPy) | Matu Chin (104,999 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hnn-nano` | `mms-hnn-nano` | `hnn` | 104,481 | ~165 KB | Browser + Python (pure NumPy) | Hanunoo (104,481 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hns-nano` | `mms-hns-nano` | `hns` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Caribbean Hindustani (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hoy-nano` | `mms-hoy-nano` | `hoy` | 107,441 | ~176 KB | Browser + Python (pure NumPy) | Holiya (107,441 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ht-nano` | `mms-hat-nano` | `ht_HT` | 164,503 | ~168 KB | Browser + Python (pure NumPy) | Haitian Creole (164,503 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hto-nano` | `mms-hto-nano` | `hto` | 105,813 | ~170 KB | Browser + Python (pure NumPy) | Minica Huitoto (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hub-nano` | `mms-hub-nano` | `hub` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Huambisa (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hui-nano` | `mms-hui-nano` | `hui` | 104,925 | ~168 KB | Browser + Python (pure NumPy) | Huli (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hus-centralveracruz-nano` | `mms-hus-dialect_centralveracruz-nano` | `hus` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Huastec (Central Veracruz) (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hus-westernpotosino-nano` | `mms-hus-dialect_westernpotosino-nano` | `hus` | 106,257 | ~172 KB | Browser + Python (pure NumPy) | Huastec (Western Potosino) (106,257 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `huu-nano` | `mms-huu-nano` | `huu` | 105,665 | ~169 KB | Browser + Python (pure NumPy) | Murui Huitoto (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `huv-nano` | `mms-huv-nano` | `huv` | 105,665 | ~169 KB | Browser + Python (pure NumPy) | San Mateo Del Mar Huave (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hvn-nano` | `mms-hvn-nano` | `hvn` | 104,925 | ~167 KB | Browser + Python (pure NumPy) | Sabu (104,925 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `hwc-nano` | `mms-hwc-nano` | `hwc` | 105,739 | ~170 KB | Browser + Python (pure NumPy) | Hawai'i Creole English (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `iba-nano` | `mms-iba-nano` | `iba` | 105,073 | ~167 KB | Browser + Python (pure NumPy) | Iban (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `icr-nano` | `mms-icr-nano` | `icr` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Islander Creole English (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ifb-nano` | `mms-ifb-nano` | `ifb` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Batad Ifugao (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ifk-nano` | `mms-ifk-nano` | `ifk` | 105,443 | ~169 KB | Browser + Python (pure NumPy) | Tuwali Ifugao (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ifu-nano` | `mms-ifu-nano` | `ifu` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Mayoyao Ifugao (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ify-nano` | `mms-ify-nano` | `ify` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Keley-I Kallahan (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ign-nano` | `mms-ign-nano` | `ign` | 106,109 | ~171 KB | Browser + Python (pure NumPy) | Ignaciano (106,109 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ikk-nano` | `mms-ikk-nano` | `ikk` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Ika (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ilo-nano` | `mms-ilo-nano` | `ilo_PH` | 165,169 | ~170 KB | Browser + Python (pure NumPy) | Ilocano (165,169 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `imo-nano` | `mms-imo-nano` | `imo` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Imbongu (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `inb-nano` | `mms-inb-nano` | `inb` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Inga (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `iou-nano` | `mms-iou-nano` | `iou` | 105,739 | ~170 KB | Browser + Python (pure NumPy) | Tuma-Irumu (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ipi-nano` | `mms-ipi-nano` | `ipi` | 104,703 | ~167 KB | Browser + Python (pure NumPy) | Ipili (104,703 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `iqw-nano` | `mms-iqw-nano` | `iqw` | 106,331 | ~172 KB | Browser + Python (pure NumPy) | Ikwo (106,331 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `irk-nano` | `mms-irk-nano` | `irk` | 105,369 | ~169 KB | Browser + Python (pure NumPy) | Iraqw (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `itv-nano` | `mms-itv-nano` | `itv` | 105,147 | ~168 KB | Browser + Python (pure NumPy) | Itawit (105,147 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ixl-sangasparchajul-nano` | `mms-ixl-dialect_sangasparchajul-nano` | `ixl` | 105,369 | ~168 KB | Browser + Python (pure NumPy) | Ixil (San Gaspar Chajul) (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ixl-sanjuancotzal-nano` | `mms-ixl-dialect_sanjuancotzal-nano` | `ixl` | 106,035 | ~171 KB | Browser + Python (pure NumPy) | Ixil (San Juan Cotzal) (106,035 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ixl-santamarianebaj-nano` | `mms-ixl-dialect_santamarianebaj-nano` | `ixl` | 106,035 | ~171 KB | Browser + Python (pure NumPy) | Ixil (Santa Maria Nebaj) (106,035 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `izr-nano` | `mms-izr-nano` | `izr` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Izere (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `izz-nano` | `mms-izz-nano` | `izz` | 106,479 | ~173 KB | Browser + Python (pure NumPy) | Izii (106,479 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `jac-nano` | `mms-jac-nano` | `jac` | 105,369 | ~168 KB | Browser + Python (pure NumPy) | Popti' (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `jam-nano` | `mms-jam-nano` | `jam` | 105,073 | ~167 KB | Browser + Python (pure NumPy) | Jamaican Patois (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `jbu-nano` | `mms-jbu-nano` | `jbu` | 106,479 | ~173 KB | Browser + Python (pure NumPy) | Jukun Takum (106,479 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `jic-nano` | `mms-jic-nano` | `jic` | 106,109 | ~171 KB | Browser + Python (pure NumPy) | Tol (106,109 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `jiv-nano` | `mms-jiv-nano` | `jiv` | 104,851 | ~167 KB | Browser + Python (pure NumPy) | Shuar (104,851 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `juy-nano` | `mms-juy-nano` | `juy` | 105,813 | ~170 KB | Browser + Python (pure NumPy) | Juray (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `jv-nano` | `mms-jav-nano` | `jv_ID` | 164,059 | ~167 KB | Browser + Python (pure NumPy) | Javanese (164,059 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `jvn-nano` | `mms-jvn-nano` | `jvn` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Caribbean Javanese (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kaa-nano` | `mms-kaa-nano` | `kaa` | 106,405 | ~172 KB | Browser + Python (pure NumPy) | Kara-Kalpak (106,405 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kab-nano` | `mms-kab-nano` | `kab` | 105,739 | ~169 KB | Browser + Python (pure NumPy) | Kabyle (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kac-nano` | `mms-kac-nano` | `kac` | 104,851 | ~166 KB | Browser + Python (pure NumPy) | Kachin (104,851 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kao-nano` | `mms-kao-nano` | `kao` | 105,295 | ~168 KB | Browser + Python (pure NumPy) | Xaasongaxango (105,295 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kaq-nano` | `mms-kaq-nano` | `kaq` | 105,443 | ~169 KB | Browser + Python (pure NumPy) | Capanahua (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kbp-nano` | `mms-kbp-nano` | `kbp` | 106,109 | ~171 KB | Browser + Python (pure NumPy) | Kabiyè (106,109 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kbq-nano` | `mms-kbq-nano` | `kbq` | 105,813 | ~169 KB | Browser + Python (pure NumPy) | Kamano (105,813 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kbr-nano` | `mms-kbr-nano` | `kbr` | 105,295 | ~168 KB | Browser + Python (pure NumPy) | Kafa (105,295 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kca-nano` | `mms-kca-nano` | `kca` | 106,331 | ~172 KB | Browser + Python (pure NumPy) | Khanty (106,331 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kcg-nano` | `mms-kcg-nano` | `kcg` | 105,443 | ~169 KB | Browser + Python (pure NumPy) | Tyap (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kdc-nano` | `mms-kdc-nano` | `kdc` | 104,851 | ~167 KB | Browser + Python (pure NumPy) | Kutu (104,851 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `kde-nano` | `mms-kde-nano` | `kde` | 105,369 | ~168 KB | Browser + Python (pure NumPy) | Makonde (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ki-nano` | `mms-kik-nano` | `ki_KE` | 164,873 | ~169 KB | Browser + Python (pure NumPy) | Kikuyu (164,873 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `km-nano` | `mms-khm-nano` | `km_KH` | 167,611 | ~180 KB | Browser + Python (pure NumPy) | Khmer (167,611 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ky-nano` | `mms-kir-nano` | `ky_KG` | 164,947 | ~169 KB | Browser + Python (pure NumPy) | Kyrgyz (164,947 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `lat-nano` | `mms-lat-nano` | `lat` | 105,073 | ~167 KB | Browser + Python (pure NumPy) | Latin (105,073 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `lg-nano` | `mms-lug-nano` | `lg_UG` | 164,355 | ~167 KB | Browser + Python (pure NumPy) | Luganda (164,355 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `lo-nano` | `mms-lao-nano` | `lo_LA` | 165,909 | ~173 KB | Browser + Python (pure NumPy) | Lao (165,909 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `mad-nano` | `mms-mad-nano` | `mad_ID` | 164,651 | ~169 KB | Browser + Python (pure NumPy) | Madurese (164,651 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `mg-nano` | `mms-mlg-nano` | `mg_MG` | 164,355 | ~168 KB | Browser + Python (pure NumPy) | Malagasy (164,355 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `mhr-nano` | `mms-mhr-nano` | `mhr` | 106,035 | ~170 KB | Browser + Python (pure NumPy) | Eastern Mari (106,035 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `min-nano` | `mms-min-nano` | `min_ID` | 164,725 | ~169 KB | Browser + Python (pure NumPy) | Minangkabau (164,725 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `mn-nano` | `mms-mon-nano` | `mn_MN` | 166,871 | ~177 KB | Browser + Python (pure NumPy) | Mongolian (166,871 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `mos-nano` | `mms-mos-nano` | `mos_BF` | 164,725 | ~168 KB | Browser + Python (pure NumPy) | Mossi (164,725 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ms-nano` | `mms-zlm-nano` | `ms_MY` | 164,651 | ~169 KB | Browser + Python (pure NumPy) | Malay (164,651 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `my-nano` | `mms-mya-nano` | `my_MM` | 166,353 | ~175 KB | Browser + Python (pure NumPy) | Burmese (166,353 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `myv-nano` | `mms-myv-nano` | `myv` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Erzya (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `new-nano` | `mms-new-nano` | `new` | 107,663 | ~177 KB | Browser + Python (pure NumPy) | Newari (Nepal Bhasa) (107,663 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ny-nano` | `mms-nya-nano` | `ny_MW` | 165,021 | ~169 KB | Browser + Python (pure NumPy) | Chichewa (165,021 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `om-nano` | `mms-orm-nano` | `om_ET` | 164,281 | ~168 KB | Browser + Python (pure NumPy) | Oromo (164,281 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `oss-nano` | `mms-oss-nano` | `oss` | 105,443 | ~168 KB | Browser + Python (pure NumPy) | Iron Ossetic (105,443 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `pam-nano` | `mms-pam-nano` | `pam` | 105,369 | ~168 KB | Browser + Python (pure NumPy) | Pampanga (105,369 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `pap-nano` | `mms-pap-nano` | `pap` | 106,701 | ~173 KB | Browser + Python (pure NumPy) | Papiamento (106,701 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `pcm-nano` | `mms-pcm-nano` | `pcm` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Nigerian Pidgin (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `pis-nano` | `mms-pis-nano` | `pis` | 105,591 | ~169 KB | Browser + Python (pure NumPy) | Pijin (105,591 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `quh-nano` | `mms-quh-nano` | `quh_BO` | 165,317 | ~171 KB | Browser + Python (pure NumPy) | South Bolivian Quechua (165,317 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `quy-nano` | `mms-quy-nano` | `quy_PE` | 164,799 | ~169 KB | Browser + Python (pure NumPy) | Ayacucho Quechua (164,799 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `quz-nano` | `mms-quz-nano` | `quz` | 105,665 | ~169 KB | Browser + Python (pure NumPy) | Cusco Quechua (105,665 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `rn-nano` | `mms-run-nano` | `rn_BI` | 164,281 | ~168 KB | Browser + Python (pure NumPy) | Kirundi (164,281 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `rw-nano` | `mms-kin-nano` | `rw_RW` | 165,391 | ~171 KB | Browser + Python (pure NumPy) | Kinyarwanda (165,391 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `sah-nano` | `mms-sah-nano` | `sah` | 106,183 | ~171 KB | Browser + Python (pure NumPy) | Sakha (Yakut) (106,183 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `sg-nano` | `mms-sag-nano` | `sg_CF` | 165,095 | ~170 KB | Browser + Python (pure NumPy) | Sango (165,095 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `sm-nano` | `mms-smo-nano` | `sm_WS` | 164,059 | ~166 KB | Browser + Python (pure NumPy) | Samoan (164,059 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `sn-nano` | `mms-sna-nano` | `sn_ZW` | 164,577 | ~169 KB | Browser + Python (pure NumPy) | Shona (164,577 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `so-nano` | `mms-som-nano` | `so_SO` | 164,133 | ~167 KB | Browser + Python (pure NumPy) | Somali (164,133 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `srn-nano` | `mms-srn-nano` | `srn` | 105,517 | ~169 KB | Browser + Python (pure NumPy) | Sranan Tongo (105,517 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `su-nano` | `mms-sun-nano` | `su_ID` | 164,873 | ~169 KB | Browser + Python (pure NumPy) | Sundanese (164,873 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `taq-nano` | `mms-taq-nano` | `taq` | 105,739 | ~167 KB | Browser + Python (pure NumPy) | Tamasheq (105,739 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `teo-nano` | `mms-teo-nano` | `teo_UG` | 164,133 | ~167 KB | Browser + Python (pure NumPy) | Ateso (164,133 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `tg-nano` | `mms-tgk-nano` | `tg_TJ` | 165,169 | ~170 KB | Browser + Python (pure NumPy) | Tajik (165,169 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `tl-nano` | `mms-tgl-nano` | `tl_PH` | 165,317 | ~169 KB | Browser + Python (pure NumPy) | Tagalog (165,317 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `tpi-nano` | `mms-tpi-nano` | `tpi_PG` | 164,873 | ~170 KB | Browser + Python (pure NumPy) | Tok Pisin (164,873 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `ts-nano` | `mms-tso-nano` | `ts_ZA` | 164,355 | ~168 KB | Browser + Python (pure NumPy) | Tsonga (164,355 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `udm-nano` | `mms-udm-nano` | `udm` | 106,035 | ~170 KB | Browser + Python (pure NumPy) | Udmurt (106,035 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `war-nano` | `mms-war-nano` | `war_PH` | 165,243 | ~170 KB | Browser + Python (pure NumPy) | Waray (165,243 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |
| `yo-nano` | `mms-yor-nano` | `yo_NG` | 165,317 | ~170 KB | Browser + Python (pure NumPy) | Yoruba (165,317 front params + shared universal DSP vocoder, MMS CC-BY-NC-4.0 non-commercial) (pure numpy, zero espeak-ng) |

</details>

---

## License & Commercial Use

- **Repository & bundled runtimes:** **GPL-3.0** ([`LICENSE`](https://github.com/Ampixa/sanoTTS/blob/master/LICENSE)).
- **Core Python runtime (`sanotts`):** **MIT** (pure NumPy; optional `piper` extra uses `piper-tts` GPL-3.0; optional `uroman` extra is Apache-2.0).
- **Per-voice source dataset licenses:** each voice folder's `README.md` documents its exact upstream dataset license (`CC0`, `CC-BY-4.0`, `CC-BY-SA-4.0`, `MIT`, `Apache-2.0`, `GPL-2.0`, or **non-commercial `CC-BY-NC-*`** where applicable).
- **Commercial licensing & custom voices:** contact **Ampixa Labs** — **ashish@ampixa.com** · [https://ampixa.com](https://ampixa.com).

Copyright © 2026 Ampixa Labs.
