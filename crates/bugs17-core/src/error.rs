use thiserror::Error;

/// Typed result alias used across `bugs17-core`.
pub type CoreResult<T> = Result<T, CoreError>;

/// Explicit, fail-closed error taxonomy for core deterministic operations.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("path escapes allowed workspace root: {0}")]
    PathEscape(String),

    #[error("invalid path input: {0}")]
    InvalidPath(String),

    #[error("filesystem IO error during {context}: {source}")]
    Io {
        context: &'static str,
        #[source]
        source: std::io::Error,
    },

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
