# Rust Ecosystem Analysis

**Date:** 2026-12-09  
**Purpose:** Evaluate Rust crates for each component of the video intelligence pipeline.

---

## 1. Video Downloading

| Crate | Type | Assessment |
|---|---|---|
| yt-dlp (subprocess) | External tool | **Recommended** — mature, broad platform support, YouTube-compatible |
| `rustube` | Native Rust | Experimental / work-in-progress; YouTube extraction fragile |
| `reqwest` | HTTP client | Supporting layer for metadata endpoints, model downloads |
| `url` | URL parsing | URL validation and normalisation before invoking yt-dlp |

**Decision:** Manage yt-dlp as a controlled subprocess. Pin version. Capture structured output. Validate downloaded files explicitly.

---

## 2. Media Processing

| Crate | Type | Assessment |
|---|---|---|
| `ffmpeg-next` | Rust bindings (C) | Main media processing — evaluate vs subprocess |
| `ffmpeg-sys-next` | Low-level FFmpeg bindings | Only when ffmpeg-next is insufficient |
| `symphonia` | Pure Rust | Audio decoding for supported formats; not a full FFmpeg replacement |
| `opencv` | Rust bindings (C++) | Frame analysis — introduce only when a specific feature justifies it |
| `image` | Pure Rust | Frame I/O, pixel manipulation |
| `imageproc` | Pure Rust | Image transformations, filtering |
| `kornia` | Rust-first CV | Evaluate as lighter alternative to OpenCV |
| `rayon` | Pure Rust | Parallel frame processing |

**Decision:** Use FFmpeg as the primary media engine. Evaluate `ffmpeg-next` vs subprocess FFmpeg (OQ-02). Use `image` for basic image operations. Introduce `opencv` only when a specific CV feature cannot be achieved with `imageproc` + FFmpeg.

**Tokio vs Rayon distinction:**
- `tokio`: async I/O, downloads, process management, non-CPU work
- `rayon`: CPU-intensive parallel work (frame processing, pixel ops)
- Do NOT run CPU-heavy inference on Tokio worker threads; use bounded blocking tasks

---

## 3. Speech-to-Text (Rust-native)

| Crate | Backend | Key capability | Assessment |
|---|---|---|---|
| `whisper-rs` | whisper.cpp | Local Whisper, quantized models, CPU | **Shortlist** |
| `sherpa-rs` | sherpa-onnx | ONNX ASR, multilingual | **Shortlist** |
| `transcribe-rs` | Multiple | Unified interface, swappable engines | **Strong candidate** |
| `earshot` | Native Rust | Voice activity detection | Evaluate |
| `voice_activity_detector` | Silero VAD | VAD | Benchmark vs earshot |

See `research/stt-models.md` for detailed comparison.

---

## 4. AI Inference and Model Runtimes

| Crate | Purpose | Assessment |
|---|---|---|
| `ort` | ONNX Runtime bindings | **Shortlist** — hardware execution providers, broad model support |
| `candle-core` | Rust-native tensor ops | Evaluate as ort alternative; Hugging Face maintained |
| `candle-transformers` | Transformer implementations (Whisper, etc.) | Evaluate if candle adopted |
| `burn` | Rust deep-learning framework | Long-term consideration for custom inference |
| `tract-onnx` | Pure Rust ONNX inference | Evaluate for minimal-dependency deployments |
| `llama-cpp-2` | llama.cpp bindings | Local LLM for summaries, chapters, Q&A |
| `mistralrs` | Local LLM + multimodal | Alternative if larger models needed |

**Key principle:** Do not use one AI runtime for everything. Each model type (STT, vision, embeddings, LLM) may need a different optimal runtime. Each must be replaceable through a common internal interface.

---

## 5. Intelligence and Search

| Crate | Purpose | Assessment |
|---|---|---|
| `fastembed` | Local text + image embeddings, reranking | **Shortlist** — no paid API, local ONNX models |
| `tantivy` | Full-text search engine | Use when SQLite FTS5 is insufficient |
| `tokenizers` | Text tokenisation | Model preprocessing |
| `qdrant-client` | Qdrant vector database client | Introduce only if semantic retrieval needs justify it |
| `lancedb` | Vector database | Alternative to Qdrant |
| `regex` | Pattern matching | Transcript cleanup and filtering |
| `rig-core` | LLM application framework | Optional — only if LLM-based planning is added |

**Start with SQLite FTS5. Introduce tantivy or vector search only when FTS5 is demonstrably insufficient.**

---

## 6. Foundation Crates

| Crate | Purpose |
|---|---|
| `tokio` | Async runtime |
| `clap` | CLI |
| `serde` / `serde_json` | Serialisation |
| `toml` | Configuration |
| `anyhow` + `thiserror` | Error handling |
| `tracing` + `tracing-subscriber` | Structured logging |
| `sqlx` | Async SQLite |
| `uuid` | Run IDs |
| `chrono` | Timestamps |
| `rayon` | CPU parallelism |
| `sysinfo` | Hardware detection |
| `indicatif` | Progress bars |
| `directories` | Platform paths |
| `tempfile` | Temporary files |
| `walkdir` | Filesystem traversal |
| `which` | Executable detection |
| `sha2` | Checksum verification |
| `reqwest` | File downloads |
| `backoff` | Exponential retry |
| `petgraph` | Workflow DAG |
| `bytes` | Byte buffers |
| `semver` | Version compatibility |

---

## 7. Workflow and Orchestration

| Crate | Purpose | Assessment |
|---|---|---|
| `petgraph` | Graph and dependency modelling | **Shortlist** — workflow DAG |
| `async-trait` | Async trait interfaces | Useful for skill interfaces |
| `tokio-util` | Cancellation tokens, async utilities | Useful |
| `futures` | Async task utilities | Useful |
| `backoff` | Exponential backoff | **Shortlist** |
| `retry` | Retry utilities | Alternative to backoff |

**Decision:** Build the core orchestrator in Rust. Use petgraph for the workflow graph. Reserve rig-core for an optional LLM planner layer. Deterministic Rust execution is easier to test than LLM-driven orchestration.

---

## 8. Database and Persistence

| Crate | Purpose | Assessment |
|---|---|---|
| `sqlx` | Async SQL, compile-time queries | **Recommended** |
| `rusqlite` | SQLite bindings | Alternative (simpler) |
| `sea-orm` | ORM | Optional — adds complexity |
| `redb` | Embedded key-value | For specific caching use cases |

**Decision:** SQLite via sqlx. Use database for: run metadata, stage status, model config, artefact references, errors, search indices. Use filesystem for large media artefacts.

---

## 9. Testing and Quality

| Crate / Tool | Purpose |
|---|---|
| `criterion` | Performance benchmarking |
| `proptest` | Property-based testing |
| `mockall` | Mocking |
| `assert_cmd` | CLI testing |
| `insta` | Snapshot testing |
| `tempfile` | Test file isolation |
| `cargo-audit` | Vulnerability scanning |
| `cargo-deny` | Licence and policy enforcement |
| `cargo-nextest` | Faster test execution |

---

## 10. What to Avoid Initially

| Avoid | Reason |
|---|---|
| Multiple database engines | SQLite is enough initially |
| Multiple AI runtimes for the same task | Increases build complexity |
| Multiple video processing frameworks | Start with FFmpeg |
| Microservices per skill | Unnecessary operational overhead |
| Heavy vector database (Qdrant, LanceDB) | SQLite FTS5 first |
| Agent frameworks for deterministic workflows | Rust orchestration is testable |
| Experimental pure-Rust YouTube extractors | YouTube compatibility is a moving target |
| Unbounded parallel frame processing | Can exhaust 4 GB devices |
| Batched Whisper inference | +3.6 GB RAM — excluded from 4 GB configs |

---

## 11. Evaluation Checklist for Every Crate

Before adding any dependency, answer:

1. Pure Rust or wraps C/C++?
2. Requires native libraries to build?
3. Impact on compiled binary size?
4. macOS Intel + ARM support?
5. Linux + Windows support?
6. CPU-only operation supported?
7. Optional GPU acceleration?
8. Actual memory consumption (not theoretical)?
9. Actively maintained?
10. Licence of crate + native library + model weights + downloaded assets?

**Distinguish crate licence from native library licence from model weight licence.**

---

## 12. Prioritised Crate Shortlist

Proposed evaluation order:

**Priority 1 (Foundation):**  
tokio, clap, serde, sqlx, tracing, thiserror, sysinfo, uuid, chrono, indicatif

**Priority 2 (Media):**  
yt-dlp subprocess, ffmpeg-next, image, symphonia, rayon

**Priority 3 (STT):**  
whisper-rs, sherpa-rs, transcribe-rs, earshot — benchmark before committing

**Priority 4 (Intelligence):**  
ort, fastembed, tantivy, llama-cpp-2 (optional)

**Priority 5 (Orchestration + Eval):**  
petgraph, backoff, tokio-util, criterion, proptest
