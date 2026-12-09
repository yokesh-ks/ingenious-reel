# ADR-004: Persistence Strategy

**Date:** 2026-12-09  
**Status:** Accepted

---

## Decision

**SQLite (via sqlx) for structured metadata. Filesystem for large media artefacts.**

### SQLite stores
- Run records: ID, source URL, status, timestamps, config, hardware profile
- Stage records: per-stage status, start/end timestamps, errors
- Artefact references: path, type, size, checksum
- Model records: name, version, path, profile, checksum
- Search metadata: transcript segments with timestamps (via SQLite FTS5)

### Filesystem stores
- Downloaded video files
- Extracted audio (WAV)
- Extracted frames (JPEG)
- Transcripts (JSON, VTT, SRT, TXT)
- Reports (Markdown, JSON)
- Run-specific logs
- Model files (shared across runs, outside run directories)

## Rationale

SQLite gives searchable, structured access to run history without a server process. It is embedded, zero-config, cross-platform, and supported by sqlx with compile-time query checking. Large media binaries (video, audio, frames) do not belong in a database — they belong in the filesystem where ffmpeg and yt-dlp expect them.

## Rules

- Never store video, audio, or frame binaries in SQLite
- Every run has both a SQLite record and a filesystem run directory
- `manifest.json` in the run directory is a human-readable snapshot derived from SQLite (not the authoritative source)
- Model files live outside run directories in a shared models directory
- Large artefacts in the filesystem are referenced by path in SQLite
