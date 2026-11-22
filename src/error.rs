//! Error types for the install-scripts component.

/// Errors in install planning.
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    /// Invalid disk layout.
    #[error("invalid disk: {0}")]
    InvalidDisk(String),

    /// Invalid config.
    #[error("invalid config: {0}")]
    InvalidConfig(String),

    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
