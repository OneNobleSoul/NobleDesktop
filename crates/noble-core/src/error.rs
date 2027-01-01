use std::path::PathBuf;

/// Errors of the platform independent logic. The text is shown to the user.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("{}: {source}", path.display())]
    Io { path: PathBuf, source: std::io::Error },
    #[error("{}: {source}", path.display())]
    Json { path: PathBuf, source: serde_json::Error },
    #[error("{0}")]
    Invalid(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("refused: {0}")]
    Refused(String),
}

impl CoreError {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io { path: path.into(), source }
    }

    /// Answer of a function that is prepared but does nothing yet.
    pub fn not_available() -> Self {
        Self::Invalid("not available yet".into())
    }
}

pub type Result<T> = std::result::Result<T, CoreError>;
