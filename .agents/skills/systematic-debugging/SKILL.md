---
name: systematic-debugging
description: Use when a bug, build failure, panic, test failure, performance regression or unexpected output needs fixing and the root cause is not yet known. Triggers include "debug this", "diagnose", "why is this failing", "it's broken", "it panicked", a stack trace or error pasted with no explanation, and a second fix attempt after the first did not work.
license: MIT
compatibility: Requires git and Rust (cargo).
---

# Systematic debugging

Find the root cause before changing code. A fix without a reproduction and
a confirmed cause is a guess: it may hide the symptom, move the bug or
break a sibling caller.

The core of the method is a feedback loop: one command that goes red on this
bug and green once it is fixed. With a tight loop the cause is found by
mechanical steps. Without one, reading code only produces theories.

## When not to use it

- The cause is already known and stated (a typo, a missing import in the
  error message): fix it, then run `verify-before-done`.
- New behaviour, not broken behaviour: spec it and implement it.

## Workflow

### 1. Read the evidence

Read the whole error, stack trace and panic output — not just the first
line. Note file paths, line numbers, error codes and the exact command that
failed. Check what changed recently:

```bash
git log --oneline -15
git diff origin/main...HEAD --stat
```

Look for new dependencies in `Cargo.toml`, config changes in `config.json`,
and changes to the affected source files.

### 2. Build a feedback loop

Spend most of the effort here. Try, roughly in this order:

1. A failing unit test at the seam that reaches the bug:
   `cargo test <test_name>` or `cargo test -p ingenious_reel <name>`.
2. A CLI call with a fixture `config.json` that reproduces the wrong output,
   compared with known-good output: `diff expected.mp4 actual.mp4` or frame
   diff via `compare`.
3. A minimal reproduction: the smallest `config.json` that triggers the bug.
4. `cargo test -- --nocapture` to see `println!`/`eprintln!` output during a
   test run.
5. `git bisect run <script>` when the bug appeared between two known commits.

Then tighten it: make it faster (narrow the test scope), sharper (assert the
exact symptom, not "did not crash") and deterministic (pin seeds, isolate
the file system).

**Done when** you can name one command, have already run it and shown its
output, and it is red on the user's exact symptom and gives the same verdict
each run.

If no loop can be built, stop and say so. List what you tried and ask for
access to a reproducing config file, a captured frame, or permission to add
temporary instrumentation.

### 3. Reproduce and minimise

Run the loop and confirm it fails the way the user described. Then cut
inputs, config, and processing steps one at a time, rerunning after each
cut, until every remaining part is needed for the failure.

Compare with working code too. Find a similar path in the codebase that
works and list every difference between it and the broken path, however
small.

### 4. Hypothesise

Write 3 to 5 ranked hypotheses before testing any. Each must make a
prediction: "If X is the cause, changing Y makes the bug disappear."
A hypothesis with no prediction is a hunch; sharpen it or drop it.

Show the ranked list. The user often knows which one a recent change points
to.

### 5. Instrument

Each probe tests one prediction and changes one variable. Prefer targeted
`eprintln!` or a `dbg!()` call at the boundary between components. Tag every
temporary log with a unique prefix, for example `[DEBUG-a4f2]`, so cleanup
is one `grep`.

For performance regressions, measure a baseline first (`cargo build --release`,
time the binary with a standard config) then bisect; logs rarely find a
slowdown.

### 6. Fix with a regression test

1. Turn the minimised reproduction into a failing `#[test]` that exercises
   the real call pattern. If no such seam exists, say so: that is itself a
   finding about the architecture.
2. Watch it fail for the right reason.
3. Make one change that addresses the cause. No unrelated clean-up in the
   same change.
4. Watch the test pass, then rerun the original loop from step 2.

### 7. Stop after three failed fixes

If a fix does not work, go back to step 4 with what you learned. Count the
attempts. After three, stop. Repeated failures that each surface a new
problem point to a design problem, not a missing patch. Tell the user what
you tried and what each attempt showed.

### 8. Clean up and report

- The original loop is green.
- The regression test passes, or the missing seam is documented.
- `grep -rn "DEBUG-a4f2"` (your prefix) finds nothing in `src/`.
- Throwaway configs and harnesses are deleted or moved to
  `output/scratchpad/`.
- The confirmed hypothesis goes in the commit body.

Run `verify-before-done` before saying the bug is fixed.

## Red flags

Stop if you catch yourself:

- editing code before a red-capable command exists;
- saying "let me just try" or "it's probably X";
- making several changes and then running the tests once;
- skipping the regression test because the fix "obviously works";
- trying a fourth fix after three failed ones.

| Excuse | Reality |
| --- | --- |
| "It's a simple bug." | Simple bugs have causes too; the loop is quick for them. |
| "No time for process." | Guess-and-check takes longer than finding the cause once. |
| "I'll write the test after." | A fix with no failing test first may not fix the reported bug. |
| "One more attempt." | After three, the problem is the design, not the patch. |

## Outputs

- A `#[test]` or `#[cfg(test)]` regression test next to the code it covers.
- Optional notes in `output/scratchpad/<branch-slug>/debug-<slug>.md`
  (git-ignored).

## Provenance

Adapted from two MIT-licensed skills; see `LICENSE` for both texts.

- `systematic-debugging` in https://github.com/obra/superpowers, path
  `skills/systematic-debugging/`, MIT License, Copyright (c) 2025 Jesse
  Vincent.
- `diagnosing-bugs` in https://github.com/mattpocock/skills, path
  `skills/engineering/diagnosing-bugs/`, MIT License, Copyright (c) 2026
  Matt Pocock.

Adapted for ingenious-reel: replaced web-stack debugging steps (curl, Vitest,
Playwright) with Rust-specific ones (`cargo test`, `dbg!`, `git bisect`,
`compare` binary), wired the regression test output to `#[cfg(test)]`
modules, removed references to Ingenious product features.
