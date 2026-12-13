# Ingenious Reel — Agent Guidance

## Project overview

Ingenious Reel is a local-first, open-source video intelligence and
animation platform built primarily in Rust.

**Video Intelligence Platform** — downloads, transcribes, analyses, and
understands videos using five skill interfaces: `video-downloader`,
`video-transcriber`, `video-analyzer`, `video-intelligence`, and
`video-orchestrator`. All processing runs on-device; designed for 4 GB RAM.
Core architecture: Rust modular monolith, Tokio async runtime, SQLite
(sqlx) for run metadata, ffmpeg-next + yt-dlp for media, whisper-rs /
sherpa-rs / transcribe-rs for local STT (pending Phase 4 benchmark).

**Animation Renderer** — renders `config.json` scene descriptions to H.264
MP4 natively via `ffmpeg-next`. No intermediate PNG files.

Binaries: `renderer` (config.json → MP4), `planner` (analysis.json →
config.json scaffold), `compare` (SSIM frame diff). The library crate
`ingenious_reel` is the shared layer.

Design documentation lives in `memory/`: PRD, roadmap, research findings,
ADRs, and captured ideas.

## Principles

Each principle is worded so a reviewer can answer "does this change violate
principle N?" with yes or no. Breaking one is a defect.

**I. Evidence over claims.**
- An agent MUST NOT report work as done, fixed or passing without showing
  the command output that proves it.
- When no check exists or one was skipped, the report MUST say so.

*Reason:* a claim without output cannot be reviewed.

**II. Spec before code.**
- A non-trivial change (new feature, significant refactor) MUST be discussed
  and agreed before implementation begins.
- A bug fix MUST reproduce the bug (failing test or command output) before
  the fix is written.

*Reason:* design mistakes cost less to fix in a plan than in code.

**III. Humans own the gates.**
- Merges and amendments to these principles MUST be decided by the
  maintainer. An agent MUST NOT merge its own work.

*Reason:* accountability for what ships stays with a person.

**IV. Simplicity first.**
- A change MUST NOT add a dependency without recording why the simpler
  option falls short. See `Cargo.toml` for the current dependency set.
- A change SHOULD NOT add code or config that no current requirement uses.

*Reason:* every extra part is one more thing to build, explain and keep
working.

**V. Agent-agnostic skills.**
- Project skills MUST live in `.agents/skills/` and work for any coding
  agent that reads `AGENTS.md`.
- Tool-specific wiring MUST be limited to symlinks or config files (such as
  `.claude/skills/`) that hold no rules of their own.

*Reason:* contributors can use whichever coding agent they prefer.

### Governance

Principles take precedence over every other section of this file and over
any skill. Where they conflict, the principle wins until it is amended.
An amendment goes in its own commit. Versioning follows semver: MAJOR when a
principle is removed or redefined, MINOR when one is added or materially
expanded, PATCH for wording.

**Version** 1.0.0 · **Ratified** 2026-12-09

## Repository layout

```
src/
  lib.rs              — shared library crate
  config.rs           — ConfigError (thiserror), IngeniousReelConfig
  easing.rs           — easing functions
  layers/             — rendering layers (background, image_layer, text, mod)
  effects/            — visual effects (blur, glow, particles, mod)
  bin/
    renderer.rs       — main binary: ffmpeg-next encoding pipeline
    planner.rs        — JSON scene plan generator (regex colour parsing)
    compare.rs        — frame diff binary
  [planned] orchestrator/  — agentic workflow DAG (petgraph)
  [planned] skills/        — 5 skill capability interfaces
  [planned] downloader/    — yt-dlp subprocess wrapper
  [planned] transcriber/   — whisper-rs / sherpa-rs STT
  [planned] analyzer/      — ffmpeg frames, scene detection, dedup
  [planned] intelligence/  — summaries, chapters, reports
  [planned] infrastructure/— SQLite (sqlx), filesystem, model manager
scripts/
  install-deps.sh     — macOS + Linux dependency installer
  install-deps.ps1    — Windows PowerShell dependency installer
memory/
  PRD.md              — product requirements (v0.3, Rust-first)
  roadmap/phases.md   — implementation roadmap and milestones
  research/           — STT comparison, reference analysis, Rust ecosystem
  architecture/       — ADR-001 through ADR-004
  ideas/              — captured ideas and future directions
Cargo.toml            — dependencies (serde, image, ffmpeg-next, tokio, sqlx…)
config.json           — example render configuration
README.md
output/               — git-ignored; baseline files and scratchpad
data/                 — runtime data (git-ignored); see Storage layout below
.agents/skills/       — project skills (all agents)
.claude/skills/       — symlinks to .agents/skills/ (Claude Code only)
```

## Development and validation

**Prerequisites** — run `scripts/install-deps.sh` once after cloning on
macOS/Linux to install system FFmpeg headers needed by `ffmpeg-next`.

| Command | Purpose |
| --- | --- |
| `cargo build` | Build all binaries and the library crate |
| `cargo build --release` | Release build |
| `cargo clippy --all-targets -- -D warnings` | Lint; all warnings are errors |
| `cargo fmt --check` | Format check (no changes) |
| `cargo fmt` | Apply format fixes |
| `cargo test` | Run all tests |
| `cargo test <name>` | Run one test by name |
| `./target/debug/renderer -c config.json -o out/test.mp4` | Smoke-test a render |
| `cargo bench` | Run Criterion benchmarks (once implemented) |

**All four checks must pass before saying work is done:**

```bash
cargo fmt --check && cargo build && cargo clippy --all-targets -- -D warnings && cargo test
```

Do not claim any check passed without showing its output after the last
edit. Use `verify-before-done` before every completion claim.

## Skills

Skills in `.agents/skills/` are the standard way to run workflows. Register
any new skill in this file.

### Front door

| Task | Skill |
| --- | --- |
| Starting change work (branch + baseline) | `workspace-setup` |
| Saying work is done, fixed or passing | `verify-before-done` |
| Debugging a build failure, panic or unexpected output | `systematic-debugging` |
| Staging and committing | `write-commit` |
| Getting a code review before merging | `change-review` |
| Making or editing a video as HTML that renders to MP4 | `hyperframes` |
| Making or editing a video in React that renders to MP4 | `remotion-best-practices` |
| Making a motion-graphics film (explainer, launch, chart, infographic, deck) | `explainer-video`, `repo-launch-video`, `chart-animation`, `animated-infographic`, `presentation-video` |
| Adding b-roll, captions or lower thirds to footage | `talking-head-b-roll`, `caption-animation`, `lower-thirds` |
| Making a vertical short, Reel or TikTok | `short-form-video`, `countdown-video` |
| Deciding how motion should feel (easing, timing, direction) | `motion-art-direction`, `animation-principles` |

### Skill list

- `workspace-setup` — isolates change work on a named branch and records a
  `cargo build` / `cargo clippy` / `cargo test` baseline before any edit.
- `verify-before-done` — no completion claim without fresh command output;
  covers build, clippy, fmt, tests and the specific proving command for each
  change type.
- `systematic-debugging` — feedback loop first, then ranked hypotheses,
  tagged instrumentation and a regression test; stop after three failed
  fixes.
- `write-commit` — stages and commits using the project's conventional
  commit format; confirms staged files and message before committing.
- `change-review` — dispatches an independent reviewer subagent (request
  mode) or evaluates incoming feedback rigorously (receive mode).

**FFmpeg video editing**

- `ffmpeg-skill` — local video/audio editor: cut, join, reframe, speed, captions,
  overlays, silence removal, sync, loudness, HDR to SDR, and platform exports.
  41 Python stdlib scripts in `.agents/skills/ffmpeg-skill/scripts/`; needs
  FFmpeg 6.1+ and Python 3.10+. Source: https://github.com/kajisho5/ffmpeg-skill

**Talking-head reel editing**

- `ghost-editor` — raw talking-head recording to finished vertical 1080x1920
  reel: best-take selection, pause trimming, word-timed captions that never
  cover the face, motion scenes, SFX mixed against the voice, checked B-roll.
  19 named styles, 101 Python scripts + a Node/HyperFrames renderer in
  `.agents/skills/ghost-editor/`. Needs ffmpeg (libvpx + libass), Node 18+,
  and the `~/.venvs/media` / `~/.venvs/mlxw` venvs; check with
  `bash .agents/skills/ghost-editor/scripts/doctor.sh`. Source:
  https://github.com/kurbaitaev/ghost-editor (MIT). Its Paper Shaders bundle
  source lives at `tools/paper/` (repo root, build-time only — the bundle
  ships prebuilt in `templates/vendor/hf-paper.js`).

**Longform → shortform clips**

- `claude-shorts` (skill name `shorts`) — interactive 10-step pipeline that cuts
  viral-ready vertical clips out of a long video: faster-whisper transcription
  with word-level timestamps, Claude scores 8–12 candidate segments, you approve
  timecodes, boundaries snap to word/sentence/silence edges, and Remotion renders
  1080x1920 with animated captions (Bold / Bounce / Clean) before FFmpeg exports
  YouTube Shorts / TikTok / Instagram Reels variants. Needs FFmpeg, Python 3.10+,
  Node 18+ and `jq`; run `bash .agents/skills/claude-shorts/setup.sh` once to
  install the Python venv (`~/.shorts-skill`) and Remotion `node_modules`.
  Source: https://github.com/AgriciDaniel/claude-shorts (MIT). Local patches and
  the vendored commit are recorded in `.agents/skills/claude-shorts/UPSTREAM.md`.

**Three.js render**

- `threejs-render` — Three.js render pipeline for animation reproduction: scene,
  camera, renderer, materials, lighting, the animation system, and
  post-processing effects. Use when building or rebuilding an animation from a
  `config.json` scene description. Reference docs: `docs/reference/threejs/`.

**Three.js skills (CloudAI-X)**

Thirteen sibling skills vendored from https://github.com/CloudAI-X/threejs-skills
(MIT). Each skill has verified knowledge of three@0.186, React Three Fiber 9.8,
drei 10.7, and gltf-transform 4.5. Each has WebGPU and TSL sections.

- `threejs-fundamentals` — scene, cameras, renderer, animation loop, transforms,
  core math and cleanup. Start here when creating a Three.js scene from scratch.
- `threejs-geometry` — built-in shapes, 3D text, vertex buffers, merging,
  instancing, batching, point clouds and lines.
- `threejs-materials` — unlit, diffuse, specular, PBR, toon, point and line
  materials; blending, stencil, environment response; WebGPU node materials.
- `threejs-lighting` — light types, physical units, shadow maps, HDR environments,
  light probes and lighting performance.
- `threejs-textures` — loading, compression, formats, UV mapping, texture arrays,
  and disposal.
- `threejs-loaders` — glTF with Draco/meshopt/KTX2, other formats, HDR/EXR,
  progress, caching, cloning and disposal.
- `threejs-animation` — keyframe, skeletal and morph-target animation, procedural
  motion, clip blending and crossfading.
- `threejs-shaders` — custom GLSL and node-based shaders; uniforms, attributes,
  raw shader materials, and TSL equivalents.
- `threejs-postprocessing` — composer pass chains, bloom, DOF, AO, custom screen
  effects, and the WebGPU node pipeline.
- `threejs-interaction` — raycasting, camera controls, transform gizmos, drag,
  hover, and box selection.
- `threejs-performance` — render stats, memory, draw-call reduction, LOD, fill
  rate, shadow and CPU optimisations, GPU compute for particles.
- `threejs-asset-pipeline` — gltf-transform optimise/compress/validate, Draco,
  meshopt, KTX2, WebP/AVIF textures, gltfjsx for React.
- `threejs-react-three-fiber` — R3F 9.8 / drei 10.7 scene authoring,
  hooks, declarative animations and integration with the asset pipeline.

**Three.js skills (FreekHeijting / OpenAEC Foundation)**

Twenty-four deterministic skills vendored from
https://github.com/FreekHeijting/Three.js-Claude-Skill-Package (MIT).
Covers Three.js r160+, WebGPU, React Three Fiber, Drei, physics, IFC, and XR.
Each skill has SKILL.md, methods.md, examples.md and anti-patterns.md.

- `threejs-core-scene-graph` — Object3D hierarchy, traversal, layers, fog,
  coordinate conversion.
- `threejs-core-renderer` — WebGLRenderer, tone mapping, colour management,
  render targets, resize.
- `threejs-core-math` — Vector3, Matrix4, Quaternion, Euler, Color, MathUtils.
- `threejs-core-raycaster` — mouse picking, hover, InstancedMesh picking, layers.
- `threejs-syntax-geometries` — BufferGeometry, built-ins, InstancedMesh, extrude.
- `threejs-syntax-materials` — material types, PBR, texture maps, colour space.
- `threejs-syntax-shaders` — ShaderMaterial, GLSL, uniforms, onBeforeCompile.
- `threejs-syntax-loaders` — GLTF, DRACO, KTX2, Texture and HDR loaders.
- `threejs-syntax-controls` — OrbitControls, MapControls, Fly, Transform controls.
- `threejs-impl-lighting` — light types, IBL, PMREM, HDR environments.
- `threejs-impl-shadows` — shadow maps, bias, common artefacts.
- `threejs-impl-animation` — AnimationMixer, crossfade, skeletal GLTF.
- `threejs-impl-post-processing` — EffectComposer, pmndrs/postprocessing, bloom,
  SSAO.
- `threejs-impl-physics` — cannon-es and Rapier integration.
- `threejs-impl-react-three-fiber` — R3F Canvas, hooks, events.
- `threejs-impl-drei` — 150+ Drei helpers.
- `threejs-impl-webgpu` — WebGPURenderer, TSL, compute shaders.
- `threejs-impl-ifc-viewer` — web-ifc, @thatopen/components.
- `threejs-impl-audio` — 3D spatial audio.
- `threejs-impl-xr` — WebXR, controllers, hand tracking, hit testing.
- `threejs-errors-performance` — memory leaks, dispose, draw-call debugging.
- `threejs-errors-rendering` — black screen, colour issues, z-fighting, shadow
  artefacts.
- `threejs-agents-scene-builder` — scene composition decision trees.
- `threejs-agents-model-optimizer` — GLTF pipeline: Draco, KTX2, LOD.

**HTML → MP4 video (HyperFrames)**

Six sibling skills vendored from https://github.com/heygen-com/hyperframes
(Apache-2.0). A video is an HTML file with `data-start` / `data-track-index`
attributes and seekable animation; headless Chrome seeks each frame and FFmpeg
encodes it. Read `hyperframes` first for the render contract.

- `hyperframes` — entry point: the render contract, the work loop, and
  references for format, motion, look, captions, film and storyboards.
- `hyperframes-cli` — the CLI by job: scaffold, lint, frame checks, timeline
  edits, preview, render, share, project history, and recovering from failures.
- `hyperframes-registry` — ~450 catalogue blocks and components installed as
  editable source (transitions, overlays, titles, kinetic type, charts, maps,
  3D, camera moves). Check it before hand-building a named visual.
- `media-use` — music, sound effects, images, icons, logos, voiceover,
  transcripts, cutouts, LUTs, colour grades, and mixing placed audio.
- `reverse-any-video` — rebuild a video file as an editable HyperFrames project,
  checked against the original frame by frame.
- `style-sampling` — a new episode in one of five proven styles: collage,
  finance, animated science, 3D brand, 3D true crime explainers.

Requirements: Node.js 22.19+ and FFmpeg on `PATH`. The CLI itself is not
vendored — `hyperframes/scripts/plugin-cli.mjs` resolves and caches the
published `hyperframes` package through `npx`, so the first run needs network
access. The renderer also needs Chrome: it downloads one on first use, or set
`HYPERFRAMES_BROWSER_PATH` to an installed browser if that download stalls.
All six directories must stay siblings: skills link across them as
`../hyperframes/...`. Telemetry has been stripped (see the patch list).

Not installed: upstream's on-demand `figma`, `slideshow` and
`remotion-to-hyperframes` skills. Add one with
`npx skills add heygen-com/hyperframes --skill <name>`, then re-apply the
patches. Vendored commit, local patches, and the update procedure:
`.agents/skills/hyperframes/UPSTREAM.md`.

**React → MP4 video (Remotion)**

Fourteen sibling skills vendored from https://github.com/remotion-dev/skills
(skill version 4.0.549). A video is a React composition that the Remotion CLI
renders to MP4; these skills carry guidance only, so a project has to be
scaffolded before anything renders. Start at the router when unsure.

- `remotion-best-practices` — router: points at the right skill for the task.
- `remotion-create` — scaffold a project and composition, then design the video.
- `remotion-markup` — React markup, animation, media, effects, fonts, timing.
- `remotion-studio` — open the preview so the person can see and steer changes.
- `remotion-render` — render video, stills, or an OpenTimelineIO timeline.
- `remotion-captions` — transcribe, import from SRT, and animate captions.
- `remotion-maps` — static maps, animated routes, Mapbox / MapLibre / MapTiler,
  GeoJSON, Cesium 3D flyovers.
- `remotion-elements` — install ready-made Elements components.
- `remotion-interactivity` — keep layers, timing and styles editable in Studio.
- `remotion-multimedia` — Mediabunny metadata, trimming and cropping.
- `remotion-saas` — Remotion-powered apps: Player, Lambda, Express, Cloudflare.
- `remotion-docs` — look up current Remotion API documentation.
- `remotion-license` — licensing questions, terms, checkout, team management.
- `remotion-upgrade` — upgrade Remotion packages and the installed skills.

Requirements: Node.js 22+ and npm (verified locally: v24.22.3 / 11.19.1) plus
network access on first scaffold and render; Remotion downloads its own Chrome
Headless Shell. All fourteen directories must stay siblings — references link
across them by skill name and by relative path. Upstream ships no licence file,
so check Remotion's own terms before shipping. Vendored commit, the missing
licence note and the update procedure:
`.agents/skills/remotion-best-practices/UPSTREAM.md`.

**Motion graphics (iArt motion-skills)**

Fourteen sibling skills vendored from the iart-ai motion-skills family
(`motion-skills` core set plus the TikTok and data packs; MIT). Each is
self-contained with its own `SKILL.md`, `references/` and optional `scripts/`
verify toolkit (freeze a frame, tile a contact sheet, probe the MP4).

- `motion-art-direction` — motion language, pacing and consistency for a piece.
- `animation-principles` — easing and timing so motion feels natural.
- `explainer-video` — script → storyboard → narrated 30–90s explainer.
- `repo-launch-video` — 15–30s launch video from facts in the repo.
- `chart-animation` — CSV/numbers → animated chart, exact on every frame.
- `animated-infographic` — stat cards, counters and sequenced reveals.
- `presentation-video` — a deck rebuilt as motion graphics, synced to narration.
- `talking-head-b-roll` — b-roll graphics over a talking head, timed to the words.
- `caption-animation` — word-timed animated captions, 9:16 safe areas, burn-in.
- `short-form-video` — hook → retention → loop grammar for Reels/TikTok/Shorts.
- `countdown-video` — frame-accurate countdown timers with digit flip/roll.
- `lower-thirds` — transparent lower thirds/overlays (WebM alpha, ProRes 4444).
- `javascript-animation` — every frame drawn on a canvas in JS, code-made music.
- `remotion-video` — React/Remotion compositions rendered to MP4.

Requirements: Node.js 18+ (verified v24.22.3), FFmpeg + ffprobe on `PATH`
(verified 9.1), and `playwright-core` plus Chrome in the working folder
(`npm i playwright-core`) for the JS renderers. Transcription uses local
`whisper-cli` (installed) or `ELEVENLABS_API_KEY`; the render path needs
neither. Manim and Remotion are only referenced, not bundled. Provenance,
commit pins and the pack copies that were skipped:
`.agents/skills/motion-skills/UPSTREAM.md`.

**Platform workflow (exercise each skill end-to-end)**

- `fixture-setup` — downloads and caches the canonical test video
  (`output/fixtures/sample.mp4` + `.wav`); run this first on a fresh clone.
- `run-downloader` — validates yt-dlp integration: version check,
  `DownloadOutput` field population, metadata extraction, caption files.
- `run-transcriber` — validates whisper-cli integration: WAV prerequisite
  check, segment timestamps, all subtitle format exports (JSON/VTT/SRT/TXT).
- `run-analyzer` — validates frame extraction at all four detail levels,
  scene detection, deduplication counts, and `FrameRef` output structure.
- `run-intelligence` — validates summariser, chapter generator, report
  builder, and FTS5 search index against fixture transcript and frame data.
- `run-pipeline` — end-to-end smoke test of the `orchestrate` binary:
  stage transitions, run manifest, artifact files on disk, and resume.

To add, adapt or vendor a skill, place it in `.agents/skills/<name>/`,
symlink it with `ln -s ../../.agents/skills/<name> .claude/skills/<name>`,
and register it in this file.

## Conventions

- **Commit format**: `type(scope): subject` or `type: subject`, where `type`
  is one of `feat`, `fix`, `docs`, `refactor`, `test`, `chore`. Subject in
  imperative mood, ≤ 72 characters, no trailing period.
  Examples: `feat(renderer): add per-layer blend mode`, `fix: handle empty
  audio source path`.
- **Branch naming**: `<type>/<slug>`, e.g. `feat/blend-mode`, `fix/empty-audio`.
  Branch from an up-to-date `origin/main`.
- **No secrets in commits**: never stage `.env`, `*.pem`, `*.key` or any
  credential file.
- **No AI attribution** in commits or PR bodies.
- **Output dir** (`output/`) is git-ignored; use it for baseline files,
  debug notes and scratchpad. Never check in generated render artefacts.

## Storage layout

Runtime data lives outside the repo under `IR_DATA_DIR` (default:
`~/Library/Application Support/ingenious-reel` on macOS,
`~/.local/share/ingenious-reel` on Linux).

```
IR_DATA_DIR/
  ingenious-reel.db       ← global SQLite (projects, runs, stages, artifacts)
  models/                 ← STT models shared across all projects
  projects/
    <project-slug>/
      project.json        ← project name, created_at, run/video counts
      assets/
        videos/           ← source video + .info.json (keyed by video ID)
        audio/            ← extracted WAV (keyed by video ID)
        captions/         ← subtitle files
      runs/
        <run-id>/
          manifest.json   ← run status, stages, artifact refs
          run.log
          frames/         ← extracted frames (run-specific)
          transcripts/    ← whisper output
          report/         ← report.md + report.json
```

Key rules:
- Videos and audio are **project-level assets** — downloaded once, reused across runs.
- Frames, transcripts, and reports are **run-level** — depend on run parameters.
- Use `--project <slug>` on the `orchestrate` binary to route a run to a project.
- Override the base path with `IR_DATA_DIR`, models with `IR_MODELS_DIR`,
  and projects dir with `IR_PROJECTS_DIR`.

## Working agreements

- **One branch per change.** Do not mix unrelated edits on a single branch.
- **Evidence before done.** `verify-before-done` runs before every
  completion claim, commit or PR.
- **The builder does not review its own work.** Use `change-review` request
  mode to get a reviewer subagent for non-trivial changes.
- **Humans own merges.** An agent MUST NOT merge its own PR (Principle III).

## Custom Instructions
<!-- Human- or agent-maintained conventions. Preserved by codebase-summary. -->
