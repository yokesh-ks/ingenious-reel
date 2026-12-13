# Error Taxonomy

**Date:** 2026-12-13  
**Status:** Accepted

---

## Layers

Errors are organised by the layer that produces them. Each layer wraps errors
from lower layers rather than exposing them directly.

```
PlatformError            (top-level, user-visible)
  ├─ SkillError          (skill boundary failures)
  │    ├─ DownloadError
  │    ├─ TranscribeError
  │    ├─ AnalyzeError
  │    ├─ IntelligenceError
  │    └─ OrchestrateError
  ├─ InfrastructureError (storage, DB, config)
  │    ├─ StorageError
  │    ├─ DatabaseError
  │    └─ ConfigError    (extends existing renderer ConfigError)
  └─ HardwareError       (detection failures)
```

## Error Types

### PlatformError
Top-level error returned by CLI and orchestrator.

| Variant | Cause |
|---|---|
| `Skill(SkillError)` | A skill boundary failed |
| `Infrastructure(InfrastructureError)` | Storage, DB, or config failure |
| `Hardware(HardwareError)` | Could not detect hardware capabilities |
| `Cancelled` | User-requested cancellation |

### SkillError

| Variant | Cause |
|---|---|
| `Download(DownloadError)` | yt-dlp invocation or output parsing failure |
| `Transcribe(TranscribeError)` | STT engine or model failure |
| `Analyze(AnalyzeError)` | Frame extraction or scene detection failure |
| `Intelligence(IntelligenceError)` | Report generation or summarisation failure |
| `Orchestrate(OrchestrateError)` | Workflow planning or execution failure |

### DownloadError

| Variant | Cause |
|---|---|
| `UnsupportedUrl(String)` | URL scheme or host not supported by yt-dlp |
| `NetworkFailure(String)` | yt-dlp subprocess network error |
| `ProcessSpawn(io::Error)` | Could not launch yt-dlp subprocess |
| `OutputParse(String)` | Could not parse yt-dlp JSON output |
| `IntegrityCheck(String)` | Downloaded file checksum mismatch |
| `SubprocessFailed { code: i32, stderr: String }` | yt-dlp exited non-zero |

### TranscribeError

| Variant | Cause |
|---|---|
| `ModelNotFound(String)` | Model file absent, failed checksum, or not downloaded |
| `ModelLoad(String)` | STT engine could not load model weights |
| `AudioInvalid(String)` | Input audio not 16 kHz mono WAV |
| `InferenceFailed(String)` | STT engine returned error during inference |
| `OutputWrite(io::Error)` | Could not write subtitle or transcript file |

### AnalyzeError

| Variant | Cause |
|---|---|
| `VideoNotFound(PathBuf)` | Input video file absent |
| `FrameExtraction(String)` | ffmpeg frame extraction failed |
| `SceneDetection(String)` | ffmpeg scene filter failed |
| `HashCompute(String)` | Perceptual hash computation failed |
| `OutputWrite(io::Error)` | Could not write frame or manifest file |

### IntelligenceError

| Variant | Cause |
|---|---|
| `EmptyTranscript` | Transcript contains no segments |
| `ReportWrite(io::Error)` | Could not write report file |
| `SearchIndex(String)` | SQLite FTS5 indexing failure |

### OrchestrateError

| Variant | Cause |
|---|---|
| `InvalidWorkflow(String)` | Workflow DAG has cycles or missing nodes |
| `StageFailed { stage: String, source: String }` | A stage returned an error |
| `ResumeFailed(String)` | Could not load manifest to resume a run |
| `Cancelled` | Tokio cancellation token triggered |

### InfrastructureError

| Variant | Cause |
|---|---|
| `Storage(StorageError)` | Filesystem operation failed |
| `Database(DatabaseError)` | SQLite query failed |
| `Config(String)` | Configuration load or validation failed |

### StorageError

| Variant | Cause |
|---|---|
| `CreateDir { path: PathBuf, source: io::Error }` | mkdir failed |
| `Write { path: PathBuf, source: io::Error }` | File write failed |
| `Read { path: PathBuf, source: io::Error }` | File read failed |
| `NotFound(PathBuf)` | Required path does not exist |

### DatabaseError

| Variant | Cause |
|---|---|
| `Connect(sqlx::Error)` | Could not open SQLite connection |
| `Migrate(sqlx::migrate::MigrateError)` | Schema migration failed |
| `Query(sqlx::Error)` | Query execution failed |

### HardwareError

| Variant | Cause |
|---|---|
| `Detection(String)` | sysinfo returned unexpected result |

## Rules

1. Never surface raw `sqlx::Error`, `std::io::Error`, or external crate errors
   directly to the user. Wrap them in a typed variant.
2. Every error variant must include enough context to identify the failing
   resource (path, URL, stage name) without reading logs.
3. `anyhow::Error` is permitted inside binaries and test code; use typed errors
   at all public module boundaries.
