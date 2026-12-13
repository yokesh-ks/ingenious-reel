// Shared error taxonomy (see memory/architecture/error-taxonomy.md).

use std::path::PathBuf;
use thiserror::Error;

// ── Storage ───────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("cannot create directory '{path}': {source}")]
    CreateDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot write '{path}': {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot read '{path}': {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("path not found: {0}")]
    NotFound(PathBuf),
}

// ── Database ──────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("cannot open SQLite database: {0}")]
    Connect(#[from] sqlx::Error),
    #[error("schema migration failed: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

// ── Hardware ──────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum HardwareError {
    #[error("hardware detection failed: {0}")]
    Detection(String),
}

// ── Infrastructure ────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum InfrastructureError {
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
    #[error("configuration error: {0}")]
    Config(String),
}

// ── Skill errors ──────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum DownloadError {
    #[error("URL not supported: {0}")]
    UnsupportedUrl(String),
    #[error("network failure: {0}")]
    NetworkFailure(String),
    #[error("cannot launch yt-dlp: {0}")]
    ProcessSpawn(#[source] std::io::Error),
    #[error("cannot parse yt-dlp output: {0}")]
    OutputParse(String),
    #[error("integrity check failed: {0}")]
    IntegrityCheck(String),
    #[error("yt-dlp exited with code {code}: {stderr}")]
    SubprocessFailed { code: i32, stderr: String },
}

#[derive(Debug, Error)]
pub enum TranscribeError {
    #[error("model not found: {0}")]
    ModelNotFound(String),
    #[error("cannot load model: {0}")]
    ModelLoad(String),
    #[error("invalid audio (expected 16 kHz mono WAV): {0}")]
    AudioInvalid(String),
    #[error("inference failed: {0}")]
    InferenceFailed(String),
    #[error("cannot write output: {0}")]
    OutputWrite(#[source] std::io::Error),
}

#[derive(Debug, Error)]
pub enum AnalyzeError {
    #[error("video not found: {0}")]
    VideoNotFound(PathBuf),
    #[error("frame extraction failed: {0}")]
    FrameExtraction(String),
    #[error("scene detection failed: {0}")]
    SceneDetection(String),
    #[error("hash computation failed: {0}")]
    HashCompute(String),
    #[error("cannot write output: {0}")]
    OutputWrite(#[source] std::io::Error),
}

#[derive(Debug, Error)]
pub enum IntelligenceError {
    #[error("transcript contains no segments")]
    EmptyTranscript,
    #[error("cannot write report: {0}")]
    ReportWrite(#[source] std::io::Error),
    #[error("search index error: {0}")]
    SearchIndex(String),
}

#[derive(Debug, Error)]
pub enum OrchestrateError {
    #[error("invalid workflow: {0}")]
    InvalidWorkflow(String),
    #[error("stage '{stage}' failed: {reason}")]
    StageFailed { stage: String, reason: String },
    #[error("cannot resume run: {0}")]
    ResumeFailed(String),
    #[error("run was cancelled")]
    Cancelled,
}

#[derive(Debug, Error)]
pub enum SkillError {
    #[error(transparent)]
    Download(#[from] DownloadError),
    #[error(transparent)]
    Transcribe(#[from] TranscribeError),
    #[error(transparent)]
    Analyze(#[from] AnalyzeError),
    #[error(transparent)]
    Intelligence(#[from] IntelligenceError),
    #[error(transparent)]
    Orchestrate(#[from] OrchestrateError),
}

// ── Top-level ─────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum PlatformError {
    #[error(transparent)]
    Skill(#[from] SkillError),
    #[error(transparent)]
    Infrastructure(#[from] InfrastructureError),
    #[error(transparent)]
    Hardware(#[from] HardwareError),
    #[error("run was cancelled")]
    Cancelled,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display_includes_context() {
        let e = StorageError::NotFound(PathBuf::from("/tmp/missing"));
        assert!(e.to_string().contains("/tmp/missing"));
    }

    #[test]
    fn platform_error_wraps_skill() {
        let inner = SkillError::Download(DownloadError::UnsupportedUrl("ftp://x".into()));
        let _pe: PlatformError = inner.into();
    }

    #[test]
    fn stage_failed_does_not_expose_source_field() {
        let e = OrchestrateError::StageFailed {
            stage: "download".into(),
            reason: "timeout".into(),
        };
        assert!(e.to_string().contains("download"));
        assert!(e.to_string().contains("timeout"));
    }
}
