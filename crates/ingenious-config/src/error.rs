use thiserror::Error;

#[derive(Debug, Error)]
pub enum HardwareError {
    #[error("hardware detection failed: {0}")]
    Detection(String),
}
