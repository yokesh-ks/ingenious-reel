use thiserror::Error;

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
