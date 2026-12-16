//! Session orchestration, cancellation, scheduler, hooks, and process-tree supervision.

use owncode_protocol::{HealthStatus, PROTOCOL_VERSION};

/// Runtime coordinator instantiated by `owncode-daemon`.
#[derive(Debug, Default)]
pub struct Runtime {
    active_runs: u32,
}

impl Runtime {
    /// Creates a new idle `Runtime`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the current health snapshot.
    pub fn health(&self, version: &str) -> HealthStatus {
        HealthStatus {
            version: version.to_owned(),
            protocol_version: PROTOCOL_VERSION,
            active_runs: self.active_runs,
        }
    }
}
