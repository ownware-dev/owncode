//! Structured errors for the isolated launcher crate.

use owncode_core::{DenialCode, IsolationDenial};
use thiserror::Error;

/// Internal error type produced by staging, cleanup, and platform launcher helpers.
#[derive(Debug, Error)]
pub enum LauncherError {
    #[error("isolation denied ({:?}): {}", .0.code, .0.reason)]
    Denied(IsolationDenial),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

impl LauncherError {
    /// Converts any launcher error into a fail-closed [`IsolationDenial`].
    pub fn into_denial(self, fallback_code: DenialCode) -> IsolationDenial {
        match self {
            Self::Denied(denial) => denial,
            Self::Io(err) => IsolationDenial::new(fallback_code, err.to_string()),
            Self::Json(err) => IsolationDenial::new(fallback_code, err.to_string()),
        }
    }
}
