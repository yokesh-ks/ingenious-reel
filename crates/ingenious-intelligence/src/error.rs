use thiserror::Error;

#[derive(Debug, Error)]
pub enum IntelligenceError {
    #[error("transcript contains no segments")]
    EmptyTranscript,
    #[error("cannot write report: {0}")]
    ReportWrite(#[source] std::io::Error),
    #[error("search index error: {0}")]
    SearchIndex(String),
}
