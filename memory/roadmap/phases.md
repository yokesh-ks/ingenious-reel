# Implementation Roadmap

**Version:** 0.1  
**Date:** 2026-12-09

---

## Phase 1 — Architecture and Technical Design

**Goal:** Finalise all design decisions before writing application code.

Deliverables:
- Architecture Decision Records (ADR-001 through ADR-004) ✅
- Component interface contracts (trait definitions in Rust)
- Data flow diagrams
- Run manifest schema (Rust struct + SQLite schema)
- STT engine evaluation plan
- Error taxonomy

**Exit criteria:** All ADRs accepted. Interface contracts defined. No Phase 2 code written without an agreed-upon module boundary.

---

## Phase 2 — Rust Foundation

**Goal:** Working application skeleton with no processing capabilities yet.

Scope:
- Project restructure: single Cargo workspace with multiple crates or modules
- `Config` module: TOML-based configuration, environment overrides
- `Logger` module: tracing + tracing-subscriber, run-scoped log files
- `Error` module: shared error types (thiserror)
- `HardwareDetector`: sysinfo-based OS/RAM/CPU/GPU detection, profile selection
- `RunManager`: run creation, lifecycle state machine, manifest.json write
- SQLite schema: runs, stages, artefacts, models tables
- `StorageManager`: run directory creation, path resolution, cleanup
- Shared test fixtures

**Validation:** `cargo test` for all modules. No integration with external tools yet.

---

## Phase 3 — Media Infrastructure

**Goal:** Download and inspect video. Extract audio and frames.

Scope:
- `Downloader`: yt-dlp subprocess wrapper, structured output parsing, version pinning
- `MetadataExtractor`: ffprobe JSON → `VideoMetadata` struct
- `Validator`: URL validation, download integrity checks
- `AudioExtractor`: ffmpeg 16 kHz mono WAV extraction
- `FrameExtractor`: four detail levels, dedup, scene detection
- `MediaEngine`: unified interface over ffmpeg-next or subprocess (OQ-02 resolution)

**Validation:** Integration tests with a fixture video. No live network required; use pre-downloaded test file.

---

## Phase 4 — Transcription

**Goal:** Working local speech-to-text with automated model management.

Scope:
- **STT benchmark:** whisper-rs vs sherpa-rs vs transcribe-rs on 4 GB RAM machine (see ADR-003)
- `ModelManager`: hardware profile detection, model download, checksum verification, caching
- `VAD`: voice activity detection (earshot or voice_activity_detector)
- `Transcriber`: engine interface, chunked processing, timestamp generation
- `SubtitleExporter`: VTT, SRT, plain text, JSON (with timestamps) formats
- Caption fallback: yt-dlp native captions before local STT

**Validation:** WER measurement against known transcript. Peak RAM measurement. All three profiles tested.

---

## Phase 5 — Video Analysis

**Goal:** Visual inspection of video content.

Scope:
- `FrameSampler`: four detail levels, duration-aware adaptive intervals
- `SceneDetector`: ffmpeg scene filter + keyframe extraction
- `FrameDeduplicator`: 16×16 perceptual hash, configurable threshold
- `VisualAnalyser`: frame description, key-moment identification
- `FrameManager`: output directory, manifest entries, cleanup

**Validation:** Frame extraction from fixture video at all four detail levels. Dedup correctness test.

---

## Phase 6 — Intelligence

**Goal:** Understand and report on video content.

Scope:
- `Summariser`: transcript + visual observation synthesis
- `ChapterGenerator`: timestamped chapter list from transcript structure
- `QAEngine`: timestamp-aware question answering (P2)
- `ReportBuilder`: Markdown + JSON structured report
- `SearchIndex`: SQLite FTS5 over transcript segments
- Optional: fastembed local embeddings for semantic search

**analysis.json schema must be defined before this phase** (see OQ-06).

**Validation:** Report generation from fixture transcript + frames. Q&A correctness tests with known questions.

---

## Phase 7 — Orchestration

**Goal:** Agentic planning and execution.

Scope:
- `IntentParser`: map user request to workflow (deterministic first)
- `WorkflowPlanner`: petgraph DAG construction from intent
- `WorkflowExecutor`: stage execution, dependency tracking, tokio-util cancellation
- `RetryManager`: exponential backoff (backoff crate), configurable retry limits
- `ResumeManager`: check manifest, skip completed stages, restart interrupted stages
- CLI `orchestrate` command: `--url`, `--workflow`, `--resume`, `--model`, `--detail`

**Optional LLM planner:** rig-core or llama-cpp-2 for natural-language intent parsing. Rust validates and executes; LLM only proposes. This is a P2 feature.

**Validation:** End-to-end test for transcript-only, full analysis, and resume workflows.

---

## Phase 8 — Validation and Release

**Goal:** Prove quality bar across platforms and resource constraints.

Scope:
- Criterion benchmarks: RAM per profile, model load time, frame processing speed
- 4 GB RAM validation on a real low-spec machine
- Cross-platform CI: macOS (Intel + ARM), Linux x86_64, Windows
- cargo-audit security scan
- cargo-deny licence check
- Documentation review
- THIRD_PARTY_LICENSES.md

**Exit criteria:** QA-01 through QA-08 all pass. 4 GB benchmark result documented.

---

## Milestone Summary

| Milestone | Phase | Key deliverable |
|---|---|---|
| M1 | Phase 2 | `cargo test` on foundation modules passes |
| M2 | Phase 3 | Download a real video and extract audio + frames |
| M3 | Phase 4 | Transcribe a 10-minute video on a 4 GB machine |
| M4 | Phase 5 | Frame extraction with dedup on all four detail levels |
| M5 | Phase 6 | Generate a Markdown report from a fixture video |
| M6 | Phase 7 | End-to-end orchestrated run with resume |
| M7 | Phase 8 | All QA criteria validated on all platforms |
