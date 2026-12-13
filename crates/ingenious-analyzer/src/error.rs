use std::path::PathBuf;
use thiserror::Error;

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
