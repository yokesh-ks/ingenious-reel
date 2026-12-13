use thiserror::Error;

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
