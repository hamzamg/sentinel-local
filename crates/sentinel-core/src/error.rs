use std::fmt;

/// Errors surfaced by the Rust core and collectors.
///
/// The Tauri layer converts these into user-safe messages; internal details are
/// written to the local log, never rendered as HTML.
#[derive(Debug, thiserror::Error)]
pub enum SentinelError {
    #[error("database error: {0}")]
    Database(String),

    #[error("Windows API error: {0}")]
    Windows(String),

    #[error("collector error: {0}")]
    Collector(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("permission denied: {0}")]
    PermissionDenied(String),

    #[error("unsupported: {0}")]
    Unsupported(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("serialization error: {0}")]
    Serialization(String),

    #[error("{0}")]
    Other(String),
}

impl SentinelError {
    pub fn database(message: impl fmt::Display) -> Self {
        Self::Database(message.to_string())
    }

    pub fn windows(message: impl fmt::Display) -> Self {
        Self::Windows(message.to_string())
    }

    pub fn validation(message: impl fmt::Display) -> Self {
        Self::Validation(message.to_string())
    }

    pub fn permission(message: impl fmt::Display) -> Self {
        Self::PermissionDenied(message.to_string())
    }

    /// Stable machine-readable code for the Tauri response envelope.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Database(_) => "database_error",
            Self::Windows(_) => "windows_error",
            Self::Collector(_) => "collector_error",
            Self::Validation(_) => "validation_error",
            Self::NotFound(_) => "not_found",
            Self::PermissionDenied(_) => "permission_denied",
            Self::Unsupported(_) => "unsupported",
            Self::Io(_) => "io_error",
            Self::Serialization(_) => "serialization_error",
            Self::Other(_) => "error",
        }
    }
}

impl From<serde_json::Error> for SentinelError {
    fn from(value: serde_json::Error) -> Self {
        Self::Serialization(value.to_string())
    }
}

pub type Result<T> = std::result::Result<T, SentinelError>;
