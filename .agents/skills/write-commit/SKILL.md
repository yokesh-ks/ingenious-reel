---
name: write-commit
description: Use when asked to stage and commit changes. Triggers include "write a commit message", "stage and commit", "commit staged changes", "compose commit". For end-to-end branch landing (verify → review → PR), use the full workflow from AGENTS.md instead.
license: Apache-2.0
compatibility: Requires git.
---

# Write Commit

Analyse staged and unstaged changes, compose a commit message in the
project's conventional commit format, confirm with the user, then execute
the commit.

## Commit format

```
type(scope): subject
```

or, without a scope:

```
type: subject
```

Where:

- `type` — one of `feat`, `fix`, `docs`, `refactor`, `test`, `chore`
- `scope` — optional; the crate or module affected (e.g. `renderer`,
  `config`, `text-layer`, `effects`)
- `subject` — imperative mood, ≤ 72 characters total (including prefix),
  no trailing period, starts with a lowercase verb

**Examples:**

```
feat(renderer): add per-layer blend mode
fix(config): handle missing audio source path
refactor: replace scattered bool flags with RenderFlags bitflags
docs: add install steps for Linux Fedora
test(effects): add regression test for glow overflow
chore: bump ffmpeg-next to 9.1
```

**Never add** `Co-Authored-By` lines for AI assistants.

## Workflow

### 1. Inspect the working tree

```bash
git status --short
git diff --stat
git diff --cached --stat
```

Identify files already staged, files changed but not staged, and untracked
files that belong to the work. If nothing is staged, run `git add -u` to
stage all changed tracked files. Do not add untracked files automatically.

### 2. Compose the subject line

Rules:
- Begin with an imperative verb (add, fix, remove, update, rename, …)
- Describe *what* the change does, not *why*
- ≤ 72 characters total (including the `type(scope): ` prefix)
- No trailing period; starts with lowercase

### 3. Confirm

Show the message and staged file list, then wait for approval:

```
Staged files:
  <list from git diff --cached --name-only>

Commit message:
  type(scope): subject

Proceed? (yes / edit / cancel)
```

If the user asks to edit, update the subject and show again. If cancelled,
stop and report what was staged.

### 4. Check for secrets and AI attribution

```bash
git diff --cached --name-only
```

If any staged file is `.env`, `*.pem`, `*.key`, `id_rsa`, `credentials.*`
or similar, stop immediately. Do not commit.

```bash
git diff --cached | grep -iE "co-authored-by.*(claude|copilot|openai|chatgpt|gemini|anthropic|aider|bot@)|generated with"
```

If any match is found, stop and report. Do not commit.

### 5. Execute

```bash
git commit -m "type(scope): subject"
```

Do not use `--no-verify` or any flag that bypasses hooks.

### 6. Verify

```bash
git log --oneline -1
git status --short
```

Show both outputs. The first line must be the new commit in the correct
format. Do not claim success until these have run and their output is shown.

## Red flags

- Proceeding without user approval of the message.
- Adding AI `Co-Authored-By` lines or attribution phrases.
- Claiming success without showing `git log --oneline -1` output.
- Using `--no-verify`.

## Provenance

Adapted from `write-commit` in
https://github.com/obra/superpowers, Apache-2.0 License. See `LICENSE`.
Adapted for ingenious-reel: replaced `[#N]: subject` format with
conventional commits (no GitHub issue tracking requirement), kept the
staged-files confirmation step, secrets scan and AI attribution check.
