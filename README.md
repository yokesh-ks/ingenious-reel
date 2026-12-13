# Ingenious Reel

[![Build](https://img.shields.io/github/actions/workflow/status/yokesh-ks/ingenious-reel/ci.yml?branch=main)](https://github.com/yokesh-ks/ingenious-reel/actions)
[![Licence](https://img.shields.io/badge/licence-Apache--2.0-blue)](#licence)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey)](#requirements)

A local-first, open-source video intelligence and animation platform written in Rust.

- **Runs entirely on-device.** No paid APIs. No cloud. Designed for 4 GB RAM.
- **Downloads, transcribes, analyses, and reports on any video** from a single command.
- **Renders animated scenes** from a JSON config to H.264 MP4 — no Python, no intermediate PNGs.
- **Resumes interrupted runs.** Every stage is checkpointed; re-run picks up where it left off.
- **Single binary.** `cargo build --release` produces everything.

---

## Pipeline

```
Video URL
    │
    ▼
orchestrator          plan the workflow, build the DAG
    │
    ▼
downloader            yt-dlp → video + metadata.json
    │
    ▼
transcriber           whisper-cli → transcript.json + .vtt / .srt
    │
    ▼
analyzer              ffmpeg frames → scene data + dedup
    │
    ▼
intelligence          summariser, chapters, Q&A → report.md + analysis.json
    │
    ▼
planner               analysis.json → config.json scaffold
    │
    ▼
renderer              config.json → H.264 MP4
    │
    ▼
compare               SSIM frame diff against reference
```

---

## Requirements

| Dependency | macOS | Linux | Windows |
|---|---|---|---|
| Rust (stable) | `rustup` | `rustup` | `rustup` |
| FFmpeg | `brew install ffmpeg` | `apt install ffmpeg libavcodec-dev libavformat-dev libavutil-dev libswscale-dev libswresample-dev pkg-config` | see `scripts/install-deps.ps1` |
| yt-dlp | `brew install yt-dlp` | `pip install yt-dlp` | see `scripts/install-deps.ps1` |
| whisper-cli | bundled via `whisper-rs` | bundled | bundled |

Or run the platform script once after cloning:

```bash
# macOS / Linux
bash scripts/install-deps.sh

# Windows (PowerShell)
.\scripts\install-deps.ps1
```

---

## Build

```bash
cargo build --release
```

Produces four binaries in `target/release/`:

| Binary | Purpose |
|---|---|
| `ingenious-reel` | Main CLI — orchestrate, transcribe, analyse |
| `renderer` | Render `config.json` → MP4 |
| `planner` | Generate a `config.json` scaffold from analysis output |
| `compare` | SSIM frame diff between two render outputs |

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

### Compare two renders

```bash
./target/release/compare \
  --reference ./runs/{run-id}/frames \
  --rendered  ./out/frames \
  --output    ./compare \
  --threshold 0.75
```

---

## Project structure

```
src/
├── lib.rs
├── config.rs               renderer config models (serde + thiserror)
├── easing.rs               11 easing functions
├── error.rs                shared error types
├── hardware.rs             hardware profile detection (sysinfo)
├── logger.rs               tracing + run-scoped log files
├── manifest.rs             run manifest schema
├── run_manager.rs          run lifecycle state machine
├── platform_config.rs      TOML config + env overrides
├── storage.rs              run directory management
├── db/                     SQLite schema (sqlx) — runs, stages, artefacts
├── media/                  downloader (yt-dlp), audio extractor, frames, metadata
├── transcription/          model manager, VAD, whisper-cli, subtitle export
├── analysis/               frame sampler, scene detection, dedup, visual analyser
├── intelligence/           summariser, chapters, Q&A, report builder, FTS5 search
├── orchestrator/           DAG planner, executor, retry, resume
├── skills/                 five skill capability interfaces
├── layers/                 rendering layers (background, text, image)
├── effects/                visual effects (blur, glow, particles)
└── bin/
    ├── orchestrate.rs      main CLI entry point
    ├── renderer.rs         config.json → MP4 (ffmpeg-next)
    ├── planner.rs          analysis.json / stub → config.json
    └── compare.rs          SSIM frame comparison
```

---

## Validation

All four checks must pass before claiming any work is done:

```bash
cargo fmt --check && cargo build && cargo clippy --all-targets -- -D warnings && cargo test
```

---

## Contributing

Contributions are welcome. Please read [AGENTS.md](AGENTS.md) for the project principles and working agreements before opening a PR. The short version:

- One branch per change (`feat/…`, `fix/…`, `docs/…`).
- Run the validation block above and show the output.
- Humans own merges — do not merge your own PR.

---

## Documentation

Design documentation lives in `memory/`:

| Document | Contents |
|---|---|
| [`memory/PRD.md`](memory/PRD.md) | Product requirements |
| [`memory/roadmap/phases.md`](memory/roadmap/phases.md) | Implementation phases and milestones |
| [`memory/architecture/`](memory/architecture/) | ADR-001 through ADR-004 |
| [`memory/research/`](memory/research/) | STT comparison, Rust ecosystem, reference analysis |
| [`memory/ideas/platform-ideas.md`](memory/ideas/platform-ideas.md) | Captured ideas and future directions |

---

## Licence

Apache-2.0 — see [`LICENSE`](LICENSE).
