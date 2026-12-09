# ADR-002: Five-Skill Architecture

**Date:** 2026-12-09  
**Status:** Accepted

---

## Context

The platform needs a clear capability organisation that is simple enough to understand at a glance, agentic enough to execute only what a request requires, and extensible enough to add new capabilities later.

Initial instinct was to create a skill per processing operation: one for download, one for audio extraction, one for frame extraction, one for scene detection, one for transcription, one for subtitles, and so on. This would produce 10–15 skills.

## Decision

**Maximum five top-level skills.** Individual capabilities (scene detection, audio preprocessing, frame extraction, subtitle formatting) are Rust modules or functions within a skill's processing layer, not separate top-level skills.

The five skills:

| Skill | Capability boundary |
|---|---|
| `video-downloader` | Everything involved in acquiring a video and its metadata |
| `video-transcriber` | Everything involved in turning audio into timestamped text |
| `video-analyzer` | Everything involved in visual inspection of video frames |
| `video-intelligence` | Everything involved in understanding and reporting on content |
| `video-orchestrator` | Everything involved in coordinating the above |

**Skills are capability interfaces, not separate executables or services.** They invoke shared Rust application services. The orchestrator calls skills; skills call domain services; domain services call infrastructure.

## Consequences

**Positive:**
- Simple mental model for users and contributors
- Agentic orchestration is tractable: five possible nodes in the workflow DAG
- Each skill has clear input/output contracts
- Skill boundaries prevent feature creep within a single module

**Negative:**
- Some capabilities span multiple concern areas (e.g., subtitle generation touches both transcription and output formatting); placement must be chosen explicitly
- Adding a genuinely new capability at the same level requires this ADR to be revisited

## Rule

> No new top-level skill may be added without a written justification and an update to ADR-002.
