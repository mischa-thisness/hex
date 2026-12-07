# Windows 11 RTX 5090 Local STT Model Benchmark & Runtime Analysis

> **Date:** 2026-12-07 · **Hex Build:** Official signed `dev` (`0.0.0-dev-2007` / `v3.7.0`, `dev` `741c789`, `transcribe-cpp 0.6.0` Vulkan) · **GPU:** NVIDIA GeForce RTX 5090 Laptop GPU (24 GB VRAM, Blackwell SM 12.0, Vulkan 1.2)

## Executive Summary

Empirical warm-engine Vulkan benchmarks on a Windows 11 RTX 5090 Laptop GPU across five catalog `Q8_0` models (`parakeet_unified_en`, `cohere_transcribe_2`, `cohere_transcribe_2_nano`, `underdog_bark_3_pro`, and `orukeet`) show that **`cohere_transcribe_2` (`2.15B`)** is both the **fastest and most accurate general/technical English model** in Hex's catalog (`57.5 ms` p50, `266 ms` on `23 s`, `598 ms` on `55 s` = `92.8x` real-time, `2.05%` WER, `100.0%` zero-shot proper-noun recall on Hex's 69-clip corpus), with **`cohere_transcribe_2_nano` (`0.45B`)** reaching `40.4 ms` p50 (`122.9x` on `23 s`, `2.50%` WER).

However, two Hex integration details govern practical model selection for heavy custom-vocabulary technical dictation:

1. **Vocabulary biasing (`gguf_session.rs`):** `cohere_v2` currently maps to `VocabularySlot::None` with `corrects_sounds_like() == false`, bypassing all saved `vocabulary` terms and `sounds_like` aliases. On an out-of-vocabulary 49-entity custom-jargon stress test, Parakeet variants (`orukeet` `91.8%`, `parakeet_unified_en` `79.6%`) significantly outperformed `cohere_transcribe_2` (`55.1%`) strictly because `sounds_like` did not run on `cohere_v2`.
2. **Parakeet streaming fallback (`streaming.rs`):** On `parakeet_unified_en` with `labs.live_text = true`, chunked streaming frequently omits closing sentence punctuation (`check_closing_mark()`, `#1933`), causing `95.9%` (`969/1,010`) of live-streamed sessions in production logs to fall back to full-clip decode and triggering occasional finish-deadline stalls (`3–5.8 s`). Disabling `labs.live_text` eliminates this double-decode loop immediately.

---

## 1. Test Setup & Methodology

- **Runtime:** Official Authenticode-signed Windows x64 `dev` build (`0.0.0-dev-2007`, `transcribe.cpp` fork `hex/0.6.0-cohere-v2` rev `5c01a045`, Vulkan backend compiled with `GGML_VULKAN_SHADER_TYPES=f32,f16,q8_0,q5_0` and `GGML_VULKAN_MUL_MAT_ID=OFF`).
- **Measurement Harness:** Warm local HTTP API (`POST /transcriptions?model=<id>&language=en`, `Content-Type: audio/wav`) with WAV bytes preloaded in memory and two untimed warmup passes per model to exclude cold model load, Vulkan shader initialization, and CLI process startup overhead. No live audio was played during synthesis or evaluation.
- **Evaluation Suites:**
  - **Suite A (Official Public Corpus):** Hex's MIT-licensed `tests/fixtures/vocabulary/manifest.json` (`69` ElevenLabs 16 kHz mono PCM clips, `149.3 s` total, `51` target proper-noun sentences + `18` distractors). Scored for word error rate (WER), zero-shot proper-noun recall across `48` target occurrences, and warm latency (`p50`, `p90`, aggregate RTF).
  - **Suite B (Public Multi-Length Technical Clips):** `4` silently synthesized 16 kHz mono PCM developer/engineering clips spanning short (`5.56 s`, `6.76 s`), medium (`23.12 s`), and long (`55.45 s`, explicitly crossing `cohere_v2`'s hardcoded `35 s` chunk boundary), timed across `3` raw passes each (median reported).
  - **Suite C (Custom-Vocabulary Stress Suite):** `4` multi-length synthetic clips containing `49` out-of-vocabulary compound identifiers and acronyms covered by saved `vocabulary` / `sounds_like` rules, measured both raw and after Global-mode output processing (`process=global`).

---

## 2. Empirical RTX 5090 Windows Vulkan Benchmark Results

### 2.1 Public Speech & Multi-Length Technical Latency / Accuracy

| Model (`Q8_0`, Vulkan) | Size | Suite A WER (`69` clips) | Suite A Zero-Shot Term Recall | Suite A `p50` / `p90` (`agg RTF`) | `23.12 s` Tech Clip (`RTF`) | `55.45 s` Tech Clip (`RTF`, crosses `35 s`) | `55.45 s` WER |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **`cohere_transcribe_2`** (`2.15B`) | `2.35 GB` | **`2.05%`** | **`100.0%`** (`48/48`) | `57.5 ms` / `66.6 ms` (`36.7x`) | `266.3 ms` (`86.8x`) | `597.8 ms` (`92.8x`) | **`6.35%`** |
| **`cohere_transcribe_2_nano`** (`0.45B`) | `528 MB` | `2.50%` | `93.8%` (`45/48`) | **`40.4 ms`** / **`47.4 ms`** (`55.4x`) | **`188.1 ms`** (`122.9x`) | **`464.0 ms`** (`119.5x`) | `7.14%` |
| **`parakeet_unified_en`** (`0.6B` RNN-T) | `731 MB` | `2.73%` | `93.8%` (`45/48`) | `83.2 ms` / `106.2 ms` (`27.0x`) | `740.0 ms` (`31.2x`) | `2,116.1 ms` (`26.2x`) | **`6.35%`** |
| **`orukeet`** (`0.6B` TDT) | `739 MB` | `3.86%` | `85.4%` (`41/48`) | `152.2 ms` / `233.3 ms` (`12.5x`) | `804.8 ms` (`28.7x`) | `1,796.7 ms` (`30.9x`) | `7.94%` |
| **`underdog_bark_3_pro`** (`0.6B` TDT) | `739 MB` | `6.82%` | `85.4%` (`41/48`) | `143.4 ms` / `216.1 ms` (`14.6x`) | `756.5 ms` (`30.6x`) | `1,855.8 ms` (`29.9x`) | **`6.35%`** |

Key empirical findings from Suites A & B:

- **`cohere_transcribe_2` (`2.15B`) ran `2.78x` faster than `parakeet_unified_en` (`0.6B`) on `23 s` clips and `3.54x` faster on `55 s` clips** while achieving the lowest WER (`2.05%`) and `100%` (`48/48`) zero-shot proper-noun recall on Suite A.
- **`cohere_transcribe_2_nano` (`0.45B`) ran `3.93x–4.56x` faster than `parakeet_unified_en`** (`40.4 ms` p50 on short clips, `122.9x` on `23 s`, `119.5x` on `55 s`) and still beat `parakeet_unified_en` on Suite A WER (`2.50%` vs `2.73%`).
- **`35 s` Chunk Boundary Check (`55.45 s` clip):** `cohere_transcribe_2` dropped **zero words** across its `35 s` split and tied `parakeet_unified_en`'s `6.35%` WER (the only visible splice artifact was one capitalized `"A"` after a comma at the chunk boundary).
- **`underdog_bark_3_pro` Out-of-Domain Regression:** Despite a low unrecorded LibriSpeech headline (`1.38%`), `underdog_bark_3_pro` scored the worst Suite A WER of all five models (`6.82%`, `3.3x` the errors of `cohere_transcribe_2`) at `1.72x` slower median latency than `parakeet_unified_en`.

### 2.2 Parakeet RNN-T `vocabulary_boost` Latency Ablation

To isolate why `0.6B` `parakeet_unified_en` trailed `2.15B` `cohere_transcribe_2` on medium/long clips, `parakeet_unified_en` was re-timed with `95` saved vocabulary terms across all three `vocabulary_boost` settings:

| `parakeet_unified_en` `vocabulary_boost` | `23.12 s` Clip (`RTF`) | `55.45 s` Clip (`RTF`) | Speed Ratio vs `cohere_transcribe_2` (`266 ms` / `598 ms`) |
| :--- | :---: | :---: | :---: |
| `strong` | `735.8 ms` (`31.4x`) | `2,091.9 ms` (`26.5x`) | `2.76x` slower @ 23s / `3.50x` slower @ 55s |
| `normal` | `455.5 ms` (`50.8x`) | `1,943.6 ms` (`28.5x`) | `1.71x` slower @ 23s / `3.25x` slower @ 55s |
| `off` | `330.1 ms` (`70.0x`) | `1,784.0 ms` (`31.1x`) | `1.24x` slower @ 23s / `2.98x` slower @ 55s |

Two distinct costs explain the gap:

1. **Single-Pass Quadratic Attention vs Fixed `35 s` Windowing:** Even with `vocabulary_boost = off`, Parakeet's FastConformer jumps from `330 ms` (`70x`) at `23 s` to `1,784 ms` (`31x`) at `55 s`, whereas Cohere Transcribe 2 caps windows at `35 s` and maintains linear scaling (`92.8x` at `55 s`) on Blackwell `coopmat2`/`DP4A` Vulkan kernels.
2. **CPU RNN-T `tree_mode` Cost:** Setting `vocabulary_boost = strong` adds `+406 ms` on `23 s` clips (`+125 ms` at `normal`) because `decode_rnnt_tree` runs sequentially on the host CPU decoder.

### 2.3 Custom-Vocabulary Biasing Tiers (Suite C Stress Test, `49` OOV Entities)

Hex `0.0.0-dev-2007` + `anomalyco/transcribe.cpp` (`5c01a045`) implements four distinct vocabulary tiers:

| Tier | Models | Decoder / Post-Decode Mechanism (`model.cpp`, `gguf_session.rs`) | Suite C Raw / Post-Processed Entity Recall (`49` OOV entities) |
| :---: | :--- | :--- | :---: |
| **1** | `parakeet_unified_en` (RNN-T) | Decode-time RNN-T trie (`tree_mode` in `model.cpp` L1039) + post-decode span rescoring + exact `sounds_like` splicing | `38/49` (`77.6%`) / `39/49` (`79.6%`) |
| **2** | `orukeet`, `underdog_bark_3_pro`, `parakeet_ultra`, `fluid_speech_pro` (TDT) | Post-decode acoustic span rescoring + exact `sounds_like` splicing (no decode-time `tree_mode`) | `orukeet`: `44/49` / **`45/49` (`91.8%`)**<br>`underdog`: `42/49` / `43/49` (`87.8%`) |
| **3** | `whisper_large_v3_turbo`, `qwen3_asr_*` | Prompt/terms injection + post-run `correct_sounds_like` | *(not in fast-dictation tier due to lower RTF)* |
| **4** | `cohere_transcribe_2`, `cohere_transcribe_2_nano`, `cohere_transcribe`, `granite_speech_5` | `VocabularySlot::None` & `corrects_sounds_like() == false`; only `dictation_processing` replacements & `hex.config.ts` run | `cohere_2_nano`: `24/49` / `29/49` (`59.2%`)<br>`cohere_2`: `23/49` / `27/49` (`55.1%`) |

**Engine Limits & Truncation Guardrail:** `vocabulary.h` (`L56–57`) and `vocabulary.cpp` (`L277–328`) enforce hard caps of `k_vocab_max_terms = 128` (`MAX_BIASED_TERMS = 128` in `src/dictation/vocabulary.rs`) and `k_vocab_max_spellings = 256` (counted over `sounds_like` aliases). Users with `>105` vocabulary entries should migrate pure compound-spacing or casing fixes into `dictation_processing` replacements (which have no `128`-term engine cap and apply uniformly across every model, including `cohere_v2`).

---

## 3. Runtime & Architecture Findings

### 3.1 `labs.live_text` Fallback Loop on `parakeet_unified_en`

`src/transcription/engine/streaming.rs` (`L155–200`, `check_closing_mark()`, `#1933`) rejects streamed `parakeet_unified_en` transcripts that omit trailing sentence punctuation (`.`, `?`, `!`, `…`) and re-transcribes the full clip offline. Across `1,071` real Windows dictations (`1,010` streaming-attempted), **`95.94%` (`969/1,010`)** fell back to offline decode (`929` due to missing closing punctuation) and `12` hit finish-deadline aborts (`3.0–5.84 s` tail spikes). Because `src/transcription/engine.rs` (`skips_stream_without_live_text()`) bypasses streaming whenever `labs.live_text` is `false`, disabling `labs.live_text` eliminates the double-decode penalty immediately.

### 3.2 `Q8_0` vs Custom `F16` GGUF Imports

Official `transcribe.cpp` conversions across `2,620` LibriSpeech `test-clean` utterances confirm `Q8_0` matches `F16`/`BF16` within **`0.00–0.01` percentage points**:

- `parakeet-unified-en-0.6b`: `1.59%` (`F16`) vs `1.60%` (`Q8_0`)
- `cohere-transcribe-2.0`: `1.35%` (`BF16`) / `1.36%` (`F16`) vs `1.37%` (`Q8_0`)
- `cohere-transcribe-2.0-nano`: `1.60%` (`F16`) vs `1.59%` (`Q8_0`)
- `parakeet-ultra`, `orukeet`, `Qwen3-ASR-1.7B`: `0.00 pp` difference between `F16` and `Q8_0`

On Windows, `custom_models.rs` accepts only `7` architectures (`parakeet`, `whisper`, `qwen3_asr`, `cohere_asr`, `cohere_v2`, `sensevoice`, `gigaam`), restricts tensors to `F32`/`F16`/`Q8_0` (`labs.k_quant_models` is macOS-only), and hardcodes `streams: false`. Importing custom `F16` weights adds `~1.8x` memory footprint for no measurable accuracy gain.

### 3.3 Official Signed Windows Vulkan vs Self-Compiled CUDA

Vendored `ggml-vulkan` inside `anomalyco/transcribe.cpp` (`5c01a045`) already ships `VK_KHR_cooperative_matrix`, `VK_NV_cooperative_matrix2` (`coopmat2`), and `DP4A` kernels, achieving `40–58 ms` median latency and `87–123x` RTF on RTX 5090. Self-compiling an unsigned Windows CUDA binary is net-negative:

- Upstream `transcribe.cpp v0.6.0` documents CUDA primarily on Linux (`docs/build-windows.md` targets MSVC CPU/Vulkan), and `ggml-cuda` requires external CUDA/cuBLAS DLL distribution on Windows.
- Unsigned local `hex.exe` builds trigger Windows Defender Attack Surface Reduction rule `01443614-CD74-433A-B99E-2ECDC07BFC25` (Event ID `1122`), adding multi-second startup/CLI/tray stalls and forfeiting signed `dev` auto-updates.

### 3.4 External Late-2026 Local ASR Models Outside Hex's Catalog

| External Model | Status vs Hex `0.0.0-dev-2007` | Assessment on RTX 5090 |
| :--- | :--- | :--- |
| **Voxtral-Mini-4B-Realtime-2602** (`arXiv:2602.11298`, Apache-2.0) | Blocked by 7-arch `custom_models.rs` allowlist | Best true native-streaming architecture (`240 ms – 2.4 s` configurable delay matching offline quality); strongest candidate for future upstream native streaming. |
| **IBM Granite Speech 5.0 2B** (Apache-2.0) | `transformers`-only; distinct from catalog `470m-turboctc` | Supports up to `2,000`-term keyword biasing, but lacks `transcribe.cpp` GGUF support in Hex. |
| **Fermion Research Phonon-2.5-English** (`157.6 MB`, CC-BY-4.0) | `parakeet_tdt_five_value` MLX / CPU format | Strong `4.82%` 7-set Open ASR average for Apple Silicon MLX / CPU-only devices; not a Vulkan GPU GGUF. |
| **NVIDIA Canary-Qwen-2.5B / Canary-1B-v2** & **Moonshine v2** (`arXiv:2602.12241`) | Blocked by 7-arch allowlist | Canary lacks Parakeet vocab biasing; Moonshine v2 targets edge CPUs (`2.08%` LS-clean), outclassed on a 24 GB GPU. |
| **Parakeet 1.1B v1 (`rnnt-1.1b` / `tdt-1.1b`)** | Importable as custom `parakeet` GGUF | Trails `parakeet_unified_en` on FLEURS EN (`4.45%` / `4.24%` vs `3.99–4.01%`) and lacks modern punctuation/capitalization. |

---

## 4. High-Leverage Upstream Opportunities

1. **Enable `correct_sounds_like` post-processing for `VocabularySlot::None` models (`cohere_v2`):** Every missed custom entity from `cohere_transcribe_2` in Suite C was a clean phonetic spelling already covered by `sounds_like`. Running Hex's existing post-decode `correct_sounds_like` pass on `cohere_v2` would combine Cohere 2's **2.8x–3.5x faster Vulkan throughput + #1 raw accuracy** with high custom-vocabulary recall.
2. **Wire `cohere_v2` `transcript_style` (`clean` vs `verbatim`):** `transcribe.h` (`L637–648`) already exposes both styles, while `gguf_session.rs` currently leaves `cohere_v2` at `DEFAULT -> VERBATIM`.
3. **Evaluate native `voxtral_realtime` support:** Provides true low-latency streaming without buffered-chunk punctuation fallbacks (`#1933`).
