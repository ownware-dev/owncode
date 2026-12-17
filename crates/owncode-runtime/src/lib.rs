//! Session orchestration, cancellation, scheduler, hooks, and process-tree supervision.

use std::io;
use std::path::PathBuf;

use owncode_core::HostIsolationCapabilities;
use owncode_launcher::{DEFAULT_PROFILE_ID, IsolatedLauncher, default_profile_state_root};
use owncode_protocol::{HealthStatus, PROTOCOL_VERSION};

/// Runtime coordinator instantiated by `owncode-daemon`.
#[derive(Debug)]
pub struct Runtime {
    active_runs: u32,
    launcher: IsolatedLauncher,
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

impl Runtime {
    /// Creates a new idle `Runtime` for `profile_id` with a private per-profile launcher root.
    pub fn for_profile(profile_id: &str) -> io::Result<Self> {
        let state_root = default_profile_state_root(profile_id)?;
        Ok(Self {
            active_runs: 0,
            launcher: IsolatedLauncher::new(state_root),
        })
    }

    /// Creates a new idle `Runtime` for the default profile, failing closed if no private
    /// per-profile state root can be resolved.
    pub fn try_new() -> io::Result<Self> {
        Self::for_profile(DEFAULT_PROFILE_ID)
    }

    /// Creates a new idle `Runtime` with the default private per-profile launcher state directory.
    pub fn new() -> Self {
        let state_root =
            default_profile_state_root(DEFAULT_PROFILE_ID).unwrap_or_else(|_| PathBuf::new());
        Self {
            active_runs: 0,
            launcher: IsolatedLauncher::new(state_root),
        }
    }

    /// Creates a new `Runtime` using an explicitly configured [`IsolatedLauncher`].
    pub fn with_launcher(launcher: IsolatedLauncher) -> Self {
        Self {
            active_runs: 0,
            launcher,
        }
    }

    /// Returns the current health snapshot.
    pub fn health(&self, version: &str) -> HealthStatus {
        HealthStatus {
            version: version.to_owned(),
            protocol_version: PROTOCOL_VERSION,
            active_runs: self.active_runs,
        }
    }

    /// Returns a reference to the runtime's isolated process launcher.
    pub fn launcher(&self) -> &IsolatedLauncher {
        &self.launcher
    }

    /// Probes host isolation capabilities without executing untrusted project programs.
    pub fn isolation_capabilities(&self) -> HostIsolationCapabilities {
        self.launcher.probe_host()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_runtime_exposes_health_and_isolation_probe() {
        let rt = Runtime::new();
        let health = rt.health("0.1.0");
        assert_eq!(health.active_runs, 0);
        let caps = rt.isolation_capabilities();
        assert_eq!(caps.os, std::env::consts::OS);
    }

    #[test]
    fn default_runtime_state_root_is_private_and_outside_temp() -> io::Result<()> {
        let rt = Runtime::try_new()?;
        let state_root = rt.launcher().state_root();
        let temp = std::env::temp_dir();
        assert!(!state_root.as_os_str().is_empty());
        assert!(!state_root.starts_with(&temp));

        #[cfg(windows)]
        assert!(
            state_root.ends_with(
                std::path::Path::new("OwnCode")
                    .join("profiles")
                    .join("default")
                    .join("launcher")
            )
        );
        #[cfg(not(windows))]
        assert!(
            state_root.ends_with(
                std::path::Path::new("owncode")
                    .join("profiles")
                    .join("default")
                    .join("launcher")
            )
        );
        Ok(())
    }
}
