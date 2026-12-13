---
name: fixture-setup
description: "Use when a platform workflow skill (run-downloader, run-transcriber, run-analyzer, run-intelligence, run-pipeline) needs a local fixture video and there is no output/fixtures/sample.mp4 yet. Triggers include 'set up fixtures', 'download test video', 'create fixture', 'fixture missing', 'sample.mp4 not found'."
license: MIT
compatibility: Requires yt-dlp >= 2025.01.01 and ffmpeg on PATH. Downloads ~10–30 MB of video data.
---

# Fixture setup

Download and cache a canonical short test video to `output/fixtures/sample.mp4`
so that platform workflow skills can run without network access.

The canonical fixture is a short (< 90 s), permissively licensed video that
is stable (will not be deleted) and representative enough for testing
download, audio extraction, frame extraction, and transcription.

## Canonical fixture

| Field | Value |
| --- | --- |
| URL | `https://www.youtube.com/watch?v=jNQXAC9IVRw` |
| Title | "Me at the zoo" (first YouTube video, public domain) |
| Duration | ~19 seconds |
| Licence | Public domain / YouTube public |

A 19-second video keeps download time and disk use minimal while still
exercising the full pipeline.

## When not to use it

- Fixtures already exist at `output/fixtures/sample.mp4`: skip this skill.
- Running pure unit tests that do not require a real video: not needed.

## Workflow

### 1. Check for existing fixtures

```bash
ls output/fixtures/ 2>/dev/null && echo "fixtures present" || echo "fixtures missing"
```

If `output/fixtures/sample.mp4` exists and is non-empty, stop. The fixture
is already set up.

### 2. Check prerequisites

```bash
yt-dlp --version
ffmpeg -version 2>&1 | head -1
```

Both must be present. If yt-dlp is missing, run:

```bash
python3 -m pip install --upgrade 'yt-dlp>=2025.01.01'
# or: brew install yt-dlp
```

### 3. Create the fixtures directory

```bash
mkdir -p output/fixtures
```

### 4. Download the canonical fixture

```bash
yt-dlp \
  --no-playlist \
  --format "bestvideo[height<=480]+bestaudio/best[height<=480]" \
  -o "output/fixtures/%(id)s.%(ext)s" \
  "https://www.youtube.com/watch?v=jNQXAC9IVRw"
```

After download, find the produced file:

```bash
ls output/fixtures/
```

The file will be named after the video ID (e.g. `jNQXAC9IVRw.mp4` or `.webm`).

### 5. Rename to the canonical fixture path

```bash
# Find the downloaded video file
FIXTURE=$(ls output/fixtures/*.mp4 output/fixtures/*.webm output/fixtures/*.mkv 2>/dev/null | head -1)
mv "${FIXTURE}" output/fixtures/sample.mp4
```

### 6. Verify the fixture

```bash
ffprobe -v quiet -print_format json -show_format output/fixtures/sample.mp4 \
  | python3 -c "
import sys, json
d = json.load(sys.stdin)
fmt = d['format']
print(f\"duration: {float(fmt['duration']):.1f}s\")
print(f\"size: {int(fmt['size']) // 1024} KB\")
print(f\"format: {fmt['format_name']}\")
"
```

Expected: duration ≈ 18–20 s, size < 5 MB at 480p.

### 7. Extract the WAV fixture

For transcription tests, extract a 16 kHz mono WAV:

```bash
ffmpeg -y -i output/fixtures/sample.mp4 \
  -vn -acodec pcm_s16le -ar 16000 -ac 1 \
  output/fixtures/sample.wav
```

Verify:

```bash
ffprobe -v quiet -print_format json -show_streams output/fixtures/sample.wav \
  | python3 -c "
import sys, json
s = json.load(sys.stdin)['streams'][0]
print(f\"sample_rate: {s['sample_rate']} (expected: 16000)\")
print(f\"channels: {s['channels']} (expected: 1)\")
"
```

### 8. Record the result

Write `output/scratchpad/main/fixture-setup.md`:

```markdown
# Fixture setup: <date>

- URL: https://www.youtube.com/watch?v=jNQXAC9IVRw
- Video: output/fixtures/sample.mp4 (<size> KB, <duration>s)
- WAV: output/fixtures/sample.wav (16000 Hz, mono)
- Verdict: PASS / FAIL — <reason if failed>
```

### 9. Done criteria

- `output/fixtures/sample.mp4` exists and is non-empty.
- `output/fixtures/sample.wav` exists, 16000 Hz, 1 channel.
- Result written to `output/scratchpad/main/fixture-setup.md`.

## Alternative: use a local video

If network is unavailable or the canonical video is inaccessible, copy any
short video to `output/fixtures/sample.mp4` and extract the WAV (step 7).
The video should be ≥ 10 seconds and have an audio track.

## Red flags

- Using a long video (> 5 minutes) — keep fixture small to keep tests fast.
- Committing fixtures to git — `output/` is git-ignored; keep it that way.
- Using a video you do not have permission to distribute.

## Outputs

- `output/fixtures/sample.mp4` (git-ignored).
- `output/fixtures/sample.wav` (git-ignored).
- `output/scratchpad/main/fixture-setup.md` (git-ignored).
