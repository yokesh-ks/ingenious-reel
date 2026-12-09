# ADR-003: Speech-to-Text Engine Selection

**Date:** 2026-12-09  
**Status:** Pending — benchmark required before Phase 4

---

## Context

The platform requires locally executable speech-to-text that:
- Runs on CPU only (4 GB RAM devices)
- Has a Rust API (or can be called from Rust without Python)
- Supports quantised models for low-RAM operation
- Covers multilingual content
- Has a compatible licence

## Candidates

| Crate | Backend | RAM (small, quantized) | Rust API | Licence |
|---|---|---|---|---|
| `whisper-rs` | whisper.cpp | ~852 MB | Yes | MIT (crate + backend) |
| `sherpa-rs` | sherpa-onnx | TBD | Yes | Apache-2.0 |
| `transcribe-rs` | Multiple | Varies by backend | Yes | Verify |

## Decision

**Deferred to Phase 4.** A three-way benchmark must be run on a real 4 GB RAM machine before committing to one engine.

**Interim default for development:** `whisper-rs` with `tiny` quantised model. This gives the lowest confirmed memory footprint (~273 MB) and the most mature Rust integration.

## Benchmark Criteria

| Metric | Measurement method |
|---|---|
| Peak RAM | `sysinfo` before/after model load + inference |
| Model load time | `Instant::now()` around `WhisperModel::new()` |
| Transcription speed | Real-time factor on 60-second audio sample |
| WER | Against known-good English transcript |
| Cross-platform build | macOS Intel, macOS ARM, Linux x86_64, Windows |
| Licence | Crate + native library + default model weights |

## Fallback Strategy

If no single engine meets all criteria across all platforms, `transcribe-rs` (unified interface, swappable backends) becomes the preferred integration point, allowing platform-specific backends without changing the transcription code.

## Notes

- Do not run transcription and visual inference concurrently on < 5 GB RAM devices
- Audio must be pre-processed to 16 kHz mono WAV before passing to any STT engine
- VAD (earshot or voice_activity_detector) should segment audio before transcription to avoid processing silence
- Batched inference is excluded on < 5 GB devices regardless of engine
