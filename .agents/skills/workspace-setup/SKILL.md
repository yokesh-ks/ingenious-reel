---
name: workspace-setup
description: "Use when about to start any change work — a new feature, bug fix or refactor — before the first edit. Triggers include 'implement X', 'fix X', 'start on X', 'create a branch', noticing you are on main with uncommitted changes you did not make."
license: MIT
compatibility: Requires git and Rust (cargo).
---

# Workspace setup

Give change work its own correctly named branch and record a clean baseline
before the first edit. Isolation keeps `main` intact; the baseline lets you
tell new failures from pre-existing ones.

**Core rule:** detect before you create. Never stash, reset or discard
changes you did not make.

## When not to use it

- Read-only work: answering questions, reviews, planning with no code edits.
- You are already on a branch you created for this work; carry on there.

## Workflow

### 1. Detect existing isolation

```bash
git branch --show-current
git status --porcelain
```

If you are already on a non-`main` branch you created for this work, skip
to step 5.

If `git status --porcelain` shows changes you did not make, propose a
worktree and ask before creating it. Never stash changes you did not make.

### 2. Fetch the base

```bash
git fetch origin main
```

If the fetch fails (offline or no remote), say so and ask whether to
continue from local `main`.

### 3. Name the branch

Format: `<type>/<slug>`

Where `type` is one of `feat`, `fix`, `docs`, `refactor`, `test`, `chore`,
and `slug` is a short kebab-case description (e.g. `feat/blend-mode`,
`fix/empty-audio-path`).

```bash
git checkout -b <type>/<slug> origin/main
```

### 4. Optional: create a worktree

If another session is using this checkout or you prefer isolation:

```bash
git worktree add .worktrees/<slug> -b <type>/<slug> origin/main
cd .worktrees/<slug>
```

`.worktrees/` is git-ignored. Never nest worktrees.

### 5. Record the baseline

Run the full validation suite from `AGENTS.md` before any edit:

```bash
cargo fmt --check
cargo build
cargo clippy --all-targets -- -D warnings
cargo test
```

Write `output/scratchpad/<branch-slug>/baseline.md`:

```markdown
# Baseline: <branch>

- Path: <absolute workspace path>
- Branch: <branch> (base origin/main at <full SHA>)
- Date: <ISO 8601>

| Command | Exit code | Result |
| --- | --- | --- |
| cargo fmt --check | <code> | <pass / failing files> |
| cargo build | <code> | <pass / errors> |
| cargo clippy --all-targets -- -D warnings | <code> | <pass / warnings> |
| cargo test | <code> | <pass / N failed> |

Pre-existing failures: <list, or "none">
```

If no test suite exists yet, write "No automated tests exist." Never write
that a suite passed when it did not run.

### 6. Report

Tell the user:

- workspace path and branch;
- base SHA (`git rev-parse origin/main`);
- baseline summary, plus any pre-existing failures;
- the baseline file path.

If baseline checks fail, ask whether to proceed or investigate first.

## Outputs

- A branch named `<type>/<slug>`.
- `output/scratchpad/<branch-slug>/baseline.md` (git-ignored).

## Common rationalisations

| Excuse | Reality |
| --- | --- |
| "I'm not in a worktree." | Run step 1 to confirm. |
| "I'll stash their changes." | The stash stack is shared and pops go wrong. |
| "No tests exist, so no baseline." | Write the file and say "No automated tests exist." |
| "Branching from here is fine." | Fetch and branch from `origin/main`. |

## Provenance

Adapted from `workspace-setup` in
https://github.com/obra/superpowers, path `skills/using-git-worktrees/`,
MIT License, Copyright (c) 2025 Jesse Vincent. See `LICENSE`. Adapted for
ingenious-reel: replaced multi-stack setup (Node, cargo fetch) with the
Rust-only suite from `AGENTS.md`, removed GitHub issue creation requirement
and project board claim, simplified branch naming and worktree conventions.
