# Ingenious Reel

A local-first, open-source video intelligence and animation platform.

Two complementary subsystems:

- **Video Intelligence Platform** — Python agentic system: download, transcribe, analyse, and understand videos. Runs locally with no paid APIs. Designed for 4 GB RAM devices.
- **Rust Renderer** — config-driven H.264 renderer: compose scenes from `config.json` and encode natively to MP4. No Python required.

Together they form an end-to-end pipeline: ingest a reference video, extract its structure, and produce a fully customisable animation.

---

## Full pipeline

```
Video URL
    ↓  video-intelligence platform
Download  →  Transcribe  →  Analyse  →  Intelligence report
    ↓
analysis.json + config.json scaffold
    ↓  rust renderer
render + compare
    ↓
output.mp4
```

---

## Requirements

### Rust renderer

```bash
# macOS
brew install rust ffmpeg pkgconf

# Linux
sudo apt install ffmpeg libavcodec-dev libavformat-dev libavutil-dev libswscale-dev pkg-config

# Windows — see scripts/install-deps.ps1
```

### Video Intelligence Platform

```bash
# System: Python 3.10+, ffmpeg, yt-dlp
brew install python ffmpeg yt-dlp     # macOS
sudo apt install python3 ffmpeg       # Linux, then: pip install yt-dlp
```

---

## Build (Rust)

```bash
cargo build --release
```

Binaries in `target/release/`: `renderer`, `planner`, `compare`.

---

## Setup (Python)

```bash
cd video-intelligence
python setup.py          # detects hardware, installs dependencies, downloads STT model
```

The setup script selects the appropriate `faster-whisper` model for the available RAM automatically:

| Available RAM | Model | Peak usage |
|---|---|---|
| < 5 GB | tiny / int8 | ≈ 400 MB |
| 5–12 GB | small / int8 | ≈ 1.5 GB |
| > 12 GB | medium / int8 | ≈ 3 GB |

Override with `--model tiny|base|small|medium|large`.

---

## Quickstart

### Download and transcribe a video

```bash
cd video-intelligence
python scripts/orchestrator/orchestrate.py \
  --url "https://youtube.com/watch?v=EXAMPLE" \
  --workflow transcribe
```

Output: `runs/{run-id}/transcript/transcript.vtt`

### Full analysis

```bash
python scripts/orchestrator/orchestrate.py \
  --url "https://youtube.com/watch?v=EXAMPLE" \
  --workflow full
```

Output: `runs/{run-id}/report/report.md`

### Resume an interrupted run

```bash
python scripts/orchestrator/orchestrate.py --resume {run-id}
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

### Generate a config from an analysis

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
│   │   ├── background.rs      # Solid / gradient / image backgrounds
│   │   ├── text.rs            # Text rendering (ab_glyph, lazy font cache)
│   │   └── image_layer.rs     # PNG/JPEG alpha compositing
│   ├── effects/
│   │   ├── glow.rs            # Gaussian bloom
│   │   ├── blur.rs            # Motion blur
│   │   └── particles.rs       # Deterministic particle system
│   └── bin/
│       ├── renderer.rs        # CLI: config.json → MP4 (ffmpeg-next)
│       ├── planner.rs         # CLI: analysis.json / stub → config.json
│       └── compare.rs         # CLI: SSIM frame comparison
├── config.json                # Working example config
├── scripts/
│   ├── install-deps.sh        # macOS + Linux dep installer
│   └── install-deps.ps1       # Windows dep installer
│
├── video-intelligence/
│   ├── skills/
│   │   ├── video-downloader/SKILL.md
│   │   ├── video-transcriber/SKILL.md
│   │   ├── video-analyzer/SKILL.md
│   │   ├── video-intelligence/SKILL.md
│   │   └── video-orchestrator/SKILL.md
│   ├── scripts/
│   │   ├── core/              # config, hardware, run_manager, logger, model_manager
│   │   ├── download/          # download.py, metadata.py, validate.py
│   │   ├── transcribe/        # audio.py, transcribe.py, subtitle.py
│   │   ├── analyze/           # frames.py, scene.py
│   │   ├── intelligence/      # summarize.py, chapters.py, qa.py, report.py
│   │   └── orchestrator/      # orchestrate.py, planner.py, executor.py
│   ├── tests/
│   ├── pyproject.toml
│   └── setup.py
│
├── .agents/skills/            # development workflow skills
│   ├── workspace-setup/
│   ├── verify-before-done/
│   ├── systematic-debugging/
│   ├── write-commit/
│   └── change-review/
├── AGENTS.md
└── CLAUDE.md
```

---

## Skills

### Platform skills (invoke to process videos)

| Skill | Invoke when |
|---|---|
| `video-orchestrator` | Any video processing request |
| `video-downloader` | Download only |
| `video-transcriber` | Transcription only |
| `video-analyzer` | Frame extraction / scene analysis |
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
| `scenes[].background.colors` | `[hex, …]` | Gradient stops |
| `scenes[].layers[].type` | `text\|image` | Layer type |
| `effects.particles.enabled` | `bool` | Enable particle system |
| `effects.glow.enabled` | `bool` | Enable global glow |
| `effects.vignette` | `0–1` | Vignette strength |
| `scenes[].transition_in` | `none\|fade` | Transition from previous scene |

**Animation types:** `none` `fade_in` `slide_up` `slide_down` `slide_left` `slide_right`

**Easing functions:** `linear` `ease_in_quad` `ease_out_quad` `ease_in_out` `ease_in_cubic` `ease_out_cubic` `ease_in_out_cubic` `ease_out_expo` `ease_in_expo` `ease_out_back` `spring`

---

## Rust crate dependencies

| Crate | Purpose |
|---|---|
| `ffmpeg-next` | Native H.264 encoding; RGBA→YUV420P scaling |
| `image` + `imageproc` | Frame I/O, pixel ops, Gaussian blur |
| `ab_glyph` | TTF/OTF font rasterisation |
| `serde` / `serde_json` | Config parsing and serialisation |
| `clap` | CLI argument parsing |
| `rayon` | Parallel computation |
| `rand` | Seeded RNG for particle system |
| `thiserror` | Typed `ConfigError` |
| `once_cell` | Lazy global font cache; lazy hex-colour regex |
| `regex` | Hex colour validation |
| `bitflags` | `RenderFlags` bitmask |
| `anyhow` | Error propagation in binaries |

---

## Validation (Rust)

```bash
cargo fmt --check && cargo build && cargo clippy --all-targets -- -D warnings && cargo test
```

All four checks must pass before claiming any Rust work is done.

## Tests (Python)

```bash
cd video-intelligence
python -m pytest tests/ -v
```

Unit tests run without network access or model downloads. Integration and e2e tests are tagged and skipped by default.

---

## Licence

Apache-2.0 — see `LICENSE`.

Third-party dependency licences are documented in `THIRD_PARTY_LICENSES.md`.
