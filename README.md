# Ingenious Reel

A local-first, open-source video intelligence and animation platform, built in Rust.

**Video Intelligence Platform** — downloads, transcribes, analyses, and understands videos. Runs entirely on-device, no paid APIs, designed for 4 GB RAM devices.

**Animation Renderer** — renders `config.json` scene descriptions to H.264 MP4. No Python required. Single `cargo build`.

---

## Pipeline

```
Video URL
    ↓
video-orchestrator                    plan the workflow
    ↓
video-downloader                      yt-dlp → video + metadata.json
    ↓
video-transcriber                     whisper-rs → transcript.json + .vtt
    ↓
video-analyzer                        ffmpeg frames → scene data
    ↓
video-intelligence                    report.md + analysis.json
    ↓
planner (Rust)                        analysis.json → config.json scaffold
    ↓
renderer (Rust)                       config.json → MP4
    ↓
compare (Rust)                        SSIM diff against reference
```

---

## Requirements

```bash
# macOS
brew install rust ffmpeg pkgconf yt-dlp

# Linux (Debian/Ubuntu)
sudo apt install build-essential ffmpeg libavcodec-dev libavformat-dev \
  libavutil-dev libswscale-dev libswresample-dev pkg-config
pip install yt-dlp

# Windows — see scripts/install-deps.ps1
```

---

## Build

```bash
cargo build --release
```

All binaries in `target/release/`: `ingenious-reel` (main CLI), `renderer`, `planner`, `compare`.

---

## Quickstart

### Transcribe a video

```bash
ingenious-reel orchestrate \
  --url "https://youtube.com/watch?v=EXAMPLE" \
  --workflow transcribe
# → runs/{run-id}/transcript/transcript.vtt
```

### Full analysis and report

```bash
ingenious-reel orchestrate \
  --url "https://youtube.com/watch?v=EXAMPLE" \
  --workflow full
# → runs/{run-id}/report/report.md
```

### Resume an interrupted run

```bash
ingenious-reel orchestrate --resume {run-id}
```

### List all runs

```bash
ingenious-reel runs list
```

### Render from a config

```bash
./target/release/renderer --config config.json
./target/release/renderer --config config.json --output ./out/my_video.mp4
```

### Generate a stub config

```bash
./target/release/planner --stub --output config.json
```

### Generate config from an analysis

```bash
./target/release/planner analysis.json --output config.json
./target/release/renderer --config config.json
```

### Compare rendered output against reference frames

```bash
./target/release/compare \
  --reference ./runs/20241209-example-abc123/frames \
  --rendered  ./out/frames \
  --output    ./compare \
  --threshold 0.75
```

---

## Project structure

```
ingenious-reel/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── config.rs              # Serde config models + ConfigError (thiserror)
│   ├── easing.rs              # 11 easing functions
│   ├── layers/
│   │   ├── background.rs
│   │   ├── text.rs            # ab_glyph, lazy font cache
│   │   └── image_layer.rs
│   ├── effects/
│   │   ├── glow.rs
│   │   ├── blur.rs
│   │   └── particles.rs
│   └── bin/
│       ├── renderer.rs        # config.json → MP4 (ffmpeg-next)
│       ├── planner.rs         # analysis.json / stub → config.json
│       └── compare.rs         # SSIM frame comparison
│
├── [planned] src/orchestrator/     # agentic workflow DAG (petgraph)
├── [planned] src/skills/           # 5 skill capability interfaces
├── [planned] src/downloader/       # yt-dlp subprocess wrapper
├── [planned] src/transcriber/      # whisper-rs / sherpa-rs STT
├── [planned] src/analyzer/         # ffmpeg frames, scene detection, dedup
├── [planned] src/intelligence/     # summaries, chapters, reports
├── [planned] src/infrastructure/   # SQLite (sqlx), filesystem, model manager
│
├── config.json                # working example render config
├── scripts/
│   ├── install-deps.sh        # macOS + Linux dep installer
│   └── install-deps.ps1       # Windows dep installer
│
├── memory/                    # design documentation
│   ├── PRD.md                 # product requirements
│   ├── roadmap/phases.md      # implementation roadmap
│   ├── research/              # STT comparison, reference analysis, Rust ecosystem
│   ├── architecture/          # ADRs (ADR-001 through ADR-004)
│   └── ideas/                 # captured ideas and future directions
│
├── .agents/skills/            # development workflow skills
├── .claude/skills/            # symlinks to .agents/skills/
├── AGENTS.md
└── CLAUDE.md
```

---

## Skills

### Platform skills (invoke via `ingenious-reel orchestrate`)

| Skill | Capability |
|---|---|
| `video-orchestrator` | Any video processing request — entry point |
| `video-downloader` | Download only |
| `video-transcriber` | Transcription only |
| `video-analyzer` | Frame extraction and scene analysis |
| `video-intelligence` | Summarisation, chapters, Q&A, reports |

### Development workflow skills

| Skill | Invoke when |
|---|---|
| `workspace-setup` | Starting change work (creates branch + baseline) |
| `verify-before-done` | Before claiming any work is done |
| `systematic-debugging` | Build failure, panic, unexpected output |
| `write-commit` | Staging and committing |
| `change-review` | Before merging non-trivial changes |

---

## Rust crate dependencies

### Foundation

| Crate | Purpose |
|---|---|
| `tokio` | Async runtime |
| `clap` | CLI |
| `serde` / `serde_json` | Serialisation |
| `toml` | Configuration |
| `anyhow` + `thiserror` | Error handling |
| `tracing` + `tracing-subscriber` | Structured logging |
| `sqlx` | SQLite for run metadata |
| `uuid` | Run identifiers |
| `chrono` | Timestamps |
| `rayon` | CPU parallelism |
| `sysinfo` | Hardware detection |
| `indicatif` | Progress bars |
| `petgraph` | Workflow dependency graph |
| `backoff` | Exponential retry |

### Media

| Crate | Purpose |
|---|---|
| `ffmpeg-next` | FFmpeg bindings — encoding, audio extraction, frames |
| `image` + `imageproc` | Frame I/O, pixel ops |
| `ab_glyph` | TTF/OTF font rasterisation (renderer) |
| `symphonia` | Pure Rust audio decoding (evaluate) |

### Speech-to-text (pending Phase 4 benchmark)

| Crate | Backend |
|---|---|
| `whisper-rs` | whisper.cpp |
| `sherpa-rs` | sherpa-onnx |
| `transcribe-rs` | Multi-engine unified interface |

### AI and intelligence

| Crate | Purpose |
|---|---|
| `ort` | ONNX Runtime — model inference |
| `fastembed` | Local embeddings for semantic search |
| `llama-cpp-2` | Local LLM for summaries and Q&A (optional) |
| `tantivy` | Full-text search over transcripts |

### Renderer-specific

| Crate | Purpose |
|---|---|
| `regex` | Hex colour validation |
| `bitflags` | `RenderFlags` bitmask |
| `rand` | Seeded RNG for particle system |
| `once_cell` | Lazy global font cache |

---

## config.json reference (renderer)

| Key | Type | Description |
|---|---|---|
| `output.resolution` | `[w, h]` | Frame size in pixels |
| `output.fps` | `int` | Frames per second |
| `output.path` | `string` | Output MP4 path |
| `output.crf` | `int` | H.264 quality (0 = lossless, 18 = high, 28 = low) |
| `audio.source` | `string\|null` | Path to audio file for second-pass mux |
| `audio.fade_out_s` | `float` | Fade-out duration |
| `scenes[].id` | `string` | Unique scene identifier |
| `scenes[].duration_s` | `float` | Scene length in seconds |
| `scenes[].background.type` | `solid\|gradient\|image` | Background type |
| `scenes[].layers[].type` | `text\|image` | Layer type |
| `effects.particles.enabled` | `bool` | Enable particle system |
| `effects.glow.enabled` | `bool` | Enable global glow |
| `effects.vignette` | `0–1` | Vignette strength |

**Animation types:** `none` `fade_in` `slide_up` `slide_down` `slide_left` `slide_right`

**Easing functions:** `linear` `ease_in_quad` `ease_out_quad` `ease_in_out` `ease_in_cubic` `ease_out_cubic` `ease_in_out_cubic` `ease_out_expo` `ease_in_expo` `ease_out_back` `spring`

---

## Validation

```bash
cargo fmt --check && cargo build && cargo clippy --all-targets -- -D warnings && cargo test
```

All four checks must pass before claiming any work is done.

---

## Documentation

All design documentation lives in `memory/`:

| Document | Contents |
|---|---|
| `memory/PRD.md` | Product requirements, v0.3 |
| `memory/roadmap/phases.md` | Implementation phases and milestones |
| `memory/research/stt-models.md` | STT engine comparison |
| `memory/research/reference-repos.md` | Reference implementation analysis |
| `memory/research/rust-ecosystem.md` | Rust crate evaluation |
| `memory/architecture/ADR-001-rust-first.md` | Why Rust-first |
| `memory/architecture/ADR-002-five-skills.md` | Five-skill architecture decision |
| `memory/architecture/ADR-003-stt-engine.md` | STT engine selection (pending benchmark) |
| `memory/architecture/ADR-004-persistence.md` | SQLite + filesystem persistence |
| `memory/ideas/platform-ideas.md` | Captured ideas and future directions |

---

## Licence

Apache-2.0 — see `LICENSE`.
