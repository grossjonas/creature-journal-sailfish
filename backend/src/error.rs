use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid data length: expected 858 bytes, got {0}")]
    InvalidLength(usize),
    #[error("invalid card data: {0}")]
    InvalidCard(String),
    #[error("base64 error: {0}")]
    Base64(#[from] base64::DecodeError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid journal backup: {0}")]
    InvalidBackup(String),
    #[error("unsupported journal backup version: {0}")]
    UnsupportedBackupVersion(i64),
    #[error("invalid event response: {0}")]
    InvalidEvent(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
