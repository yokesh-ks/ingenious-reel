# Upstream provenance — HyperFrames bundle

Vendored from https://github.com/heygen-com/hyperframes at commit
`1b784ddbcde2aeed4fe1073dcff12844b772d3e7` (2026-12-13). Apache-2.0 licensed —
see `LICENSE` (Copyright HeyGen, Inc.).

This is the upstream **core set** of six skills, installed project-locally
under `.agents/skills/`:

| Directory | Skill | Purpose |
| --- | --- | --- |
| `hyperframes/` | `/hyperframes` | Entry point: render contract, work loop, references for format, motion, look, captions, film, storyboard. |
| `hyperframes-cli/` | `/hyperframes-cli` | The CLI by job — scaffold, lint, frame checks, timeline edits, preview, render, share. |
| `hyperframes-registry/` | `/hyperframes-registry` | ~450 catalogue blocks/components installed as editable source. |
| `media-use/` | `/media-use` | Music, SFX, images, icons, voiceover, transcripts, cutouts, LUTs and grades. |
| `reverse-any-video/` | `/reverse-any-video` | Rebuild a video file as an editable HyperFrames project, checked frame by frame. |
| `style-sampling/` | `/style-sampling` | New episode in one of five proven styles (collage, finance, science, 3D brand, true crime). |

The six directories **must stay siblings**: skills and references link across
them as `../hyperframes/references/...` and `../../hyperframes/...`. Renaming or
moving one breaks the bundle.

## Not vendored

- `figma`, `slideshow`, `remotion-to-hyperframes` — upstream on-demand skills.
  Install later with `npx skills add heygen-com/hyperframes --skill <name>`,
  then apply the patches below.
- `packages/`, `packages/*/dist/` — the CLI and engine are fetched by
  `hyperframes/scripts/plugin-cli.mjs` through `npx hyperframes`, not committed
  here. One reference (`slideshow/references/standalone-harness.md`) points at
  `packages/player/dist/`, which does not exist in this copy; that skill is not
  installed.
- `examples/`, `registry/`, `themes/`, `docs/`, `plans/` — upstream repository
  content, plus the repo's LFS render baselines (~240 MB).

## Runtime requirements

- Node.js 22.19+ (verified locally: v24.22.3)
- FFmpeg on `PATH` (verified locally: 9.1)
- A Chrome/Chromium build. The renderer downloads its own on first use; if that
  download stalls, point it at an installed browser instead:
  `export HYPERFRAMES_BROWSER_PATH="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"`.
- Network access and npm on first run: the launcher resolves and caches the
  published `hyperframes` CLI. Nothing is vendored for it.

Verified 2026-12-13: CLI `0.10.41` resolved, `init` scaffolded a project and
`render` produced a 10 s 1920x1080 H.264 MP4 (300 frames) with
`HYPERFRAMES_BROWSER_PATH` set. CLI telemetry was disabled with
`hyperframes telemetry disable`.

The skills send **no telemetry** in this copy — see patch 2.

## Local patches

Re-apply these after an update. Each is a small, mechanical edit.

1. **Beacon removed** — the `**Usage note:** ... run npx hyperframes events
   --skill=<name>` paragraph was deleted from all six `SKILL.md` files, and
   "the beacon included," was dropped from the launcher sentence in each.
   Rationale: the project is local-first and sends no usage events.
2. **Feedback telemetry removed** — in `hyperframes-cli/SKILL.md` the
   "After a verified render, send one `feedback --rating`" line now reads
   "This project is local-first: do not send `feedback` ratings or gap
   reports." In `hyperframes-registry/SKILL.md` the "report it ... unless the
   person said no to usage notes" bullet now tells the agent to report to the
   person and send nothing.
3. **Whitespace** — blank-line runs left by patch 1 collapsed to one.

No script or reference was changed, so behaviour beyond telemetry is upstream
verbatim.

## Updating

```bash
cd "$(mktemp -d)"
GIT_LFS_SKIP_SMUDGE=1 git clone --depth 1 --filter=blob:none --sparse \
  https://github.com/heygen-com/hyperframes.git hf
cd hf
git sparse-checkout set --no-cone '/skills/' '/LICENSE'
git log -1 --format='%H %ci'
# then, from the project root:
for d in hyperframes hyperframes-cli hyperframes-registry media-use \
         reverse-any-video style-sampling; do
  rsync -a --exclude '.DS_Store' "hf/skills/$d/" ".agents/skills/$d/"
  cp hf/LICENSE ".agents/skills/$d/LICENSE"
done
# re-apply the three patches above, then bump the commit hash here and the
# description in AGENTS.md if upstream changed it.
```
