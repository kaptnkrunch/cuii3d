use thiserror::Error;

#[derive(Error, Debug)]
pub enum StreamlineError {
    #[error("Streamline library not found: {0}")]
    LibraryNotFound(String),

    #[error("Failed to load function: {0}")]
    FunctionLoadFailed(String),

    #[error("Streamline initialization failed: {0}")]
    InitFailed(i32),

    #[error("Feature not supported: {0}")]
    FeatureNotSupported(String),

    #[error("Feature evaluation failed: {0}")]
    EvaluationFailed(i32),

    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),

    #[error("Resource allocation failed: {0}")]
    ResourceAllocationFailed(String),

    #[error("Feature not loaded: {0}")]
    FeatureNotLoaded(String),

    #[error("Unknown error: {0}")]
    Unknown(i32),
}

impl StreamlineError {
    pub fn from_result(result: i32) -> Option<Self> {
        match result {
            0 => None,
            1 => Some(StreamlineError::Unknown(result)),
            2 => Some(StreamlineError::FeatureNotSupported(
                "Feature unavailable".into(),
            )),
            3 => Some(StreamlineError::InvalidParameter(
                "Invalid parameter".into(),
            )),
            _ => Some(StreamlineError::Unknown(result)),
        }
    }
}

pub type Result<T> = std::result::Result<T, StreamlineError>;
