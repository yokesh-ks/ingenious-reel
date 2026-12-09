---
name: change-review
description: Use when a change is ready for review before merging to main (request mode); or when review feedback has arrived and must be evaluated and acted on (receive mode). Triggers include "review this change", "get a review", "I got feedback", "respond to review", "push back on a comment".
license: MIT
compatibility: Requires git and the GitHub CLI (gh) for PR thread replies.
---

# Change review

Two-sided review skill: **Request** gets an independent review from a fresh
reviewer subagent (or a human); **Receive** evaluates incoming feedback
rigorously before touching a single line.

---

## Request mode

### When review is required

- Before any PR to `main`.

### When review is optional

- When stuck on a correctness or design question.
- Before a risky refactor (e.g. changes to the ffmpeg encoding pipeline).

### Precondition

`verify-before-done` must have passed before requesting review. Do not
spend a review on code that does not pass its own checks.

### Workflow

#### 1. Collect context

Gather:

- A one-paragraph description of what was built and why.
- The acceptance criteria or task description.
- `BASE_SHA`: `git merge-base origin/main HEAD`
- `HEAD_SHA`: `git rev-parse HEAD`
- The diff: `git diff $BASE_SHA $HEAD_SHA`

#### 2. Dispatch the reviewer

Spawn a reviewer subagent with a clean context (no shared session history).
Brief it with:

```
You are reviewing a change to ingenious-reel, a Rust CLI tool that
composites animated video reels from JSON scene descriptions.

Description: {DESCRIPTION}

Requirements: {REQUIREMENTS}

Review the diff from {BASE_SHA} to {HEAD_SHA}.

Check in this order:
1. Correctness: does the code do what it claims? Are there panics, out-of-
   bounds accesses, integer overflows, or misuse of unsafe?
2. Architecture: does the change fit the existing module structure
   (src/layers/, src/effects/, src/bin/)? Does it add an unnecessary
   dependency (Principle IV)?
3. API design: is the public API of the library crate (`src/lib.rs`) sound?
4. Tests: is there a regression test for any bug fix?
5. Simplicity: is there dead code, a premature abstraction or a dependency
   that could be removed?

For each finding: severity (Critical / Important / Minor), file:line,
and a one-sentence description. End with READY or BLOCKED.
```

If you cannot spawn a subagent, ask a human reviewer to use the same brief.
The reviewer must not share your session history.

#### 3. Act on findings

| Severity | Action |
| --- | --- |
| **Critical** | Fix immediately. Rerun `verify-before-done`. |
| **Important** | Fix before the PR. Rerun `verify-before-done`. |
| **Minor** | Note; do not block the PR. |

Never dismiss a Critical or Important finding without fixing it or recording
a principled rebuttal.

#### 4. Human approval

The maintainer's PR approval is the final gate (Principle III). The
subagent review supplements it and never replaces it.

---

## Receive mode

### Workflow

**READ → UNDERSTAND → VERIFY → EVALUATE → RESPOND → IMPLEMENT**

Read all the feedback before acting on any of it.

#### 1. Read

Read every comment before touching any code.

#### 2. Understand

Restate each item as a technical requirement in your own words. If any item
is unclear, ask about **all** unclear items before implementing any of them.

#### 3. Verify

Check each claimed problem against the actual code.

- Does the file and line exist?
- Does the code behave the way the reviewer claims?
- Does the reviewer have full context (the calling code, the tests)?

If you cannot verify a claim, say so: "I cannot reproduce this at
`<file>:<line>`."

#### 4. Evaluate

For each item, ask:

- Is this technically correct for this codebase?
- Does it conflict with a Principle in `AGENTS.md`? (cite it)
- Is it YAGNI? (grep for usage before accepting a suggestion to add or
  preserve a feature)

#### 5. Respond

Give a technical acknowledgement or a reasoned pushback. Never use
performative phrases:

**Forbidden:** "You're absolutely right!", "Great point!", "Excellent
suggestion!"

**Instead:**

- Agreement: state what the fix will be, or just make the change.
- Pushback: cite the specific code, test or Principle that shows the
  reviewer is wrong.

#### 6. Implement

One item at a time. After each fix, rerun `verify-before-done` before
moving to the next item.

#### 7. Reply on GitHub (if applicable)

```bash
gh api repos/{owner}/{repo}/pulls/{n}/comments/{comment_id}/replies \
  -f body="Fixed in <SHA>: <one sentence describing what changed>"
```

Reply in the thread, not as a new top-level PR comment.

---

## Red flags

Stop if you notice any of these:

- About to request review when `verify-before-done` has not passed.
- About to implement feedback without reading all of it.
- About to write "You're absolutely right!" or any equivalent.
- About to change code based on a reviewer claim you have not verified.
- About to mark an item done without running `verify-before-done`.

## Outputs

- A review report from the subagent (request mode): findings with severities
  and file:line citations.
- Fixes committed and `verify-before-done` passed after each one.
- Nothing is written to the repository by this skill itself.

## Provenance

Adapted from two skills in https://github.com/obra/superpowers, paths
`skills/requesting-code-review/` and `skills/receiving-code-review/`,
MIT License, Copyright (c) 2025 Jesse Vincent. See `LICENSE`. Adapted for
ingenious-reel: replaced PRD/ADR/story context with Rust-specific correctness
categories, removed GitHub project board and issue-closing logic, simplified
reviewer brief for a CLI Rust tool.
