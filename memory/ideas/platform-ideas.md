# Platform Ideas and Captured Thinking

**Date:** 2026-12-09  
**Purpose:** Raw ideas, future directions, and design explorations — not committed decisions.

---

## Video Intelligence Platform Ideas

### Sampling and analysis

- **Mode-based sampling table** (from reference research): expose `hook` / `condensed` / `forensic` modes to users as named presets alongside the four technical detail levels. Users understand "forensic mode" more intuitively than "token-burner".

- **Duration-first cost gate**: run ffprobe before any frame extraction to compute the expected frame count and disk usage. Warn or abort if above a configurable threshold. Prevents surprise 20 GB frame dumps.

- **Focused range analysis**: `--start 00:02:30 --end 00:05:00` for analysing only a portion of a long video. Smaller frame budget, faster transcription.

- **Timestamp pinning**: `--timestamps 1:23,4:56,9:10` — extract exactly one frame at each timestamp. Useful for validating specific moments.

- **Near-duplicate frame counter**: report what percentage of raw frames were deduplicated. Gives users a sense of how much visual information was retained.

- **Scene boundary extraction**: export a `scenes.json` with hard-cut timestamps and transition types. Feeds the renderer's `planner` directly.

### Transcription

- **Caption-first fallback chain**: native manual captions → native auto-captions → local STT. Avoids running STT inference when high-quality captions already exist.

- **Language detection before model selection**: detect audio language with a lightweight model (or yt-dlp metadata) before loading a full Whisper model. Avoids loading an English-only model for non-English content.

- **Chunked long-audio processing**: split audio into 30-second chunks with 2-second overlap. Process sequentially. Stitch transcripts. Keeps peak RAM flat regardless of video duration.

- **Silence stripping before STT**: VAD removes silent segments before Whisper inference. Reduces inference time on content with long pauses.

- **Transcript confidence scores**: if the STT engine provides segment-level confidence, include in `transcript.json`. Flag low-confidence segments in the report.

### Intelligence

- **Hook detection**: identify the first 20 seconds' spoken hook and visual hook separately. Classify alignment: `aligned`, `visual_carries`, `verbal_carries`, `mismatched`, `both_weak`. Useful for ad creative analysis.

- **Key quote extraction**: identify the single most quotable line per chapter from the transcript.

- **Call-to-action detection**: find moments where the speaker asks the viewer to take an action (subscribe, click, buy). Useful for marketing analysis.

- **Topic taxonomy**: classify video content into a hierarchical category tree (tutorial, explainer, review, vlog, news, etc.).

- **On-screen text extraction**: OCR on frames to extract text that is shown but not spoken. Requires an ONNX OCR model or tesseract integration.

- **Semantic search over transcript**: "Find the part where the speaker explains the architecture" → fastembed similarity over transcript segments → timestamped result.

### Renderer

- **Analysis-to-config pipeline**: the `planner` binary should read `analysis.json` and emit a fully populated `config.json` scaffold. This closes the loop between intelligence and rendering.

- **Preview render**: `--preview` flag renders a 1-frame-per-scene contact sheet (not full video) for quick visual validation of a config before committing to a full render.

- **Template library**: a directory of pre-built `config.json` templates for common animation styles (product launch, tutorial, lifestyle, corporate). Users pick a template and swap only the content.

- **Config diff tool**: compare two `config.json` files and show what changed. Useful for iterating on a template without losing track of edits.

### Orchestration

- **Run history browser**: `ingenious-reel runs list` — list all runs with status, source URL, duration, and artefact count.

- **Run export**: `ingenious-reel runs export {run-id} ./export.zip` — package all artefacts from a run into a ZIP.

- **Workflow dry-run**: `--dry-run` prints the planned workflow DAG without executing anything. Good for previewing what a request will do.

- **Parallel stage execution**: where stages have no data dependency (e.g., frame extraction and transcription can run on different CPU cores after download), run them concurrently. Gated by available RAM check.

- **Run tags and search**: tag runs with custom labels; `runs search --tag product-launch` or `runs search --url youtube.com`.

---

## Architecture Ideas

- **Plugin model for new processing engines**: define a Rust trait for each processing interface (Transcriber, FrameExtractor, SceneDetector). New engines implement the trait and register via config. No recompile required if loaded via dynamic linking.

- **WASM target**: compile processing utilities to WASM for a future browser-based version. Keep the core domain logic WASM-compatible (avoid OS-specific APIs in domain layer).

- **Remote run support**: offload heavy processing to a remote machine via SSH. Orchestrator runs locally; processing runs remotely. Run artefacts synced back via rsync.

- **Watch mode**: `--watch ./videos/` — monitor a directory and automatically process new video files as they appear.

---

## Ideas Not Being Pursued (and Why)

| Idea | Reason deferred |
|---|---|
| GUI / web interface | CLI first; GUI adds significant complexity |
| GPU-accelerated rendering | Out of scope v0.3; CPU baseline first |
| Cloud transcription APIs | Against local-first principle |
| Microservices per skill | Unnecessary operational overhead |
| WhisperX (Python) | Too heavy (requires pyannote + PyTorch); excluded from Rust-first architecture |
| Faster-whisper (Python) | Python dependency; Rust-first means whisper-rs/sherpa-rs instead |
| Native After Effects export | Complex; no open spec; deferred indefinitely |
| Multi-track audio mixing | Out of scope v0.3 |
| AI-generated assets | Out of scope; different product |
