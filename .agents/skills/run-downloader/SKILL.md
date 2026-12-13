---
name: run-downloader
description: "Use when testing or validating the video downloader skill: downloading a video with yt-dlp, checking output files, verifying metadata extraction, and confirming caption extraction. Triggers include 'test the downloader', 'download a test video', 'check yt-dlp integration', 'validate download output'."
license: MIT
compatibility: Requires yt-dlp >= 2025.01.01 and ffprobe on PATH. No live network required when using a local fixture file.
---

# Run downloader

Exercise the `YtDlpDownloader` and `MetadataExtractor` against a local
fixture video or a real URL, verify the output structure, and confirm that
all `DownloadOutput` fields are populated correctly.

## When not to use it

- Pure Rust unit tests: run `cargo test media::downloader` directly.
- Fixing a bug in the downloader code: use `systematic-debugging` first.

## Workflow

### 1. Check prerequisites

```bash
yt-dlp --version
ffprobe -version 2>&1 | head -1
```

The yt-dlp version must be ≥ 2025.01.01 (required for YouTube Shorts SABR
streaming). If it is below the minimum, print the upgrade command from
`src/media/downloader.rs` (`YTDLP_MIN_VERSION`) and stop.

```bash
cargo build 2>&1 | tail -5
```

Build must succeed before testing anything.

### 2. Decide: fixture or live URL

**Fixture (preferred — no network required):**

Use `output/fixtures/sample.mp4` if it exists. If it does not exist, use the
`fixture-setup` skill to download and cache a canonical test video first, or
skip to the metadata-only path in step 3.

**Live URL:**

Use only a short video (< 2 minutes) to keep the run fast. Record the URL
in `output/scratchpad/<branch>/downloader-run.md`.

### 3. Run the downloader unit tests

```bash
cargo test media::downloader -- --nocapture
```

All existing tests must pass. If any fail, use `systematic-debugging`
before continuing.

### 4. Validate metadata extraction on a local file

If a fixture video exists at `output/fixtures/sample.mp4`:

```bash
ffprobe -v quiet -print_format json -show_streams -show_format \
  output/fixtures/sample.mp4 | head -40
```

Then write and run a quick inline Rust test or use the `metadata::extract`
function directly via a small `cargo test` invocation that calls
`media::metadata::extract` on the fixture path and asserts:

- `duration_secs` is `Some(_)` and > 0.0
- `width` and `height` are `Some(_)`
- `title` is `Some(_)`

### 5. Validate URL check

```bash
cargo test media::metadata -- --nocapture
```

Confirms `validate_url` accepts `https://` and rejects `ftp://`.

### 6. Check caption extraction (optional, requires live URL)

If testing caption extraction, confirm that `.vtt` or `.srt` files appear
in the output directory and that `caption_paths` is non-empty in the
returned `DownloadOutput`.

### 7. Check the DownloadOutput structure

For each run, verify:

| Field | Expected |
| --- | --- |
| `video_path` | `Some(PathBuf)` pointing to an existing file |
| `metadata.title` | `Some(_)` |
| `metadata.duration_secs` | `Some(f64)` > 0 |
| `metadata.width` / `height` | `Some(u32)` |
| `caption_paths` | `[]` (or populated if `extract_captions` was set) |

### 8. Record the result

Write `output/scratchpad/<branch>/downloader-run.md`:

```markdown
# Downloader run: <date>

- yt-dlp version: <version>
- ffprobe: present / missing
- Fixture used: output/fixtures/sample.mp4 / live URL: <url>
- cargo test media::downloader: <exit code>, <N passed>
- metadata::extract: title=<title>, duration=<s>, <width>x<height>
- Verdict: PASS / FAIL — <reason if failed>
```

### 9. Done criteria

- `cargo test media` passes (exit 0, 0 failures).
- Metadata fields are populated for the fixture or downloaded file.
- Result written to `output/scratchpad/<branch>/downloader-run.md`.

Run `verify-before-done` before claiming the downloader works.

## Red flags

- Claiming success without showing `cargo test` output.
- Skipping the version check and testing with an old yt-dlp.
- Using a live URL in CI where network is unavailable.

## Outputs

- `output/scratchpad/<branch>/downloader-run.md` (git-ignored).
- Optionally `output/fixtures/sample.mp4` if a fixture was downloaded.
