//! Unified error type for the mod system.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ModError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("TOML deserialize error: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("TOML serialize error: {0}")]
    TomlSer(#[from] toml::ser::Error),

    #[error("invalid package: {reason}")]
    InvalidPackage { reason: String },

    #[error("mod '{id}' not found in store")]
    NotFound { id: String },

    #[error("hash mismatch for '{path}': expected {expected}, got {actual}")]
    HashMismatch {
        path: String,
        expected: String,
        actual: String,
    },

    #[error("network error: {0}")]
    Network(String),
}

pub type Result<T> = std::result::Result<T, ModError>;
