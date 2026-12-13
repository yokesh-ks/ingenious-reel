use thiserror::Error;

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
