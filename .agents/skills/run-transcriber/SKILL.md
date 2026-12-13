---
name: run-transcriber
description: "Use when testing or validating the transcription skill: running whisper-cli on a WAV file, checking timestamped output, verifying subtitle format export. Triggers include 'test the transcriber', 'transcribe a test file', 'check whisper integration', 'validate transcript output', 'test STT'."
license: MIT
compatibility: Requires whisper-cli (whisper.cpp main binary) and a ggml model file on disk. A 16 kHz mono WAV fixture is needed for a full run; unit tests run without these.
---

# Run transcriber

Exercise `WhisperCliTranscriber` against a fixture WAV file, verify that
segments are produced with correct timestamps, and confirm that all
requested output formats (JSON, VTT, SRT, TXT) are written to disk.

## When not to use it

- Pure unit tests that do not require a WAV file or whisper binary: run
  `cargo test transcription` directly.
- Investigating a transcription accuracy issue: use `systematic-debugging`.

## Workflow

### 1. Check prerequisites

```bash
cargo build 2>&1 | tail -5
```

Build must succeed.

Check for whisper-cli:

```bash
which whisper-cli || which whisper-cpp || which main
```

If no binary is found, note it and proceed to unit-tests-only path (step 3).
Full integration (steps 4–6) requires the binary and a model file.

### 2. Confirm the fixture WAV

The fixture WAV must be 16 kHz mono. Use `output/fixtures/sample.wav` if it
exists. If only `output/fixtures/sample.mp4` exists, extract it:

```bash
ffmpeg -y -i output/fixtures/sample.mp4 \
  -vn -acodec pcm_s16le -ar 16000 -ac 1 \
  output/fixtures/sample.wav
```

Verify the extracted file:

```bash
ffprobe -v quiet -print_format json -show_streams output/fixtures/sample.wav \
  | python3 -c "import sys,json; s=json.load(sys.stdin)['streams'][0]; \
    print(s['sample_rate'], s['channels'])"
```

Expected output: `16000 1`.

### 3. Run unit tests (always)

```bash
cargo test transcription -- --nocapture
```

All existing tests must pass. Tests cover:
- JSON output parsing (`parse_whisper_json_*`)
- VTT header generation (`write_vtt_produces_correct_header`)
- VAD segment detection (`silence_to_speech_*`, `whole_file_segment_*`)

If any fail, use `systematic-debugging` before continuing.

### 4. Run transcriber integration (requires whisper-cli + model)

Identify the model path (e.g. `~/.local/share/ingenious-reel/models/ggml-base.bin`).

Write a minimal Rust integration harness to `output/scratchpad/<branch>/test_transcriber.rs`
or run via `cargo test` with the fixture:

```bash
IR_WHISPER_BINARY=whisper-cli \
IR_WHISPER_MODEL=/path/to/ggml-base.bin \
cargo test transcription::integration -- --nocapture --ignored
```

(If no `#[ignore]` integration tests exist yet, note that and proceed to
step 5 with manual verification.)

### 5. Check output files

After a successful transcription run, confirm that the requested formats
are written to `output/scratchpad/<branch>/transcripts/`:

| Format | File | Required content |
| --- | --- | --- |
| JSON | `transcript.json` | `segments` array; each has `start`, `end`, `text` |
| VTT | `transcript.vtt` | Begins with `WEBVTT` |
| SRT | `transcript.srt` | First block index is `1` |
| TXT | `transcript.txt` | Non-empty plain text |

```bash
head -5 output/scratchpad/<branch>/transcripts/transcript.vtt
```

### 6. Spot-check segment timestamps

Pick the first and last segment from the JSON and confirm:
- `start_secs` ≥ 0.0
- `end_secs` > `start_secs`
- `text` is non-empty after trimming

### 7. Record the result

Write `output/scratchpad/<branch>/transcriber-run.md`:

```markdown
# Transcriber run: <date>

- whisper-cli: found at <path> / not found (unit tests only)
- Model: <path> / not available
- Fixture WAV: output/fixtures/sample.wav (<duration>s, 16kHz mono)
- cargo test transcription: exit <code>, <N passed>
- Integration: PASS / SKIP (no binary) / FAIL — <reason>
- Formats verified: JSON ✓ VTT ✓ SRT ✓ TXT ✓ (or list what was skipped)
- Verdict: PASS / FAIL — <reason if failed>
```

### 8. Done criteria

- `cargo test transcription` passes (exit 0, 0 failures).
- If whisper-cli is available: at least one format file written and verified.
- Result written to `output/scratchpad/<branch>/transcriber-run.md`.

Run `verify-before-done` before claiming the transcriber works.

## Red flags

- Using a non-16kHz or stereo WAV — whisper requires 16 kHz mono.
- Claiming the transcriber works based on unit tests alone when a binary
  is available; run the integration path.
- Skipping timestamp spot-check on the JSON output.

## Outputs

- `output/scratchpad/<branch>/transcriber-run.md` (git-ignored).
- Optionally `output/fixtures/sample.wav` if extracted from fixture video.
