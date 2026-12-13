# Upstream provenance — claude-shorts

Vendored from https://github.com/AgriciDaniel/claude-shorts at commit
`a369fad9d84287edbb8fa3ab515f268e770f683b` (2026-04-10). MIT licensed — see
`LICENSE` (Copyright (c) 2026 Daniel Agrici).

The skill is named `shorts` (front matter in `SKILL.md`); the directory is
`claude-shorts` to match the upstream project.

## Not vendored

- `.github/`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `SECURITY.md`,
  `CLAUDE.md` — repository housekeeping, not skill content.
- `install.sh`, `uninstall.sh`, `uninstall.ps1` — they install into
  `~/.claude/skills/`; this copy is installed project-locally instead.
- `.claude-plugin/` — plugin marketplace manifest, unused here.

## Local patches

Documents the changes made to upstream files so an update can re-apply them.

1. `SKILL.md` — pre-flight root lookup now checks the project-local path
   (`.agents/skills/claude-shorts` and `$CLAUDE_PROJECT_DIR`) first, plus a
   `SHORTS_ROOT_OVERRIDE` escape hatch.
2. `SKILL.md` — added `SHORTS_PY` interpreter resolution (first venv with
   `faster_whisper`: `~/.shorts-skill`, `~/.video-skill`, `~/.venvs/media`).
   All pipeline steps call `"$SHORTS_PY"` instead of bare `python3`, so the
   venv no longer needs activating.
3. `scripts/preflight.sh` — venv lookup matches the same order, honours
   `SHORTS_VENV`, and warns when `mediapipe` / `opencv-python` are missing.
4. `setup.sh` — resolves a Python 3.10+ interpreter (system `python3` on
   macOS is 3.9) and honours `SHORTS_PYTHON` / `SHORTS_VENV`.
5. `remotion/render.mjs` — passes `publicDir` explicitly so caption fonts in
   `remotion/public/fonts/` resolve when the script is run from the repo root
   (the default is relative to the current working directory).
6. `scripts/export.sh`, `scripts/validate.sh` — replaced `paste -sd ','` (BSD
   `paste` needs a `-` file argument and printed usage) with a `tr`/`sed` join,
   and replaced `bc` size arithmetic (macOS prints `.9`, which is invalid JSON)
   with `awk`, so the summary JSON is portable and parseable. Also guards the
   empty-results array under `set -u`.

## Updating

```bash
git clone --depth 1 https://github.com/AgriciDaniel/claude-shorts.git /tmp/claude-shorts
rsync -a --exclude '{.git,.github,.claude-plugin,node_modules,.remotion,__pycache__}' \
      /tmp/claude-shorts/ .agents/skills/claude-shorts/
# then re-apply the patches above and bump the commit hash here
```
