---
name: run-analyzer
description: "Use when testing or validating the video analysis skill: frame extraction at all four detail levels, scene detection, perceptual dedup, and frame manager output. Triggers include 'test the analyzer', 'extract frames', 'check scene detection', 'validate frame extraction', 'test analysis pipeline'."
license: MIT
compatibility: Requires ffmpeg on PATH. A local video fixture is needed for integration; unit tests run without it.
---

# Run analyzer

Exercise the frame extraction, scene detection, deduplication, and sampling
modules against a local fixture video. Verify that all four detail levels
produce the expected frame counts and that scene boundaries are detected.

## When not to use it

- Pure unit tests: run `cargo test analysis` directly.
- Fixing a bug in a specific analysis module: use `systematic-debugging`.

## Workflow

### 1. Check prerequisites

```bash
cargo build 2>&1 | tail -5
ffmpeg -version 2>&1 | head -1
```

Both must succeed. ffmpeg is required for frame extraction and scene
detection.

### 2. Confirm the fixture video

Use `output/fixtures/sample.mp4` if it exists. If not, use the
`fixture-setup` skill to create it, or run the unit-tests-only path
(step 3) and skip steps 4–6.

Check the video's duration:

```bash
ffprobe -v quiet -print_format json -show_format output/fixtures/sample.mp4 \
  | python3 -c "import sys,json; print(json.load(sys.stdin)['format']['duration'])"
```

Note the duration in seconds — you will use it to verify frame counts.

### 3. Run unit tests (always)

```bash
cargo test analysis -- --nocapture
```

All existing tests must pass. Tests cover:
- Sampler interval ordering across detail levels
- Frame count and timestamp generation
- Dedup hash correctness
- Scene detection graceful failure on missing video

If any fail, use `systematic-debugging` before continuing.

### 4. Extract frames at all four detail levels

Create a temporary output directory and run extraction at each level:

```bash
mkdir -p output/scratchpad/<branch>/frames/{minimal,low,standard,high}
```

For each level, invoke `media::frames::extract` or run the analysis binary
if one exists. If there is no CLI entry point for standalone frame
extraction yet, write a one-off `cargo test` or use `cargo run` with a
test harness, or note the gap and proceed with the unit tests only.

Expected frame counts for a 60-second video:

| Level | Interval | Expected frames |
| --- | --- | --- |
| Minimal | 30 s | ~2 |
| Low | 10 s | ~6 |
| Standard | 5 s | ~12 |
| High | 2 s | ~30 |

For a longer video, use `analysis::sampler::frame_count` to compute the
expected count at each level.

Confirm each output directory is non-empty and contains `.jpg` files:

```bash
ls output/scratchpad/<branch>/frames/minimal/ | wc -l
ls output/scratchpad/<branch>/frames/standard/ | wc -l
```

### 5. Verify scene boundaries

Inspect `scene_boundaries_secs` from the returned `AnalyzeOutput`. For the
fixture video, at least one boundary should be detected if the video has
any cuts. A video with no cuts is expected to return an empty list.

```bash
# Check scene detection output directly via ffmpeg (reference run)
ffmpeg -y -i output/fixtures/sample.mp4 \
  -vf "select='gt(scene,0.4)',showinfo" -f null - 2>&1 | grep pts_time
```

Compare the timestamps against what `frames::detect_scenes` would produce.

### 6. Verify deduplication

Confirm that `deduplicated_frames` ≤ `total_frames_extracted` in the
`AnalyzeOutput`. For a video with mostly static content, dedup should
reduce the count noticeably.

### 7. Check frame manager output

Confirm that the `FrameRef` list contains:
- `path`: pointing to an existing `.jpg` file
- `timestamp_secs`: ≥ 0.0
- `is_scene_boundary`: at least one `true` entry if scene detection found
  boundaries

### 8. Record the result

Write `output/scratchpad/<branch>/analyzer-run.md`:

```markdown
# Analyzer run: <date>

- ffmpeg: found at <path>
- Fixture: output/fixtures/sample.mp4 (<duration>s)
- cargo test analysis: exit <code>, <N passed>
- Frame counts (fixture duration <D>s):
  - Minimal: <actual> / expected ~<expected>
  - Low:     <actual> / expected ~<expected>
  - Standard: <actual> / expected ~<expected>
  - High:    <actual> / expected ~<expected>
- Scene boundaries detected: <count>
- Dedup: <total> → <deduped> frames
- Verdict: PASS / FAIL — <reason if failed>
```

### 9. Done criteria

- `cargo test analysis` passes (exit 0, 0 failures).
- If fixture is available: frame counts match expected ranges for all four
  levels.
- Result written to `output/scratchpad/<branch>/analyzer-run.md`.

Run `verify-before-done` before claiming the analyzer works.

## Red flags

- Claiming frame extraction works without checking file counts in the
  output directory.
- Not testing all four detail levels — the intervals and budgets differ.
- Treating an empty `scene_boundaries_secs` as a bug when the fixture has
  no cuts.

## Outputs

- `output/scratchpad/<branch>/analyzer-run.md` (git-ignored).
- Frame directories under `output/scratchpad/<branch>/frames/` (git-ignored).
