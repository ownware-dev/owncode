//! Local persistence (SQLite WAL), OS keyring secrets, settings hierarchy, and backups.

pub use owncode_core::APP_IDENTIFIER as KEYRING_SERVICE;
use thiserror::Error;

/// Storage layer errors.
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("storage backend is not yet initialized")]
    NotInitialized,
    #[error("secret not found for key: {key}")]
    SecretNotFound { key: String },
}
