# Reference Repository Analysis

**Date:** 2026-12-09  
**Purpose:** Research inspection of three reference implementations.  
**Note:** These are internal research references. URLs and names must not appear in user-facing documentation.

---

## Repo A — Node.js skill installer (video analysis)

**Type:** Node.js npm package; installs a Claude Code skill.  
**Language:** JavaScript (installer) + Markdown (skill instructions)  
**No Python scripts.** Python appears only as a pip install of Whisper.

### Architecture
- Skill instructions guide an AI agent step-by-step via Markdown
- Agent calls yt-dlp, ffmpeg, ffprobe, Whisper through its shell
- Agent reads contact-sheet images with vision
- No programmatic processing logic — entirely prompt-driven

### Key ideas

**Three sampling modes:**

| Mode | Window | Sampling | Audio |
|---|---|---|---|
| `hook` | First 20s | 1 fps (20 frames, 1 sheet) | Trimmed to 0:20 |
| `condensed` (default) | Whole video | 1 frame / 3s | Full |
| `forensic` | Whole video | 1 fps | Full |

**Contact-sheet tiling:**
- 30 frames per sheet
- 304px cell width (250px for vertical video) so subtitles remain readable
- Sheets fed to vision model in batches of 8–10

**Cost gate:** abort if run would exceed 15 sheets; ask user to choose cheaper mode.

**Duration-first approach:** run ffprobe before any frame extraction to know the cost up front.

**Whisper model choices:** `tiny.en` (fastest), `base.en` (default), `small.en` (~3× slower).

**Output layout:**
```
video-analytics/<date>-<slug>/
  transcript.md   analysis.md   hook-rewrites.md
  media/  audio/  frames/
```

### What we reuse
- 30-frame contact-sheet tiling idea
- Duration-first cost gate
- Mode-to-sampling table pattern
- Sampling density per video duration

### What we improve
- Replace Markdown-only logic with testable Rust processing code
- Persistent run management (manifest, resume)
- Rust-native STT instead of pip Whisper
- Cross-platform without Node.js dependency

---

## Repo B — Bash/Python inline skill (YouTube analyzer)

**Type:** Agent skill with inline Bash + Python snippets.  
**Language:** Bash, inline `python3 -c` snippets.  
**No separate script files.** All logic in SKILL.md instructions.

### Architecture
- Two-pass subtitle extraction: `yt-dlp --dump-json` → extract subtitle URL → `curl`
- Adaptive frame interval table based on video duration
- Scene-change filter: `select='gt(scene,0.3)'`
- Temp dirs: `/tmp/yt-analysis-XXXXXX`, cleaned after analysis

**Adaptive interval table:**

| Duration | Interval | Frames |
|---|---|---|
| < 5 min | 10s | 20–30 |
| 5–20 min | 20s | 15–60 |
| 20–60 min | 30–45s | 30–120 |
| > 60 min | 60s | 60–120+ |

**Two-step subtitle extraction** (avoids HTTP 429 on direct subtitle download):
1. `yt-dlp --dump-json | python3 -c "..."` → extract subtitle JSON URL
2. `curl "$url" | parse timestamps` → `transcript.txt`

**Output formats:** Step-by-step guide / Summary / Technical Detail Analysis.

**Error handling table:**
- HTTP 429: use dump-json method; retry with different User-Agent after 10s
- No subtitles: visual-only, inform user
- Transcript is HTML: retry with Mozilla User-Agent
- Video > 60 min: ask user for time range

### What we reuse
- Two-step subtitle extraction logic (yt-dlp dump-json approach)
- Adaptive interval table concept
- Scene-change threshold (0.3–0.4 range)
- Error recovery patterns

### What we improve
- Proper run isolation (not temp dirs that disappear)
- Rust implementation instead of Bash/Python
- Resume capability
- Structured manifest tracking

---

## Repo C — Python scripts skill (most sophisticated)

**Type:** Agent skill with Python scripts invoked from SKILL.md.  
**Language:** Python 3.10+  
**23k stars** — most mature reference.

### Architecture

Script files:
- `watch.py` — main orchestrator; local pipeline or Gemini dispatch
- `frames.py` — all ffmpeg frame logic
- `download.py` — yt-dlp wrapper, caption retrieval, auth
- `transcribe.py` — VTT parsing, range filtering, transcript format
- `whisper.py` — transcription engine + API key lookup
- `local_whisperx.py` — WhisperX local install (~/.cache/watch/whisperx-venv)
- `gemini.py` — Google Files API + model
- `config.py` — configuration
- `runtime.py` — subprocess + stdio helpers
- `setup.py` — dependency checks, WhisperX install (`--check`, `--json`, `--install-whisperx`)

### Four detail levels

| Level | Method | Frame cap |
|---|---|---|
| `transcript` | None | 0 |
| `efficient` | `-skip_frame nokey` (keyframes) | 50 |
| `balanced` | `select='gt(scene,0.20)'` | 100 |
| `token-burner` | Scene-change, uncapped | warns > 250 |

### Near-duplicate removal
- Decode each frame to 16×16 RGB via ffmpeg subprocess
- Discard frame if mean per-channel diff ≤ 2.0 from previous
- `--no-dedup` flag to disable

### Frame resolution and options
- Max 512px wide by default (`--resolution`)
- `--start` / `--end` for focused ranges
- `--timestamps` pins frames at transcript-flagged moments
- `--fps` for uniform sampling override

### Transcription
- Native captions first (manual > ASR, en > de > fr > es)
- `--sub-lang` for explicit language
- Local WhisperX (small model, cpu, int8) in separate venv
- Cloud fallback: Groq whisper-large-v3 or OpenAI whisper-1
- `--no-whisper` for caption-only

### Key frames.py functions
- `get_metadata(video_path)` → ffprobe JSON
- `auto_fps(duration)` / `auto_fps_focus(duration, range)` → computed fps
- `extract(...)` → uniform sampling
- `extract_scene_candidates(...)` → `gt(scene,0.20)` filter
- `extract_keyframes(...)` → `-skip_frame nokey` with uniform fallback if < 4 keyframes
- `extract_at_timestamps(...)` → one frame per timestamp
- `dedupe_perceptual(frames)` → 16×16 RGB comparison
- `_sync_option(...)` → detects `-fps_mode` vs deprecated `-vsync`
- `parse_time / format_time` → SS, MM:SS, HH:MM:SS

### Configuration
- `~/.config/watch/.env` for API keys
- Run directories disposable, cleaned after analysis

### Two engines
- `local`: ffmpeg + yt-dlp + optional transcription
- `gemini`: Google Files API (video upload → model → delete)
- `auto`: picks Gemini when key present; never switches engine mid-run after failure

### What we reuse (ported to Rust)
- 4-level frame detail system
- Perceptual dedup (16×16 RGB, mean diff ≤ 2.0)
- `-skip_frame nokey` for efficient keyframe extraction
- `gt(scene,0.20–0.40)` for scene-change detection
- Fallback: uniform sampling when < 4 keyframes found
- `-fps_mode` vs `-vsync` compatibility check
- `parse_time / format_time` utility logic

### What we improve
- Rust for all processing (not Python)
- Run isolation with manifest and resume support
- No separate Python venv for WhisperX
- SQLite for run metadata
- No cloud dependency (Gemini engine out of scope)
- Proper cross-platform testing
