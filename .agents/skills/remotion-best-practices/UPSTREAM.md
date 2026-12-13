# Upstream provenance — Remotion bundle

Vendored from https://github.com/remotion-dev/skills at commit
`95b307d6c8b2de01548b5c8f8a1e396c18c83bbd` (2026-12-07, skill version
`4.0.549`).

The upstream repository ships **no `LICENSE` file**, so no licence text could be
copied here. Remotion itself is licensed separately — see
https://www.remotion.dev/license and the `remotion-license` skill before
shipping anything built with it.

This is the full upstream `skills/` set, installed project-locally under
`.agents/skills/`:

| Directory | Skill | Purpose |
| --- | --- | --- |
| `remotion-best-practices/` | `/remotion-best-practices` | Router: start here when unsure which skill applies. |
| `remotion-create/` | `/remotion-create` | Scaffold a project and composition, then design the video. |
| `remotion-markup/` | `/remotion-markup` | React markup, animation, media, effects, fonts, timing. |
| `remotion-studio/` | `/remotion-studio` | Open the preview and steer changes. |
| `remotion-render/` | `/remotion-render` | Render video, stills, or an OpenTimelineIO timeline. |
| `remotion-captions/` | `/remotion-captions` | Transcribe, import and animate captions. |
| `remotion-maps/` | `/remotion-maps` | Static maps, animated routes, Mapbox/MapLibre/MapTiler, Cesium flyovers. |
| `remotion-elements/` | `/remotion-elements` | Install ready-made Elements components. |
| `remotion-interactivity/` | `/remotion-interactivity` | Keep markup editable in Studio. |
| `remotion-multimedia/` | `/remotion-multimedia` | Mediabunny metadata, trimming, cropping. |
| `remotion-saas/` | `/remotion-saas` | Remotion-powered apps: Player, Lambda, Express, Cloudflare. |
| `remotion-docs/` | `/remotion-docs` | Look up current Remotion documentation. |
| `remotion-license/` | `/remotion-license` | Licensing questions, terms, checkout, team management. |
| `remotion-upgrade/` | `/remotion-upgrade` | Upgrade Remotion packages and the skills themselves. |

The fourteen directories **must stay siblings**: references link across them by
skill name, and some files use relative paths such as
`../../remotion-interactivity/REFERENCE.md`. Renaming or moving one breaks the
bundle.

Upstream also duplicates all thirteen reference skills inside
`remotion-best-practices/` (e.g. `remotion-best-practices/remotion-markup/`)
so that router resolves `../remotion-*` links correctly. That duplication is
upstream's own layout — keep it rather than "cleaning it up".

## Not vendored

- `README.md`, `package.json`, `tsconfig.json`, `scripts/` — upstream's own
  docs and build scripts for publishing the skills; they are not part of any
  skill.
- The Remotion CLI, packages and Studio are fetched by `npx` at use time.
  Nothing is committed here.

## Runtime requirements

- Node.js 22+ and npm. Verified locally: Node v24.22.3, npm 11.19.1.
- Network access on first use: `npx create-video@latest` and
  `npx remotion ...` download packages, and Remotion downloads its own Chrome
  Headless Shell for rendering unless one is already cached.
- A Remotion project must exist before anything renders; the skills carry
  guidance only. Scaffold with `/remotion-create`, which puts the project in a
  subfolder when the current folder is not empty.

No verification render was run when these skills were vendored — there was no
Remotion project in this repository to render.

## Local patches

None. The skills were copied verbatim apart from stripping `.DS_Store`.

They contain no usage beacons or feedback calls. Remotion's own CLI telemetry
is controlled by `npx remotion telemetry disable`, and `remotion-render`
already advises `--is-production=false` for test renders.

## Updating

```bash
cd "$(mktemp -d)"
git clone --depth 1 https://github.com/remotion-dev/skills.git rs
git -C rs log -1 --format='%H %ci'
# then, from the project root, for each of the fourteen skill directories:
for d in remotion-best-practices remotion-captions remotion-create \
         remotion-docs remotion-elements remotion-interactivity \
         remotion-license remotion-maps remotion-markup remotion-multimedia \
         remotion-render remotion-saas remotion-studio remotion-upgrade; do
  rsync -a --delete --exclude '.DS_Store' "rs/skills/$d/" ".agents/skills/$d/"
done
```

Then bump the commit hash and version above, and update the section in
`AGENTS.md` if upstream changed a skill's purpose.
