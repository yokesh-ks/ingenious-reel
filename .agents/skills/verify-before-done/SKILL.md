---
name: verify-before-done
description: Use when about to say work is done, fixed, passing, working, complete or ready; before committing, pushing, or opening a PR; when writing a completion claim or status line; when a subagent reports success; or when someone says "it passed earlier", "skip that check" or "it was already failing".
license: MIT
compatibility: Requires git and Rust (cargo).

---

# Verify before done

No claim that work is done, fixed or passing without fresh command output
that proves it. When it cannot be proved, say exactly what is and is not
known.

**Core rule:** if you have not run the proving command after your last edit,
in this turn, you cannot claim it passes.

## The gate

```
1. IDENTIFY  the command that proves the claim
2. RUN       the full command, fresh, after the last edit
3. READ      the full output: exit code, failure and warning counts
4. VERIFY    the output confirms the claim, against the baseline
5. CLAIM     only then, with the evidence; otherwise state the real status
```

Skipping a step is not a shortcut; it turns the claim into a guess.

## When not to use it

- Answering a question that makes no claim about the state of work.
- Interim progress notes that clearly say the work is unfinished.

## Workflow

### 1. Notice the trigger

Stop before any of these: saying done, fixed, passing, works, complete or
ready; committing or opening a PR; writing a "tests pass" or "build
succeeds" line.

### 2. Pick the proving command

Take it from `AGENTS.md` → **Development and validation**, never from memory
or a guess.

| Change | Proving command |
| --- | --- |
| Any Rust source change | `cargo build && cargo clippy --all-targets -- -D warnings && cargo test` |
| Format-only or docs change | `cargo fmt --check` |
| New or edited skill | Manual review against `AGENTS.md` skill registration |
| `Cargo.toml` dependency change | `cargo build` (and confirm `Cargo.lock` updated) |
| Script change (`scripts/`) | Manual review; run the script on a local test |

**Full suite** (run before any completion claim):
```bash
cargo fmt --check && cargo build && cargo clippy --all-targets -- -D warnings && cargo test
```

**No check exists:** say so in those words ("No automated check exists for
this change") and list what you did check by hand. Never write "verified"
or "tests pass" when nothing ran.

### 3. Run it fresh and in full

- Run after your last edit. Output from before the edit is history, not evidence.
- Run on every target you changed, not a sample.
- If you scope a run down on purpose, the report must say what was left out.

### 4. Read the whole result

Read the exit code, error counts and every failure line. `cargo clippy`
stops at first error per file; say so.

### 5. Compare with the baseline

Read `output/scratchpad/<branch>/baseline.md`, written by `workspace-setup`
before the first edit.

| Now | At baseline | Verdict |
| --- | --- | --- |
| Fails | Passed | **New failure** (regression). |
| Fails differently | Failed | **New failure.** |
| Fails identically | Failed | Pre-existing. Report it as such. |
| Not run | Failed | **Unknown.** Never call it pre-existing without running now. |

No baseline file: say "No baseline was recorded; new and pre-existing
failures cannot be told apart" and treat every failure as possibly new.

### 6. Report

```
Verification
- <command> → exit <code>, <counts or key line>
- Baseline: <new failures / pre-existing / no baseline>
- Not verified: <what and why, or "nothing">
```

### 7. When verification fails

Report the real status. Fix and rerun from step 3, or hand it back saying
what fails. Never soften the result ("mostly works", "minor issue").

## Claims and the evidence they need

| Claim | Needs | Not enough |
| --- | --- | --- |
| Build succeeds | `cargo build` exit 0 after last edit | Clippy passing, looks fine |
| Tests pass | `cargo test` exit 0, 0 failures | An earlier run |
| Clippy clean | `cargo clippy` 0 errors, 0 warnings | Build passing |
| Format correct | `cargo fmt --check` exit 0 | Looks formatted |
| Bug fixed | Original symptom reproduced, now gone | Code changed, assumed fixed |
| No regressions | Full suite run and compared with baseline | Partial run |

## Common rationalisations

| Excuse | Reality |
| --- | --- |
| "It passed earlier." | Earlier is before the edit. Rerun it. |
| "It was already failing." | Run it. It may now fail for a new reason. |
| "It's a one-line change." | One line can break a type. Run it. |
| "I'm confident." | Confidence is not output. |

## Red flags

Stop and go back to step 2 if you notice any of these in your draft:

- "should", "probably", "looks good" next to a claim about the work state;
- "Done!" before any command ran this turn;
- "pre-existing" for something you did not run now;
- about to commit with no command output in this turn.

## Outputs

The Verification block (step 6) in chat and PR bodies. Nothing is written
to the repository.

## Provenance

Adapted from `verify-before-done` in
https://github.com/obra/superpowers, path
`skills/verification-before-completion/`, MIT License, Copyright (c) 2025
Jesse Vincent. See `LICENSE`. Adapted for ingenious-reel: replaced
multi-stack proving commands with the Rust-only suite from `AGENTS.md`,
removed the Node/Python prerequisites and the SOP/skills check rows, kept
the core gate, baseline comparison and evidence tables.
