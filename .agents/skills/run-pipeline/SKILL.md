---
name: run-pipeline
description: "Use when testing or validating the full end-to-end orchestration pipeline: running the 'orchestrate' binary against a URL or fixture, checking that all stages complete, and confirming the run manifest and report are written correctly. Triggers include 'run the pipeline', 'end-to-end test', 'smoke test orchestrate', 'test full workflow', 'run orchestrate binary'."
license: MIT
compatibility: Requires yt-dlp, ffmpeg, and whisper-cli on PATH for a full run. A partial run (download only, or transcript only) is possible with --no-* flags. The SQLite database and project directories are created at IR_DATA_DIR (defaults to ~/.local/share/ingenious-reel).
---

# Run pipeline

Smoke-test the `orchestrate` binary end-to-end. Exercise the
`WorkflowExecutor`, verify that stages transition through the run manifest,
and confirm the final report is written. Use `--no-*` flags to skip stages
whose dependencies are unavailable.

## When not to use it

- Testing a single skill in isolation: use `run-downloader`,
  `run-transcriber`, `run-analyzer`, or `run-intelligence`.
- Fixing a bug in a stage: use `systematic-debugging`, not this skill.
- Benchmarking: use `stt-benchmark` for STT comparisons.

## Storage layout

Each run is organised under a named project:

```
IR_DATA_DIR/
  ingenious-reel.db
  models/
  projects/
    <project>/
      project.json
      assets/
        videos/      ← source video + .info.json (shared across runs)
        audio/       ← extracted WAV (shared across runs)
        captions/    ← subtitle files
      runs/
        <run-id>/
          manifest.json
          run.log
          frames/
          transcripts/
          report/
```

## Workflow

### 1. Check prerequisites

```bash
cargo build --release 2>&1 | tail -5
```

Build must succeed.

Check which external tools are available:

```bash
yt-dlp --version 2>/dev/null && echo "yt-dlp: ok" || echo "yt-dlp: missing"
ffmpeg -version 2>/dev/null | head -1 || echo "ffmpeg: missing"
which whisper-cli 2>/dev/null || echo "whisper-cli: missing"
```

Record what is available. Plan the run scope:

| Available | Run flags |
| --- | --- |
| yt-dlp + ffmpeg + whisper-cli | (no flags — full run) |
| yt-dlp + ffmpeg, no whisper-cli | `--no-transcribe --no-intelligence` |
| yt-dlp only | `--no-transcribe --no-analyze --no-intelligence` |
| Nothing external | Cannot run binary; unit tests only (step 3) |

### 2. Set up a temporary data directory

Override the default data directory to keep the test isolated:

```bash
export IR_DATA_DIR=output/scratchpad/pipeline-run
mkdir -p "$IR_DATA_DIR"
```

### 3. Run the full test suite (always)

```bash
cargo test -- --nocapture 2>&1 | tail -20
```

All tests must pass. If any fail, use `systematic-debugging` before
continuing.

### 4. Run the orchestrate binary

Pick a short video URL (< 2 minutes) or use a local fixture path.
Use `--project` to name the project (default: `default`).

**Full run:**
```bash
./target/release/orchestrate \
  --url "https://www.youtube.com/watch?v=<short-id>" \
  --project my-project \
  --detail low
```

**Partial run (download + analyze only, no transcription or intelligence):**
```bash
./target/release/orchestrate \
  --url "https://www.youtube.com/watch?v=<short-id>" \
  --project my-project \
  --detail low \
  --no-transcribe \
  --no-intelligence
```

**Local fixture (if yt-dlp is unavailable):**
```bash
./target/release/orchestrate \
  --url "file://$(pwd)/output/fixtures/sample.mp4" \
  --project test \
  --detail low \
  --no-transcribe \
  --no-intelligence
```

Watch the output for per-stage progress lines. The binary should exit 0
on success and print the project name and run ID.

### 5. Verify the run manifest

After the run, find the run directory and check the manifest:

```bash
PROJECT=my-project
ls "$IR_DATA_DIR/projects/$PROJECT/runs/"
RUN_ID=$(ls "$IR_DATA_DIR/projects/$PROJECT/runs/" | head -1)
cat "$IR_DATA_DIR/projects/$PROJECT/runs/$RUN_ID/manifest.json"
```

Verify:

| Field | Expected |
| --- | --- |
| `status` | `"completed"` |
| `project_id` | matches `--project` value |
| `stages` | Non-empty; each executed stage has `status: "completed"` |
| `artifacts` | At least one entry per completed stage |
| `hardware_profile` | `"low"`, `"medium"` or `"high"` |

### 6. Verify stage outputs on disk

Check that each stage's output directory is non-empty:

```bash
# Shared project assets (download stage):
ls "$IR_DATA_DIR/projects/$PROJECT/assets/videos/"
ls "$IR_DATA_DIR/projects/$PROJECT/assets/audio/"

# Run-specific outputs:
ls "$IR_DATA_DIR/projects/$PROJECT/runs/$RUN_ID/frames/"
ls "$IR_DATA_DIR/projects/$PROJECT/runs/$RUN_ID/transcripts/"
ls "$IR_DATA_DIR/projects/$PROJECT/runs/$RUN_ID/report/"
```

### 7. Test resume

Stop a run mid-way and resume it. The easiest way is to run with
`--no-analyze --no-intelligence`, then run again with `--no-transcribe`:

```bash
./target/release/orchestrate \
  --url <same-url> \
  --project my-project \
  --resume "$RUN_ID" \
  --detail low
```

Confirm that already-completed stages are skipped (`status: "skipped"` in
the manifest for the stages that were already `"completed"`).

### 8. Record the result

Write `output/scratchpad/pipeline-run.md`:

```markdown
# Pipeline run: <date>

- Project: <project>
- Run ID: <UUID>
- URL: <url>
- Detail level: low
- Stages run: download / audio / transcribe / analyze / intelligence
  (or list which were skipped with --no-*)
- Final status: completed / failed
- Stages in manifest:
  - download: completed ✓ / failed ✗
  - extract_audio: completed ✓ / skipped / failed ✗
  - transcribe: completed ✓ / skipped / failed ✗
  - analyze: completed ✓ / skipped / failed ✗
  - intelligence: completed ✓ / skipped / failed ✗
- Resume test: PASS / SKIP / FAIL
- Verdict: PASS / FAIL — <reason if failed>
```

### 9. Done criteria

- `cargo test` passes (exit 0, 0 failures).
- Orchestrate binary exits 0 for the chosen run scope.
- Manifest `status` is `"completed"` and `project_id` is set.
- Result written to `output/scratchpad/pipeline-run.md`.

Run `verify-before-done` before claiming the pipeline works.

## Red flags

- Using the production `IR_DATA_DIR` for a test run — it will mix test
  data with real runs.
- Claiming the pipeline works based on `cargo test` alone without running
  the binary.
- Not checking the manifest after the run; exit 0 does not guarantee all
  stages completed.

## Outputs

- `output/scratchpad/pipeline-run.md` (git-ignored).
- `output/scratchpad/pipeline-run/` — isolated data directory
  (git-ignored).
