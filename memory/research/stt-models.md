# Speech-to-Text Model Research

**Date:** 2026-12-09  
**Purpose:** Evaluate local STT options for a 4 GB RAM, CPU-only device.

---

## Candidates Evaluated

### 1. faster-whisper

- **Backend:** CTranslate2 (C++ library wrapped in Python)
- **Install:** `pip install faster-whisper` — no C++ toolchain required
- **Python API:** First-class — `WhisperModel(size, device="cpu", compute_type="int8")`
- **Rust integration:** No native Rust bindings; would need subprocess
- **Licence:** Not stated in README; verify LICENSE file before distributing
- **int8 quantisation:** Yes — confirmed RAM saving (2257 MB fp32 → 1477 MB int8 for `small` model on i7-12700K)
- **Cross-platform:** pip wheels available; macOS Intel/ARM not explicitly confirmed in README

**RAM figures (small model, non-batched, i7-12700K, 13-min audio):**

| Mode | Precision | Time | RAM |
|---|---|---|---|
| openai-whisper | fp32 | 6m58s | 2335 MB |
| faster-whisper | fp32 | 2m37s | 2257 MB |
| faster-whisper | int8 | 1m42s | 1477 MB |
| faster-whisper batched | int8 | 51s | 3608 MB |

> Batched mode uses 3.6–4.2 GB — excluded from 4 GB configurations.

**Verdict for Rust-first architecture:** Not a primary candidate. Requires Python. Useful as a reference for expected performance characteristics.

---

### 2. whisper.cpp

- **Backend:** Native C++ — no Python
- **Install:** Build from source with CMake; model downloads via shell script
- **Python API:** None official; community wrappers exist (pywhispercpp, aarnphm/whispercpp)
- **Rust integration:** `whisper-rs` crate provides Rust bindings
- **Licence:** MIT
- **Quantisation:** Integer quantisation (q4_0, q5_0, etc.); int8 not explicitly named
- **Cross-platform:** macOS Intel + ARM (Metal + Core ML), Linux, Windows, iOS, Android, Raspberry Pi

**RAM figures (from whisper.cpp README memory table):**

| Model | Disk | Memory |
|---|---|---|
| tiny | 75 MiB | ~273 MB |
| base | 142 MiB | ~388 MB |
| small | 466 MiB | ~852 MB |
| medium | 1.5 GiB | ~2.1 GB |
| large | 2.9 GiB | ~3.9 GB |

> Precision not stated; likely default quantised models.

**Verdict:** Lowest RAM footprint. Best cross-platform native support. Rust integration via `whisper-rs`. **Primary STT candidate.**

---

### 3. openai-whisper (original)

- **Backend:** PyTorch + Python
- **Install:** `pip install openai-whisper` + system ffmpeg + possibly Rust (for tiktoken)
- **Python API:** First-class
- **Rust integration:** No native bindings
- **Licence:** MIT
- **Quantisation:** None mentioned in README
- **GPU RAM figures (from README):** tiny ~1 GB, base ~1 GB, small ~2 GB, medium ~5 GB, large ~10 GB
- **CPU RAM:** Not stated; medium likely exceeds 4 GB

**Verdict:** Too heavy for 4 GB devices. Not suitable for Rust-first architecture. Research reference only.

---

### 4. Moonshine (moonshine-ai)

- **Backend:** Native Python + ONNX
- **Install:** `pip install moonshine-voice`
- **Python API:** First-class; also JS/WASM, iOS, Android
- **Rust integration:** Potential via ONNX Runtime (ort crate)
- **Licence:** MIT (most models); some legacy models non-commercial
- **Languages:** English, Spanish, German, Mandarin, Japanese, Korean, Vietnamese, Tagalog, Ukrainian, Arabic
- **Claims:** "Higher accuracy than Whisper Large V3 ... down to 1 MB models" (unverified against benchmark)
- **RAM:** Not published in README; model docs at readthedocs.io

**Verdict:** Interesting for ONNX integration via `ort`. Worth benchmarking. Multilingual support is narrower than Whisper.

---

### 5. Vosk

- **Backend:** Kaldi-based
- **Install:** `pip install vosk` + model download
- **Python API:** Yes; also Java, C#, Node, Go, Rust
- **Licence:** Apache-2.0
- **Model size:** ~50 MB per language
- **Languages:** 20+
- **Accuracy:** Lower than Whisper on accented/noisy speech (not formally benchmarked)

**Verdict:** Ultra-lightweight. Good for Raspberry Pi / very constrained devices. Accuracy trade-off likely unacceptable for production transcription.

---

### 6. DeepSpeech (Mozilla)

**Status: Archived June 2025. Discontinued. Do not use.**

---

## Rust-Native Candidates

### whisper-rs
- Rust bindings for whisper.cpp
- Local Whisper transcription with quantised models
- CPU-based and hardware-accelerated build options
- **Status:** Shortlisted

### sherpa-rs
- Rust wrapper for sherpa-onnx
- Multiple ASR models via ONNX
- Multilingual support
- **Status:** Shortlisted

### transcribe-rs
- Unified transcription interface with swappable backends
- Supports: whisper.cpp, Parakeet, SenseVoice, Moonshine, other ONNX models
- Allows engine change without altering the transcription workflow
- **Status:** Strong candidate — evaluate backend maturity and feature flags

### earshot
- Pure Rust Voice Activity Detection
- Useful for segmenting audio before transcription
- **Status:** Evaluate

### voice_activity_detector
- Silero VAD via Rust
- Alternative to earshot
- **Status:** Benchmark against earshot; adopt one

---

## Recommended Architecture

```
Audio Input
    ↓
FFmpeg — 16 kHz mono WAV extraction
    ↓
VAD (earshot or voice_activity_detector)
    ↓
Transcription Engine Interface (Rust trait)
    ├── whisper-rs (whisper.cpp backend)
    ├── sherpa-rs (ONNX backend)
    └── transcribe-rs (multi-engine)
    ↓
Timestamped Transcript + Subtitle Export
```

Do not lock the system to Whisper. The engine interface must allow multiple local models and profiles.

---

## Three-Way Benchmark Required (Before Phase 4)

Before committing to an STT engine, benchmark on a real 4 GB RAM machine:

| Metric | Measure |
|---|---|
| Peak RAM | Actual consumption during inference |
| Model load time | From cold start |
| Transcription speed | Real-time factor |
| WER | Against known-good transcript |
| Cross-platform build | macOS Intel, ARM, Linux, Windows |
| Licence | Crate + native lib + model weights |

**Default recommendation until benchmark:** `whisper-rs` with `tiny` quantised model on 4 GB devices. This gives the lowest memory footprint with proven cross-platform support.
