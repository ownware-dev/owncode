//! Isolated OS process launcher enforcing `ADR-0011` boundaries without `mxc-sdk` build bloat.

pub mod cleanup;
pub mod error;
pub mod io_bounded;
pub mod launcher;
pub mod liveness;
pub mod staging;
pub mod state_root;

#[cfg(windows)]
pub mod windows;

pub use error::LauncherError;
pub use launcher::{DEFAULT_MAX_QUARANTINED_BACKLOG, IsolatedLauncher};
pub use state_root::{
    DEFAULT_PROFILE_ID, default_profile_state_root, ensure_private_state_root, validate_profile_id,
};
