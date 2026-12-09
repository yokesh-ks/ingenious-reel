# Ingenious Reel — Product Requirements Document

**Version:** 0.2  
**Date:** 2026-12-09  
**Status:** Active development

---

## 1. Overview

Ingenious Reel is a local-first, open-source video intelligence and animation platform consisting of two complementary subsystems:

**Video Intelligence Platform** — a Python-based agentic system that downloads, transcribes, analyses, and understands videos. It produces structured analysis artefacts (transcripts, scene data, visual observations) that feed the renderer.

**Ingenious Reel Renderer** — a Rust CLI that takes a `config.json` scene description and renders it as a polished H.264 MP4 without touching any external service. It is the production engine for ad creative, social content, and animation templates.

Together, the full pipeline is:

```
Video URL
    ↓
Video Intelligence Platform    ← download, transcribe, analyse, understand
    ↓
analysis.json + config scaffold
    ↓
Rust Renderer                  ← compose frames, encode MP4
    ↓
output.mp4
```

Both subsystems run entirely on-device, support CPU-only execution, and are designed for machines with as little as 4 GB RAM.

---

## 2. Subsystem A — Video Intelligence Platform

### 2.1 Objective

Build a complete, local-first video processing and intelligence system capable of:

- Downloading videos from supported URLs.
- Extracting and processing audio and video.
- Transcribing audio using locally-running open-source speech-to-text models.
- Analysing video frames and scenes.
- Understanding video content by combining audio and visual information.
- Generating summaries, chapters, key moments, transcripts, and structured notes.
- Supporting intelligent agentic workflows.
- Running locally on macOS, Linux, and Windows.
- Operating on devices with as little as 4 GB RAM.

### 2.2 Architecture — Five Skills

The platform is organised into exactly five top-level skills. All processing logic lives in Python scripts; skills define the invocation contract.

```
video-orchestrator
    ├── video-downloader
    ├── video-transcriber
    ├── video-analyzer
    └── video-intelligence
```

| Skill | Responsibility |
|---|---|
| `video-downloader` | URL validation, metadata extraction, video download, format selection, download validation |
| `video-transcriber` | Audio extraction, preprocessing, local STT model selection, transcription, timestamp generation, subtitle export |
| `video-analyzer` | Frame extraction, configurable sampling, scene detection, visual content analysis, key-moment identification |
| `video-intelligence` | Content understanding, transcript + visual synthesis, summarisation, chapter generation, Q&A, structured reports |
| `video-orchestrator` | Intent understanding, workflow planning, skill selection, dependency management, run lifecycle, failure recovery |

No new top-level skills may be added without an architectural justification and an update to this document.

### 2.3 Skill and Script Model

```
User Request → Orchestrator → Skill → Python Script → Run Artefacts
```

**Skills** define the invocation contract and delegate to scripts. They contain no processing logic.

**Python scripts** implement all processing. They accept explicit arguments, produce structured outputs, log to the run directory, and support standalone execution.

**Shared infrastructure** (`scripts/core/`) provides: configuration management, hardware detection, run lifecycle, model management, logging, storage, and error handling.

### 2.4 Repository Layout

```
video-intelligence/
├── skills/
│   ├── video-downloader/SKILL.md
│   ├── video-transcriber/SKILL.md
│   ├── video-analyzer/SKILL.md
│   ├── video-intelligence/SKILL.md
│   └── video-orchestrator/SKILL.md
├── scripts/
│   ├── core/
│   │   ├── config.py          # centralised configuration (pydantic)
│   │   ├── hardware.py        # OS, RAM, CPU, GPU detection
│   │   ├── run_manager.py     # run lifecycle + manifest.json
│   │   ├── storage.py         # artefact path resolution
│   │   ├── logger.py          # structured rich logging
│   │   └── model_manager.py   # STT model download + verification
│   ├── download/
│   │   ├── download.py        # yt-dlp wrapper
│   │   ├── metadata.py        # ffprobe metadata extraction
│   │   └── validate.py        # URL + file validation
│   ├── transcribe/
│   │   ├── audio.py           # ffmpeg 16 kHz mono WAV extraction
│   │   ├── transcribe.py      # faster-whisper inference
│   │   └── subtitle.py        # VTT / SRT / plain-text export
│   ├── analyze/
│   │   ├── frames.py          # frame extraction, dedup, 4 detail levels
│   │   └── scene.py           # scene change detection
│   ├── intelligence/
│   │   ├── summarize.py       # video summarisation
│   │   ├── chapters.py        # chapter generation from transcript
│   │   ├── qa.py              # timestamp-aware Q&A
│   │   └── report.py          # Markdown + JSON report builder
│   └── orchestrator/
│       ├── orchestrate.py     # main entry point, CLI
│       ├── planner.py         # intent parsing, workflow planning
│       └── executor.py        # stage execution, retry, resume
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── e2e/
│   └── fixtures/
├── models/                    # (gitignored) shared model cache
├── runs/                      # (gitignored) run artefacts
├── pyproject.toml
└── setup.py
```

### 2.5 Run-Based Artefact Management

Every independent execution creates its own run directory. Artefacts from different runs are never mixed.

**Run ID format:** `{YYYYMMDD}-{8-char-video-slug}-{6-char-uuid}`  
Example: `20241209-mybigvide-a1b2c3`

**Run directory structure:**
```
runs/{run-id}/
  manifest.json      # lifecycle tracking (pydantic-validated)
  video/             # downloaded video + metadata.json
  audio/             # extracted WAV
  transcript/        # transcript.json + subtitles.vtt + transcript.txt
  frames/            # extracted JPEGs
  report/            # report.md + chapters.json + summary.json
  logs/              # run-specific log
```

**manifest.json fields:** `run_id`, `version`, `source`, `created_at`, `updated_at`, `status` (pending / running / completed / failed / interrupted), `workflow`, `stages` (per-stage status + artefact list), `config`, `hardware`, `errors`.

Runs support resumption: stages with `status: completed` are skipped on re-run; interrupted stages restart from scratch.

### 2.6 Speech-to-Text — Technical Decision

**Selected engine:** `faster-whisper` with `compute_type="int8"` on CPU.

Rationale: first-class Python API (`pip install faster-whisper`), no C++ toolchain required, confirmed RAM reduction vs fp32, MIT-compatible licence, cross-platform pip wheels.

**Hardware profiles:**

| Profile | Trigger | Model | Peak RAM |
|---|---|---|---|
| `ultra_lightweight` | < 5 GB system RAM | `tiny` / int8 | ≈ 400 MB |
| `balanced` | 5–12 GB | `small` / int8 | ≈ 1.5 GB |
| `high_accuracy` | > 12 GB | `medium` / int8 | ≈ 3 GB |

Profile is auto-detected via `psutil`. Users may override with `--model`.

Non-batched mode only. Batched mode requires 3.6–4.2 GB and is excluded from the 4 GB configuration.

### 2.7 Frame Extraction

All extraction via `ffmpeg` subprocess. No OpenCV dependency.

| Detail level | Method | Frame cap |
|---|---|---|
| `transcript` | None — text only | 0 |
| `efficient` | `-skip_frame nokey` (keyframes) | 50 |
| `balanced` | `select='gt(scene,0.4)'` | 100 |
| `full` | 1 frame / N seconds | uncapped; warns > 250 |

Near-duplicate removal: each frame is decoded to 16×16 RGB via ffmpeg; frames with mean per-channel difference ≤ 2.0 are discarded.

### 2.8 Python Dependencies

```
yt-dlp>=2024.1        # video download
faster-whisper>=1.0   # local speech-to-text
psutil>=5.9           # hardware detection
rich>=13.0            # terminal output + progress
click>=8.1            # CLI
pydantic>=2.0         # config and manifest validation
```

Dev: `pytest`, `pytest-cov`, `ruff`, `mypy`.

No `torch`, no `opencv-python`, no `langchain`, no C++ extensions.

### 2.9 Agentic Workflow Examples

**Transcript-only:**
```
video-orchestrator → video-downloader → video-transcriber → transcript.vtt
```

**Full analysis:**
```
video-orchestrator → video-downloader → video-transcriber
                   → video-analyzer → video-intelligence → report.md
```

**Summarise existing artefacts:**
```
video-orchestrator → check manifest → video-intelligence (reuse cached transcript + frames)
```

The orchestrator never repeats a completed stage unless `--force` is passed.

### 2.10 Functional Requirements

#### Download

| ID | Requirement | Priority |
|---|---|---|
| DL-01 | Accept any URL supported by yt-dlp (YouTube, Vimeo, direct MP4, HLS) | P1 |
| DL-02 | Quality selection; default 720p, configurable | P1 |
| DL-03 | Extract full video metadata via ffprobe; write `metadata.json` | P1 |
| DL-04 | Validate download integrity before proceeding | P1 |
| DL-05 | Report clear error on age-restricted or private videos | P1 |

#### Transcription

| ID | Requirement | Priority |
|---|---|---|
| TR-01 | Try native captions before local STT | P1 |
| TR-02 | Fall back to local faster-whisper inference | P1 |
| TR-03 | Auto-detect language; allow manual override | P1 |
| TR-04 | Export transcript as JSON (segments with timestamps), VTT, SRT, and plain text | P1 |
| TR-05 | Chunk-based processing for long audio on low-RAM devices | P1 |
| TR-06 | Model auto-selection based on available RAM | P1 |
| TR-07 | Automated model download, integrity check, and caching | P1 |

#### Analysis

| ID | Requirement | Priority |
|---|---|---|
| AN-01 | Support four frame extraction detail levels | P1 |
| AN-02 | Near-duplicate frame removal before writing artefacts | P1 |
| AN-03 | Scene change detection via ffmpeg | P1 |
| AN-04 | Configurable extraction interval and frame cap | P1 |
| AN-05 | Validate available disk space before extraction | P1 |

#### Intelligence

| ID | Requirement | Priority |
|---|---|---|
| IN-01 | Generate a structured summary combining transcript and visual observations | P1 |
| IN-02 | Produce timestamped chapter list | P1 |
| IN-03 | Answer timestamp-aware questions against transcript | P2 |
| IN-04 | Export report as Markdown and JSON | P1 |
| IN-05 | Never fabricate transcript text, timestamps, or visual observations | P1 |

#### Orchestration

| ID | Requirement | Priority |
|---|---|---|
| OR-01 | Parse user intent and derive a minimal skill workflow | P1 |
| OR-02 | Skip completed stages on re-run (resumable) | P1 |
| OR-03 | Retry failed stages up to N times before aborting | P1 |
| OR-04 | Write a manifest.json at run start; update at every stage transition | P1 |
| OR-05 | Report execution status after every stage | P1 |
| OR-06 | Validate available RAM and disk space before starting | P1 |

### 2.11 Low-Resource Requirements

| Requirement |
|---|
| All lightweight workflow paths validated on a 4 GB RAM device |
| CPU-only execution supported for every stage |
| No GPU assumed; GPU acceleration is an optional enhancement |
| Audio processed in chunks to bound peak RAM usage |
| Temporary files cleaned between stages |
| Disk space validated before extraction and download |
| Graceful degradation with clear explanation when resources are insufficient |

### 2.12 Testing

| Level | Scope |
|---|---|
| Unit | Individual Python modules: config, hardware, run_manager, metadata parsing, model management, subtitle formatting |
| Integration | Skill-to-script invocation, audio extraction, frame extraction, artefact generation |
| End-to-end | Full transcript-only and full-analysis workflows with a fixture video |
| Performance | RAM consumption per profile, CPU utilisation, model load time, processing throughput |
| Compatibility | macOS (Intel + ARM), Linux, Windows, CPU-only |

Tests must not require a live network connection or large model downloads unless explicitly tagged `@pytest.mark.integration`.

---

## 3. Subsystem B — Rust Renderer

### 3.1 Objective

A single-command, config-driven H.264 renderer. Takes `config.json` and produces an MP4. No external service calls; no Python required.

### 3.2 Architecture

Three binaries share a common library crate (`ingenious_reel`):

| Binary | Role |
|---|---|
| `renderer` | Reads `config.json`, renders each frame into an `RgbaImage`, encodes natively via `ffmpeg-next` (RGBA → YUV420P → libx264 → MP4). Second pass muxes audio. |
| `planner` | Accepts an `analysis.json` from the Video Intelligence Platform and emits a populated `config.json` scaffold. Also generates a minimal stub config. |
| `compare` | Frame-by-frame SSIM comparison between a reference frame directory and a rendered frame directory. Reports per-scene score and writes a visual diff contact sheet. |

### 3.3 Rendering Pipeline

```
config.json
    ↓
Per-frame:
  render_background()   ← solid / gradient / image
  render_image_layer()  ← PNG / JPEG compositing
  render_text_layer()   ← TTF/OTF via ab_glyph (lazy global font cache)
  apply_glow()
  apply_motion_blur()
  ParticleSystem::tick()
  apply_vignette()
    ↓
RgbaImage → RGBA→YUV420P scaler (ffmpeg-next) → libx264 encoder → MP4
    ↓
(optional second pass: ffmpeg subprocess muxes audio with -c:v copy)
```

### 3.4 Rust Dependencies

| Crate | Purpose |
|---|---|
| `ffmpeg-next` | Native H.264 encoding; RGBA→YUV420P scaling |
| `image` + `imageproc` | Frame I/O, pixel ops, Gaussian blur |
| `ab_glyph` | TTF/OTF font rasterisation |
| `serde` / `serde_json` | Config parsing and serialisation |
| `clap` | CLI argument parsing |
| `rayon` | Parallel computation |
| `rand` | Seeded RNG for particle system |
| `thiserror` | Typed `ConfigError` derive |
| `once_cell` | Lazy global font cache; lazy regex |
| `regex` | Hex colour validation in planner |
| `bitflags` | `RenderFlags` bitmask |
| `anyhow` | Propagating errors in binaries |

### 3.5 Renderer Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| REN-01 | All parameters configurable via `config.json`; no hardcoded values | P1 |
| REN-02 | Modular scene system: add, remove, reorder scenes | P1 |
| REN-03 | Easing engine: linear, ease-in/out variants, ease-out-cubic, spring | P1 |
| REN-04 | Text layer: TTF/OTF font, colour, size, position, opacity, shadow, glow | P1 |
| REN-05 | Image/logo layer: place, scale, animate, alpha-composite | P1 |
| REN-06 | Per-layer directional motion blur | P2 |
| REN-07 | Particle system: emitter count, speed, size, colour, lifetime, gravity | P2 |
| REN-08 | Native H.264 encoding; no intermediate PNG files | P1 |
| REN-09 | Resolution and FPS agnostic | P1 |

### 3.6 config.json Schema (abbreviated)

```json
{
  "output": {
    "resolution": [1920, 1080],
    "fps": 30,
    "format": "mp4",
    "path": "./out/render.mp4",
    "crf": 18
  },
  "audio": {
    "source": "./assets/bg_music.mp3",
    "volume": 0.8,
    "fade_out_s": 1.5
  },
  "scenes": [
    {
      "id": "intro",
      "duration_s": 3.0,
      "background": { "type": "gradient", "colors": ["#0a0a1a", "#1a0a3a"] },
      "layers": [
        {
          "type": "text",
          "content": "Your Headline Here",
          "font": "./assets/fonts/Inter-Bold.ttf",
          "size": 72,
          "color": "#ffffff",
          "position": [0.5, 0.45],
          "animation": { "type": "slide_up", "easing": "ease_out_cubic", "duration_s": 0.6 }
        }
      ]
    }
  ],
  "effects": {
    "motion_blur": true,
    "particles": { "enabled": true, "count": 80, "color": "#7c6af7" },
    "glow": { "enabled": true, "radius": 12, "intensity": 0.6 }
  }
}
```

---

## 4. Integrated Pipeline

```
Video URL
    ↓
video-orchestrator                    # plan the workflow
    ↓
video-downloader                      # yt-dlp → video + metadata.json
    ↓
video-transcriber                     # faster-whisper → transcript.json + .vtt
    ↓
video-analyzer                        # ffmpeg frames → scene data
    ↓
video-intelligence                    # analysis report → analysis.json
    ↓
planner (Rust)                        # analysis.json → config.json scaffold
    ↓
renderer (Rust)                       # config.json → MP4
    ↓
compare (Rust)                        # SSIM diff against reference
```

The Video Intelligence Platform feeds the Rust renderer. Each subsystem is independently useful; the full pipeline is their composition.

---

## 5. Quality Bar

| ID | Criterion |
|---|---|
| QA-01 | No hardcoded values in the renderer. All parameters flow from `config.json`. |
| QA-02 | SSIM ≥ 0.75 on key frames at scene boundaries. Document anything structurally impossible to match. |
| QA-03 | Zero visual stutters: consistent frame pacing verified with ffprobe PTS analysis. |
| QA-04 | Audio/video sync within ±1 frame at any point in the output. |
| QA-05 | Renderer handles any duration, resolution (SD→4K) and aspect ratio without code changes. |
| QA-06 | Full render reproducible from a clean install using only `Cargo.toml` / `requirements.txt` and system deps. |
| QA-07 | 4 GB RAM lightweight workflow validated by actual execution measurement, not theoretical model size. |
| QA-08 | All automated tests pass on macOS (Intel + ARM), Linux, and Windows. |

---

## 6. Out of Scope (v0.2)

- GUI or web interface — CLI only
- GPU-accelerated rendering
- 3D / depth-of-field simulation
- AI-generated asset creation (images, music)
- Native After Effects / Premiere export
- Private or authenticated video URLs requiring browser cookie injection
- Real-time preview playback
- Multi-track audio mixing
- Cloud-hosted inference or paid transcription APIs

---

## 7. Open Questions

| ID | Question |
|---|---|
| OQ-01 | **Font licensing:** How should the system handle detected fonts not freely available? Fallback strategy needed. |
| OQ-02 | **Whisper licence:** `faster-whisper` README does not state its licence explicitly; verify the LICENSE file before distribution. |
| OQ-03 | **First reference video:** Which video should be used to build and validate the initial pipeline end-to-end? |
| OQ-04 | **Analysis handoff schema:** Define the full `analysis.json` schema that the Video Intelligence Platform writes and the Rust `planner` reads before implementing Stage 3. |
| OQ-05 | **Windows faster-whisper wheels:** Confirm ctranslate2 and PyAV wheel availability on Windows before marking cross-platform as done. |
