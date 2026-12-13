# Ingenious Reel — Product Requirements Document

**Version:** 0.3  
**Date:** 2026-12-09  
**Status:** Active development — Rust-first architecture

---

## 1. Overview

Ingenious Reel is a local-first, open-source video intelligence and animation platform built primarily in Rust.

It consists of two complementary subsystems that share a single Rust codebase and common core libraries:

**Video Intelligence Platform** — downloads, transcribes, analyses, and understands videos. Produces structured artefacts (transcripts, scene data, visual observations, reports) that feed the renderer.

**Animation Renderer** — takes a `config.json` scene description and renders it as a polished H.264 MP4 without any external service calls.

Both subsystems run entirely on-device, support CPU-only execution, and are designed for machines with as little as 4 GB RAM.

The full pipeline:

```
Video URL
    ↓
Video Intelligence Platform    ← download, transcribe, analyse, understand
    ↓
analysis.json + config scaffold
    ↓
Animation Renderer             ← compose frames, encode MP4
    ↓
output.mp4
```

---

## 2. Architectural Principles

| # | Principle | Rule |
|---|---|---|
| 1 | **Rust-first** | Core application, processing pipelines, orchestration, CLI, and utilities are implemented in Rust. |
| 2 | **Skill-driven** | Maximum five top-level skills. Each has a clear capability boundary. |
| 3 | **Modular monolith** | One application with well-defined internal modules, not separate services. |
| 4 | **Local-first** | All processing runs on-device without paid APIs. |
| 5 | **Resource-aware** | CPU-only baseline; designed for 4 GB RAM devices. |
| 6 | **Run isolation** | Every execution gets its own run context, manifest, logs, and artefacts. |
| 7 | **Agentic orchestration** | Execute only the stages required by the user's request. |
| 8 | **Extensible** | New models, processing engines, and skills are addable without redesigning the system. |

---

## 3. Technology Stack

| Area | Technology |
|---|---|
| Primary language | Rust |
| Async runtime | Tokio |
| CLI | Clap |
| Serialisation | Serde |
| Configuration | TOML |
| Error handling | anyhow + thiserror |
| Logging | tracing + tracing-subscriber |
| Database | SQLite via sqlx |
| Media processing | FFmpeg (subprocess + ffmpeg-next bindings) |
| Video downloading | yt-dlp (managed subprocess) |
| Speech-to-text | whisper-rs / sherpa-rs / transcribe-rs — evaluated before commit |
| Model inference | ONNX Runtime (ort) |
| Hardware detection | sysinfo |
| Benchmarking | Criterion |
| Testing | cargo test |

**Important:** Rust owns all application logic, orchestration, skill interfaces, run management, and artefact lifecycle. Mature external engines (FFmpeg, yt-dlp, Whisper runtimes) are integrated through process interfaces or FFI rather than reinvented.

---

## 4. Five-Skill Architecture

The five skills are capability boundaries within the application, not separate executables or services. Each invokes shared Rust application services.

| Skill | Responsibilities |
|---|---|
| `video-downloader` | URL validation, metadata extraction, video download, format selection, download validation |
| `video-transcriber` | Audio extraction, preprocessing, local STT model selection, transcription, timestamp generation, subtitle export |
| `video-analyzer` | Frame extraction, configurable sampling, scene detection, visual content analysis, key-moment identification |
| `video-intelligence` | Content understanding, transcript + visual synthesis, summarisation, chapter generation, Q&A, structured reports |
| `video-orchestrator` | Intent understanding, workflow planning, skill selection, dependency management, run lifecycle, failure recovery, resume |

No new top-level skills may be added without an architectural justification and an update to this document.

---

## 5. Rust Application Architecture

Modular monolith with explicit internal layer boundaries.

| Layer | Responsibility |
|---|---|
| Application | CLI commands, request handling, application lifecycle |
| Orchestration | Workflow planning and skill execution (petgraph DAG) |
| Skill | Five capability interfaces |
| Domain | Video, transcript, scene, run, and artefact models |
| Processing | Audio, video, frame, transcription pipelines |
| Infrastructure | Filesystem, SQLite, external tools, model runtimes |
| Evaluation | Quality, performance, and regression testing |

Skills do not directly manage the database, filesystem layout, or model installation. They use shared services from the infrastructure layer.

---

## 6. Rust Crate Ecosystem

### Foundation

| Crate | Purpose |
|---|---|
| `tokio` | Async runtime for I/O, downloads, process management |
| `clap` | CLI commands and argument parsing |
| `serde` / `serde_json` | Serialisation and deserialisation |
| `toml` | Configuration files |
| `anyhow` + `thiserror` | Error handling |
| `tracing` + `tracing-subscriber` | Structured logging |
| `sqlx` | Async SQLite for run metadata |
| `uuid` | Unique run identifiers |
| `chrono` | Timestamps |
| `rayon` | CPU-intensive parallel processing |
| `sysinfo` | OS, RAM, CPU, GPU detection |
| `indicatif` | CLI progress bars |
| `directories` | Platform-specific application directories |
| `tempfile` | Temporary file management |
| `walkdir` | Filesystem traversal |
| `which` | Detect installed executables (yt-dlp, ffmpeg) |
| `sha2` | Model checksum verification |
| `reqwest` | Download model files |
| `backoff` | Exponential backoff for retries |
| `petgraph` | Workflow dependency graph |

### Media processing

| Crate | Purpose |
|---|---|
| `ffmpeg-next` | Rust bindings for FFmpeg (audio extraction, frame extraction, encoding) |
| `symphonia` | Pure Rust audio decoding (evaluate for audio-only paths) |
| `image` | Image reading, writing and manipulation |
| `imageproc` | Image-processing operations |
| `rayon` | Parallel frame processing |

### Speech-to-text (evaluate before committing)

| Crate | Backend | Assessment |
|---|---|---|
| `whisper-rs` | whisper.cpp | Shortlist — CPU quantized models, no pure Rust |
| `sherpa-rs` | sherpa-onnx | Shortlist — ONNX-based, multilingual |
| `transcribe-rs` | Multiple engines | Strong candidate — unified interface, swappable backends |
| `earshot` | Native Rust | VAD — speech segment detection before transcription |
| `voice_activity_detector` | Silero VAD | VAD alternative — benchmark against earshot |

**Three-way benchmark required** (whisper-rs vs sherpa-rs vs transcribe-rs) on a real 4 GB RAM machine before committing to one engine. Measure: peak RAM, model load time, WER, cross-platform build complexity.

### AI inference

| Crate | Purpose |
|---|---|
| `ort` | ONNX Runtime bindings — primary inference bridge |
| `candle-core` | Rust-native tensor ops (evaluate as ort alternative) |
| `llama-cpp-2` | Local LLM for summaries, chapters, Q&A |
| `fastembed` | Local text + image embeddings |

### Intelligence and search

| Crate | Purpose |
|---|---|
| `tantivy` | Full-text search over transcripts and notes |
| `fastembed` | Semantic search via local embeddings |

Start with SQLite FTS5. Introduce tantivy only when FTS5 is insufficient.

### Existing renderer crates (retained)

| Crate | Purpose |
|---|---|
| `ffmpeg-next` | Native H.264 encoding; RGBA→YUV420P scaling |
| `image` + `imageproc` | Frame I/O, pixel ops |
| `ab_glyph` | TTF/OTF font rasterisation |
| `regex` | Hex colour validation |
| `bitflags` | `RenderFlags` bitmask |
| `rand` | Seeded RNG for particle system |
| `once_cell` | Lazy global font cache |

### Testing and quality

| Crate / Tool | Purpose |
|---|---|
| `cargo test` | Unit and integration tests |
| `criterion` | Performance benchmarks |
| `proptest` | Property-based testing |
| `mockall` | Mocking interfaces |
| `assert_cmd` | CLI testing |
| `insta` | Snapshot testing |
| `cargo-audit` | Dependency vulnerability checks |
| `cargo-deny` | Licence and policy checks |

---

## 7. Run and Artefact Management

Every independent execution creates an isolated run directory.

**Run ID format:** `{YYYYMMDD}-{8-char-video-slug}-{6-char-uuid}`

**Persistence split:**
- SQLite: run metadata, stage status, artefact references, model versions, errors, search indices
- Filesystem: video, audio, frames, transcripts, reports

**Run directory:**
```
runs/{run-id}/
  manifest.json      # human-readable snapshot (derived from SQLite)
  video/             # downloaded video + metadata.json
  audio/             # extracted WAV
  transcript/        # transcript.json + subtitles.vtt + transcript.txt
  frames/            # extracted JPEGs
  report/            # report.md + chapters.json + summary.json
  logs/              # run-specific structured log
```

**Run manifest fields:** `run_id`, `version`, `source`, `created_at`, `updated_at`, `status` (pending / running / completed / failed / interrupted), `workflow`, `stages` (per-stage status + artefact list + timestamps), `config`, `hardware`, `errors`.

Runs support resumption: stages with `status: completed` are skipped on re-run; interrupted stages restart from scratch. Artefact integrity is validated before reuse.

---

## 8. Agentic Execution Model

```
User Request → Orchestrator → Workflow DAG → Skill execution → Run artefacts
```

The orchestrator:
1. Parses the user's intent (deterministic first; optional LLM planner for natural language)
2. Builds a directed acyclic workflow graph (petgraph)
3. Validates dependencies before execution
4. Passes artefact references between skills — not raw media files
5. Retries failed stages with exponential backoff (backoff crate)
6. Updates the run manifest at every stage transition
7. Supports resuming interrupted runs

**Example: transcript-only**
```
video-orchestrator → video-downloader → video-transcriber → transcript.vtt
```

**Example: full analysis**
```
video-orchestrator
    ├── video-downloader
    ├── video-transcriber
    ├── video-analyzer
    └── video-intelligence → report.md
```

**Example: summarise existing artefacts**
```
video-orchestrator → check manifest → video-intelligence (reuse cached transcript + frames)
```

---

## 9. Speech-to-Text — Hardware Profiles

Auto-detected via `sysinfo`. User-overridable with `--model`.

| Profile | Trigger | Model | Peak RAM |
|---|---|---|---|
| `ultra_lightweight` | < 5 GB system RAM | tiny / quantized | ≈ 400 MB |
| `balanced` | 5–12 GB | small / quantized | ≈ 1.5 GB |
| `high_accuracy` | > 12 GB | medium / quantized | ≈ 3 GB |

Non-batched mode only on < 5 GB devices. Audio processed in chunks to bound peak RAM. Transcription and visual inference must not run concurrently on low-memory devices.

---

## 10. Frame Extraction

Via FFmpeg (subprocess or ffmpeg-next bindings). No OpenCV dependency unless a specific feature justifies it.

| Detail level | Method | Frame cap |
|---|---|---|
| `transcript` | None — text only | 0 |
| `efficient` | Keyframes (`-skip_frame nokey`) | 50 |
| `balanced` | Scene-change detection | 100 |
| `full` | 1 frame / N seconds | uncapped; warns > 250 |

Near-duplicate removal: perceptual hash comparison between adjacent frames before writing artefacts.

---

## 11. Functional Requirements

### Download (DL)

| ID | Requirement | Priority |
|---|---|---|
| DL-01 | Accept any URL supported by yt-dlp | P1 |
| DL-02 | Quality selection; default 720p, configurable | P1 |
| DL-03 | Extract full metadata via ffprobe; write `metadata.json` | P1 |
| DL-04 | Validate download integrity before proceeding | P1 |
| DL-05 | Report clear error on inaccessible videos | P1 |
| DL-06 | Support YouTube Shorts (SABR streaming) via yt-dlp ≥ 2025.01 | P1 |
| DL-07 | Declare minimum yt-dlp version (`2025.01`) in `AGENTS.md` and install script | P1 |
| DL-08 | Detect yt-dlp version at startup; emit compatibility warning if below minimum | P1 |
| DL-09 | Document Python 3.11+ requirement (required by yt-dlp ≥ 2025) | P1 |
| DL-10 | Auto-detect yt-dlp binary via `which`; fall back to common install paths | P1 |
| DL-11 | Graceful degradation: return metadata-only result when full download fails | P1 |
| DL-12 | Cookie file support (`--cookies`) for age-restricted and private videos | P2 |
| DL-13 | Proxy support (`--proxy`) for geo-restricted content | P2 |
| DL-15 | Resume partial downloads (`-c` / `--continue`) | P2 |
| DL-16 | Retry with exponential backoff on transient failures | P2 |
| DL-18 | Verify download integrity by comparing actual vs expected duration | P2 |
| DL-19 | Extract chapter markers from video metadata | P2 |
| DL-21 | Extract automatic captions (`--write-auto-subs`) for TR-01 fallback | P2 |

### Transcription (TR)

| ID | Requirement | Priority |
|---|---|---|
| TR-01 | Try native captions before local STT | P1 |
| TR-02 | Fall back to local Whisper-compatible inference | P1 |
| TR-03 | Auto-detect language; allow manual override | P1 |
| TR-04 | Export transcript as JSON, VTT, SRT, plain text | P1 |
| TR-05 | Chunk-based processing for long audio on low-RAM devices | P1 |
| TR-06 | Model auto-selection based on available RAM | P1 |
| TR-07 | Automated model download, checksum verification, caching | P1 |

### Analysis (AN)

| ID | Requirement | Priority |
|---|---|---|
| AN-01 | Four frame extraction detail levels | P1 |
| AN-02 | Near-duplicate frame removal | P1 |
| AN-03 | Scene change detection | P1 |
| AN-04 | Configurable extraction interval and frame cap | P1 |
| AN-05 | Validate available disk space before extraction | P1 |

### Intelligence (IN)

| ID | Requirement | Priority |
|---|---|---|
| IN-01 | Structured summary combining transcript and visual observations | P1 |
| IN-02 | Timestamped chapter list | P1 |
| IN-03 | Timestamp-aware Q&A against transcript | P2 |
| IN-04 | Report as Markdown and JSON | P1 |
| IN-05 | Never fabricate transcript text, timestamps, or visual observations | P1 |

### Orchestration (OR)

| ID | Requirement | Priority |
|---|---|---|
| OR-01 | Parse intent and derive minimal skill workflow | P1 |
| OR-02 | Skip completed stages on re-run | P1 |
| OR-03 | Retry failed stages with exponential backoff | P1 |
| OR-04 | Write + update `manifest.json` at every stage transition | P1 |
| OR-05 | Validate available RAM and disk space before starting | P1 |

### Animation Renderer (REN)

| ID | Requirement | Priority |
|---|---|---|
| REN-01 | All parameters configurable via `config.json`; no hardcoded values | P1 |
| REN-02 | Modular scene system: add, remove, reorder scenes | P1 |
| REN-03 | Easing engine: linear, ease-in/out variants, spring | P1 |
| REN-04 | Text layer: TTF/OTF, colour, size, position, opacity, shadow, glow | P1 |
| REN-05 | Image/logo layer: place, scale, animate, alpha-composite | P1 |
| REN-06 | Per-layer directional motion blur | P2 |
| REN-07 | Particle system: emitter count, speed, size, colour, lifetime, gravity | P2 |
| REN-08 | Native H.264 encoding via ffmpeg-next; no intermediate PNG files | P1 |
| REN-09 | Resolution and FPS agnostic | P1 |

---

## 12. Low-Resource Requirements

| Requirement |
|---|
| All lightweight workflow paths validated on a 4 GB RAM device with actual benchmarks |
| CPU-only execution supported for every stage |
| No GPU assumed; GPU acceleration is optional |
| Audio processed in chunks to bound peak RAM |
| Temporary artefacts cleaned between stages |
| Disk space validated before extraction and download |
| Adaptive concurrency: bounded async task queues |
| Graceful fallback with clear explanation when resources are insufficient |

---

## 13. Testing

| Level | Scope |
|---|---|
| Unit | Individual Rust modules: config, hardware, run manager, metadata parsing, model management |
| Integration | Skill interfaces, audio extraction, frame extraction, artefact generation |
| End-to-end | Full transcript-only and full-analysis workflows with a fixture video |
| Performance | Peak RAM per profile, CPU utilisation, model load time, processing throughput (Criterion) |
| Compatibility | macOS (Intel + ARM), Linux, Windows, CPU-only |

The 4 GB RAM target must be validated with actual `criterion` benchmarks, not estimated from model size.

---

## 14. Implementation Phases

| Phase | Deliverables |
|---|---|
| 1 | Architecture decisions, interface contracts, ADRs |
| 2 | Rust foundation: config, logging, errors, run manager, SQLite schema |
| 3 | Media infrastructure: yt-dlp integration, FFmpeg, metadata extraction |
| 4 | Transcription: model manager, local STT benchmark, subtitle generation |
| 5 | Video analysis: frame sampling, scene detection, dedup |
| 6 | Intelligence: summaries, chapters, Q&A |
| 7 | Orchestration: agentic planning, DAG execution, resume |
| 8 | Validation: performance evals, cross-platform testing, 4 GB benchmark |

See `memory/roadmap/` for phase-level milestone plans.

---

## 15. Quality Bar

| ID | Criterion |
|---|---|
| QA-01 | No hardcoded values in the renderer. All parameters flow from `config.json`. |
| QA-02 | SSIM ≥ 0.75 on key frames at scene boundaries. |
| QA-03 | Zero visual stutters: frame pacing verified with ffprobe PTS analysis. |
| QA-04 | Audio/video sync within ±1 frame at any point in the output. |
| QA-05 | Renderer handles any duration, resolution, and aspect ratio without code changes. |
| QA-06 | Full render reproducible from a clean install using only `Cargo.toml` and system deps. |
| QA-07 | 4 GB RAM lightweight workflow validated with Criterion benchmarks. |
| QA-08 | All automated tests pass on macOS (Intel + ARM), Linux, and Windows. |

---

## 16. Out of Scope (v0.3)

- GUI or web interface — CLI only
- GPU-accelerated rendering
- 3D / depth-of-field simulation
- AI-generated asset creation (images, music)
- Native After Effects / Premiere export
- Real-time preview playback
- Multi-track audio mixing
- Cloud-hosted inference or paid transcription APIs
- Distributed execution or microservices

---

## 17. Open Questions

| ID | Question |
|---|---|
| OQ-01 | **STT engine benchmark:** whisper-rs vs sherpa-rs vs transcribe-rs — 4 GB RAM machine results needed before Phase 4. |
| OQ-02 | **ffmpeg-next vs subprocess:** Evaluate portability, deployment complexity, and performance for audio extraction and frame extraction. |
| OQ-03 | **ort vs Candle:** Benchmark for the specific speech and visual models we intend to run. |
| OQ-04 | **Font licensing:** Fallback strategy for detected fonts not freely available. |
| OQ-05 | **First reference video:** Which video validates the initial pipeline end-to-end? |
| OQ-06 | **analysis.json schema:** Define the full schema that the intelligence layer writes and the renderer's `planner` reads before implementing Phase 6. |
