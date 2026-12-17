//! Kernel-managed owner/task locks and PID + birth-time liveness verification.

use std::fs::File;
use std::io::{self, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Recorded owner identity written into `owner.lock`, per-task locks, and ledger records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerMetadata {
    pub owner_generation: Uuid,
    pub pid: u32,
    pub process_birth_time_100ns: u64,
}

/// Captures [`OwnerMetadata`] for the current process and `owner_generation`.
pub fn current_owner_metadata(owner_generation: Uuid) -> OwnerMetadata {
    #[cfg(windows)]
    let birth = crate::windows::liveness::current_process_birth_time_100ns();
    #[cfg(not(windows))]
    let birth = 0;

    OwnerMetadata {
        owner_generation,
        pid: std::process::id(),
        process_birth_time_100ns: birth,
    }
}

/// Verifies whether the recorded owner process is still alive with the exact same birth time.
pub fn is_owner_process_alive(owner: &OwnerMetadata) -> bool {
    #[cfg(windows)]
    {
        crate::windows::liveness::is_process_alive_with_birth_time(
            owner.pid,
            owner.process_birth_time_100ns,
        )
    }

    #[cfg(not(windows))]
    {
        let _ = owner;
        false
    }
}

/// Held OS-reclaimed exclusive lock file (`LockFileEx` on Windows, `flock` on Unix).
#[derive(Debug)]
pub struct ExclusiveFileLock {
    file: File,
    path: PathBuf,
}

impl ExclusiveFileLock {
    /// Atomically acquires a non-blocking exclusive kernel lock on `path` and writes `metadata`.
    pub fn acquire(path: &Path, metadata: &OwnerMetadata) -> io::Result<Self> {
        #[cfg(windows)]
        let mut file = crate::windows::liveness::open_and_lock_exclusive(path)?;

        #[cfg(not(windows))]
        let mut file = open_and_lock_exclusive_unix(path)?;

        let payload = serde_json::to_vec(metadata)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        file.set_len(0)?;
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&payload)?;
        file.sync_all()?;

        Ok(Self {
            file,
            path: path.to_path_buf(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ExclusiveFileLock {
    fn drop(&mut self) {
        #[cfg(windows)]
        crate::windows::liveness::unlock_file_region(&self.file);
        #[cfg(not(windows))]
        let _ = self.file.unlock();
    }
}

#[cfg(not(windows))]
fn open_and_lock_exclusive_unix(path: &Path) -> io::Result<File> {
    use std::fs::{self, OpenOptions, TryLockError};

    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.is_file() => {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "lock path {} is not a regular non-symlink file",
                    path.display()
                ),
            ));
        }
        Ok(_) => {}
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }

    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    let meta = file.metadata()?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("lock handle {} is not a regular file", path.display()),
        ));
    }

    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            format!("exclusive lock already held on {}", path.display()),
        )),
        Err(TryLockError::Error(err)) => Err(err),
    }
}

/// Non-blocking result of probing an owner or task lock file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockProbeState {
    Absent,
    Held(Option<OwnerMetadata>),
    NotHeld(Option<OwnerMetadata>),
    UntrustedOrUnreadable(String),
}

/// Probes whether `path` currently has an active exclusive kernel lock and parses its metadata.
pub fn probe_lock_file(path: &Path) -> LockProbeState {
    #[cfg(windows)]
    {
        match crate::windows::liveness::probe_lock_file_raw(path) {
            Ok((held, bytes)) => {
                let meta = serde_json::from_slice::<OwnerMetadata>(&bytes).ok();
                if held {
                    LockProbeState::Held(meta)
                } else {
                    LockProbeState::NotHeld(meta)
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => LockProbeState::Absent,
            Err(err) => LockProbeState::UntrustedOrUnreadable(err.to_string()),
        }
    }

    #[cfg(not(windows))]
    {
        use std::fs::{self, OpenOptions, TryLockError};
        use std::io::Read;

        let meta = match fs::symlink_metadata(path) {
            Ok(meta) => meta,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return LockProbeState::Absent,
            Err(err) => return LockProbeState::UntrustedOrUnreadable(err.to_string()),
        };
        if meta.file_type().is_symlink() || !meta.is_file() {
            return LockProbeState::UntrustedOrUnreadable(format!(
                "{} is not a regular non-symlink file",
                path.display()
            ));
        }
        let mut file = match OpenOptions::new().read(true).write(true).open(path) {
            Ok(file) => file,
            Err(err) => return LockProbeState::UntrustedOrUnreadable(err.to_string()),
        };
        let mut bytes = Vec::new();
        if let Err(err) = file.read_to_end(&mut bytes) {
            return LockProbeState::UntrustedOrUnreadable(err.to_string());
        }
        let owner = serde_json::from_slice::<OwnerMetadata>(&bytes).ok();
        match file.try_lock() {
            Ok(()) => {
                let _ = file.unlock();
                LockProbeState::NotHeld(owner)
            }
            Err(TryLockError::WouldBlock) => LockProbeState::Held(owner),
            Err(TryLockError::Error(err)) => LockProbeState::UntrustedOrUnreadable(err.to_string()),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn exclusive_lock_reports_held_until_dropped() {
        let tmp = tempdir().unwrap();
        let lock_path = tmp.path().join("owner.lock");
        let meta = current_owner_metadata(Uuid::new_v4());

        let guard = ExclusiveFileLock::acquire(&lock_path, &meta).unwrap();
        assert_eq!(
            probe_lock_file(&lock_path),
            LockProbeState::Held(Some(meta.clone()))
        );
        assert!(ExclusiveFileLock::acquire(&lock_path, &meta).is_err());

        drop(guard);
        assert_eq!(
            probe_lock_file(&lock_path),
            LockProbeState::NotHeld(Some(meta))
        );
    }

    #[cfg(windows)]
    #[test]
    fn birth_time_distinguishes_live_process_from_mismatched_birth_time() {
        let meta = current_owner_metadata(Uuid::new_v4());
        assert!(meta.process_birth_time_100ns != 0);
        assert!(is_owner_process_alive(&meta));

        let mut reused = meta;
        reused.process_birth_time_100ns = reused.process_birth_time_100ns.saturating_add(1);
        assert!(!is_owner_process_alive(&reused));
    }
}
