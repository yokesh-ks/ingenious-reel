# Upstream provenance — Motion skills bundle (iArt)

Vendored from the iart-ai motion-skills family. MIT licensed — see `LICENSE`
(Copyright (c) 2026 iart.ai). The four source repos ship an identical licence
file (verified by checksum).

| Source repo | Commit | Date |
| --- | --- | --- |
| https://github.com/iart-ai/motion-skills (`plugin.json` v2.0.0, core set) | `eaa73411fc299ef205c89ada88f0d74f018378d1` | 2026-12-13 |
| https://github.com/iart-ai/tiktok-video-skills | `51e1a78c4b9dd268fd2415e83a6db6d1892807e5` | 2026-12-13 |
| https://github.com/iart-ai/data-animation-skills | `49b0d47ab08621292daaf61ef4074f8532b5535f` | 2026-12-13 |

`motion-skills/skills/` is itself synced daily from the pack repos, so it is
the freshest copy. Where a skill exists in both the core set and a pack, the
**core copy** was vendored — the pack copies were older and lacked the shared
`scripts/` verify toolkit. The b-roll pack (`iart-ai/b-roll-skills`) contains
only `talking-head-b-roll`, which is already in the core set, so it contributed
nothing new.

The fourteen skills are installed as flat siblings under `.agents/skills/`
(each has its own `SKILL.md`; no folder nests another skill). This folder
(`.agents/skills/motion-skills/`) holds only provenance and the licence — it has
no `SKILL.md` and is deliberately **not** symlinked into `.claude/skills/`.

| Directory | Pack | Purpose |
| --- | --- | --- |
| `explainer-video/` | core | Script → storyboard → narrated 30–90s explainer. |
| `repo-launch-video/` | core | 15–30s launch video built only from facts in the repo. |
| `chart-animation/` | core | CSV/numbers → animated chart, exact on every frame. |
| `animated-infographic/` | core | Designed stat cards, counters, sequenced reveals. |
| `talking-head-b-roll/` | core | B-roll graphics over a talking head, timed to the words. |
| `remotion-video/` | core | React/Remotion compositions rendered to MP4. |
| `javascript-animation/` | core | Every frame drawn on a canvas in JS, with code-made music. |
| `lower-thirds/` | core | Transparent lower thirds / stream overlays (WebM alpha, ProRes 4444). |
| `motion-art-direction/` | core | Motion language, pacing and consistency for a whole piece. |
| `animation-principles/` | core | Easing and timing so motion feels natural. |
| `caption-animation/` | tiktok | Word-timed animated captions, 9:16 safe areas, burn-in or sidecar. |
| `countdown-video/` | tiktok | Frame-accurate countdown timers with digit flip/roll. |
| `short-form-video/` | tiktok | Hook → retention → loop grammar for Reels/TikTok/Shorts. |
| `presentation-video/` | data | Deck rebuilt as motion graphics, slides synced to narration. |

## Not vendored

- `tiktok-video-skills/skills/lower-thirds` — a slimmer variant of the same
  skill name. The core copy (from `iart-ai/lower-thirds-skills`) is the fuller
  one, with `scripts/render.mjs`, `templates/` and `references/delivery.md`.
  Vendoring both would collide on one directory name; follow upstream's own
  resolution and keep the richer copy.
- `packages/iart-local` (the `npx iart-motion` local studio), `tools/`,
  `.claude-plugin/`, `media/`, `iart-showcase.gif` — repo infrastructure and
  marketing, not skills.
- The other 16 packs listed in the upstream README (ads, maps, Manim, WebGL,
  kinetic type, …). Add one later with `npx skills add iart-ai/<pack>` and
  register it here and in `AGENTS.md`.

## Local adaptations

- Per-skill `README.md` files were removed. They are repo-facing pages with
  `../../` links back to the pack repos, which break once vendored. `SKILL.md`
  is the operative document.
- The licence is kept once in this bundle folder rather than copied into all
  fourteen skill directories.

## Local patches

- `talking-head-b-roll/scripts/transcribe.mjs` — optional chaining on
  `words[0]` / `words.at(-1)` in the pause-warping block. Upstream reads those
  unconditionally, so audio with no speech (music only, or silent) crashes with
  `TypeError: Cannot read properties of undefined (reading 'start')` before its
  own `no speech found in the recording` guard can run. With the patch the guard
  fires and the script exits 1 with that message. Worth reporting upstream.

## Runtime requirements

- Node.js 18+ for the `scripts/*.mjs` renderers (verified locally: v24.22.3).
- FFmpeg + ffprobe on `PATH` (verified locally: 9.1) for `probe-mp4.sh`,
  `contact-sheet.sh` and the renderers.
- `playwright-core` installed in the working folder
  (`npm i playwright-core`) plus Chrome, or `npx playwright install chromium`
  once. The renderers resolve Playwright from the working folder and fail with
  that instruction when it is missing.
- `seek-shot.sh` also needs `npx` + Playwright Chromium.
- Transcription (`talking-head-b-roll`, `caption-animation`): local
  `whisper-cli` (verified locally: on `PATH`) or `ELEVENLABS_API_KEY`. Neither
  key is required for the drawing/rendering path. The script searches
  `~/.cache/whisper`, `~/.cache/whisper.cpp` and Homebrew's share dirs for a
  `ggml-*.bin` model. This project keeps its models under `IR_DATA_DIR/models`,
  so set `WHISPER_MODEL` explicitly when running from here, for example
  `export WHISPER_MODEL="$HOME/Library/Application Support/ingenious-reel/models/ggml-base.bin"`,
  or symlink the model into `~/.cache/whisper/`.
- Manim and Remotion are only *referenced* by some skills; install them per
  project if a job needs them.

## Verification performed

- All 14 `SKILL.md` front-matter blocks parse (name + description present).
- `node --check` passes for every vendored `.mjs`; `bash -n` for every
  `.sh`; `python3 -m py_compile` for the one `.py`.
- Symlinks under `.claude/skills/` resolve to the vendored directories.
- Frame pipeline smoke test: `javascript-animation/scripts/render.mjs` rendered
  the starter template to a 180-frame 1920×1080 H.264 MP4 at 30 fps (6.00 s),
  and `chart-animation/scripts/probe-mp4.sh` reported the spec OK.
- Transcription smoke test: a 5.4 s synthetic speech clip produced 17
  word-timed entries and one line in `transcript.json`; the music-only fixture
  now exits 1 with `no speech found in the recording` (see Local patches).
