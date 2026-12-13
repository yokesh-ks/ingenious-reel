---
name: run-intelligence
description: "Use when testing or validating the intelligence skill: generating a summary, chapter list, and Markdown/JSON report from a fixture transcript and frame set. Triggers include 'test intelligence', 'generate a report', 'check summariser', 'validate report output', 'test chapter generation'."
license: MIT
compatibility: Requires a fixture transcript (JSON) and a frame directory. No external binary or model needed — the current implementation is deterministic (no LLM).
---

# Run intelligence

Exercise `Summariser`, `ChapterGenerator`, `ReportBuilder`, and
`SearchIndex` against fixture inputs. Verify that a Markdown report and a
JSON report are written and that transcript segments are indexed for search.

## When not to use it

- Pure unit tests: run `cargo test intelligence` directly.
- Investigating a report-quality issue: that is an LLM/algorithm concern,
  not covered by this skill.

## Workflow

### 1. Check prerequisites

```bash
cargo build 2>&1 | tail -5
```

Build must succeed.

### 2. Prepare fixture inputs

You need two inputs:

**a) Transcript fixture** — `output/fixtures/transcript.json`

If it does not exist, create a minimal one:

```bash
cat > output/fixtures/transcript.json << 'EOF'
{
  "segments": [
    {"start_secs": 0.0, "end_secs": 5.0, "text": "Welcome to the video."},
    {"start_secs": 5.0, "end_secs": 15.0, "text": "In this section we cover the introduction."},
    {"start_secs": 15.0, "end_secs": 30.0, "text": "Here is the main topic explained in detail."},
    {"start_secs": 30.0, "end_secs": 45.0, "text": "Now let us look at the examples."},
    {"start_secs": 45.0, "end_secs": 60.0, "text": "Thank you for watching."}
  ],
  "language": "en",
  "output_paths": []
}
EOF
```

**b) Analysis fixture** — a minimal `AnalyzeOutput` JSON for the same video.

If frame extraction has already been run, use that output directory.
Otherwise, an empty frames list is acceptable for testing the report
structure (scene and frame counts will be zero).

### 3. Run unit tests (always)

```bash
cargo test intelligence -- --nocapture
```

All existing tests must pass. Tests cover:
- Summariser text concatenation and truncation
- Chapter generation from transcript segments
- Report Markdown structure
- FTS5 search index insert and query roundtrip

If any fail, use `systematic-debugging` before continuing.

### 4. Run the intelligence pipeline on fixture inputs

If a Rust integration test or binary entry point exists for the intelligence
pipeline, run it against the fixture inputs:

```bash
cargo test intelligence::integration -- --nocapture --ignored
```

If no integration test exists yet, note it and proceed to step 5 with
manual unit-level verification.

### 5. Verify the summary

Call `intelligence::summariser::summarise` (or confirm via its unit tests)
with the fixture transcript and a mock `AnalyzeOutput`. Verify:

- Output is non-empty.
- Begins with the header line (`Video duration:`, `Scenes:`, `Frames sampled:`).
- Body contains text from at least one transcript segment.
- Truncation with `…` works when `max_chars` is small (< total length).

### 6. Verify chapter generation

Call `intelligence::chapters::generate` with the fixture transcript.
Verify:

- At least one chapter is returned.
- Each chapter has a non-empty `title`.
- `start_secs` ≥ 0.0 for every chapter.
- Chapters are ordered by `start_secs`.

### 7. Verify the report files

For a full pipeline run, confirm that the report directory contains:

| File | Required content |
| --- | --- |
| `report.md` | Begins with `#`; contains summary and chapters sections |
| `report.json` | Valid JSON; has `summary`, `chapters`, and `metadata` keys |

```bash
head -10 output/scratchpad/<branch>/report/report.md
python3 -c "import json,sys; d=json.load(open('output/scratchpad/<branch>/report/report.json')); print(list(d.keys()))"
```

### 8. Verify FTS5 search index

If `intelligence::search` has been exercised, confirm that a query over the
indexed segments returns relevant results:

```bash
cargo test intelligence::search -- --nocapture
```

### 9. Record the result

Write `output/scratchpad/<branch>/intelligence-run.md`:

```markdown
# Intelligence run: <date>

- Fixture transcript: output/fixtures/transcript.json (<N segments>)
- cargo test intelligence: exit <code>, <N passed>
- Summary length: <chars> (truncated: yes/no)
- Chapters generated: <count>
- Report files: report.md ✓/✗  report.json ✓/✗
- FTS5 search: PASS / SKIP / FAIL
- Verdict: PASS / FAIL — <reason if failed>
```

### 10. Done criteria

- `cargo test intelligence` passes (exit 0, 0 failures).
- Summary is non-empty and contains the stats header.
- At least one chapter is produced from the fixture transcript.
- Result written to `output/scratchpad/<branch>/intelligence-run.md`.

Run `verify-before-done` before claiming the intelligence pipeline works.

## Red flags

- Treating a deterministic summary as a quality measure — it is a structural
  check only; LLM quality assessment is a separate concern.
- Not checking that the JSON report has the expected top-level keys.
- Skipping the FTS5 search test when the index was updated.

## Outputs

- `output/fixtures/transcript.json` (fixture, git-ignored).
- `output/scratchpad/<branch>/intelligence-run.md` (git-ignored).
- `output/scratchpad/<branch>/report/` with `report.md` and `report.json`
  (git-ignored).
