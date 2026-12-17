//! Private per-profile launcher state root resolution, creation, and ACL verification.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Default profile identifier used when the runtime or CLI does not target a named profile.
pub const DEFAULT_PROFILE_ID: &str = "default";

const RESERVED_WINDOWS_DEVICE_NAMES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Validates that `profile_id` is a safe single-segment identifier (`[A-Za-z0-9_-]{1,64}`).
pub fn validate_profile_id(profile_id: &str) -> io::Result<()> {
    if profile_id.is_empty() || profile_id.len() > 64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "profile_id must be between 1 and 64 ASCII characters",
        ));
    }
    if !profile_id
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("profile_id {profile_id:?} contains disallowed characters"),
        ));
    }
    if RESERVED_WINDOWS_DEVICE_NAMES
        .iter()
        .any(|reserved| profile_id.eq_ignore_ascii_case(reserved))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("profile_id {profile_id:?} is a reserved Windows device name"),
        ));
    }
    Ok(())
}

/// Resolves the private per-profile launcher state root (`%LOCALAPPDATA%\OwnCode\profiles\<profile_id>\launcher`
/// on Windows, `$XDG_STATE_HOME` / `$XDG_DATA_HOME` on Unix), failing closed rather than falling back to `%TEMP%`.
pub fn default_profile_state_root(profile_id: &str) -> io::Result<PathBuf> {
    validate_profile_id(profile_id)?;

    #[cfg(windows)]
    {
        resolve_profile_state_root_from_env_windows(
            profile_id,
            std::env::var_os("LOCALAPPDATA").as_deref(),
            std::env::var_os("USERPROFILE").as_deref(),
        )
    }

    #[cfg(not(windows))]
    {
        resolve_profile_state_root_from_env_unix(
            profile_id,
            std::env::var_os("XDG_STATE_HOME").as_deref(),
            std::env::var_os("XDG_DATA_HOME").as_deref(),
            std::env::var_os("HOME").as_deref(),
        )
    }
}

#[cfg(any(windows, test))]
fn resolve_profile_state_root_from_env_windows(
    profile_id: &str,
    local_app_data: Option<&std::ffi::OsStr>,
    user_profile: Option<&std::ffi::OsStr>,
) -> io::Result<PathBuf> {
    validate_profile_id(profile_id)?;

    let base = non_empty_absolute_dir(local_app_data)
        .or_else(|| non_empty_absolute_dir(user_profile).map(|p| p.join("AppData").join("Local")))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "cannot resolve private Windows launcher state root: LOCALAPPDATA and USERPROFILE are unset or relative",
            )
        })?;

    Ok(base
        .join("OwnCode")
        .join("profiles")
        .join(profile_id)
        .join("launcher"))
}

#[cfg(any(not(windows), test))]
fn resolve_profile_state_root_from_env_unix(
    profile_id: &str,
    xdg_state_home: Option<&std::ffi::OsStr>,
    xdg_data_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> io::Result<PathBuf> {
    validate_profile_id(profile_id)?;

    let base = non_empty_absolute_dir(xdg_state_home)
        .or_else(|| non_empty_absolute_dir(xdg_data_home))
        .or_else(|| non_empty_absolute_dir(home).map(|p| p.join(".local").join("state")))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "cannot resolve private Unix launcher state root: XDG_STATE_HOME, XDG_DATA_HOME, and HOME are unset or relative",
            )
        })?;

    Ok(base
        .join("owncode")
        .join("profiles")
        .join(profile_id)
        .join("launcher"))
}

fn non_empty_absolute_dir(raw: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    let raw = raw?;
    if raw.is_empty() {
        return None;
    }
    let candidate = PathBuf::from(raw);
    candidate.is_absolute().then_some(candidate)
}

/// Ensures `state_root` exists as a private, non-reparse, user-owned directory with restrictive
/// user-only permissions (protected user/SYSTEM/Admins DACL on Windows, `0700` on Unix).
///
/// If `state_root` already exists, its permissions are verified strictly without silently
/// overwriting an insecure pre-existing directory's ACL.
pub fn ensure_private_state_root(state_root: &Path) -> io::Result<()> {
    reject_unsafe_state_root_path(state_root)?;

    match fs::symlink_metadata(state_root) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            if let Some(parent) = state_root.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            match fs::create_dir(state_root) {
                Ok(()) => apply_private_directory_permissions(state_root)?,
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
                Err(err) => return Err(err),
            }
        }
        Err(err) => return Err(err),
        Ok(_) => {}
    }

    verify_private_directory(state_root)
}

/// Creates a direct child directory beneath an already-verified private root and verifies its
/// ownership, non-reparse status, and restrictive permissions.
pub fn ensure_private_subdir(path: &Path) -> io::Result<()> {
    match fs::create_dir(path) {
        Ok(()) => apply_private_directory_permissions(path)?,
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
        Err(err) => return Err(err),
    }

    verify_private_directory(path)
}

/// Verifies that `path` is an existing non-reparse directory owned by the current user with
/// restrictive user-only permissions.
pub fn verify_private_directory(path: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        let _handle = crate::windows::fs_safe::verify_private_directory_no_reparse_owned(path)?;
        Ok(())
    }

    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;

        let meta = fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("expected non-symlink directory: {}", path.display()),
            ));
        }
        let mode = meta.permissions().mode();
        if (mode & 0o077) != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "directory {} has overly permissive mode {:04o}",
                    path.display(),
                    mode & 0o777
                ),
            ));
        }
        Ok(())
    }
}

fn apply_private_directory_permissions(path: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        crate::windows::acl::harden_private_directory_dacl(path)
    }

    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;

        let meta = fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("expected non-symlink directory: {}", path.display()),
            ));
        }
        let mut perms = meta.permissions();
        perms.set_mode(0o700);
        fs::set_permissions(path, perms)
    }
}

fn reject_unsafe_state_root_path(path: &Path) -> io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "state_root path must not be empty",
        ));
    }
    if path
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("state_root must not contain '..': {}", path.display()),
        ));
    }
    Ok(())
}

/// Strips the Windows `\\?\` verbatim path prefix (`\\?\UNC\...` -> `\\...`) when present.
pub(crate) fn strip_windows_verbatim_prefix(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};

        let units: Vec<u16> = path.as_os_str().encode_wide().collect();
        let verbatim_prefix: [u16; 4] = [92, 92, 63, 92]; // `\\?\`
        if let Some(rest) = units.strip_prefix(&verbatim_prefix) {
            let unc_prefix: [u16; 4] = [85, 78, 67, 92]; // `UNC\`
            if let Some(unc_tail) = rest.strip_prefix(&unc_prefix) {
                let mut rebuilt = vec![92u16, 92u16]; // `\\`
                rebuilt.extend_from_slice(unc_tail);
                return PathBuf::from(OsString::from_wide(&rebuilt));
            }
            return PathBuf::from(OsString::from_wide(rest));
        }
        path.to_path_buf()
    }

    #[cfg(not(windows))]
    {
        let _ = OsString::new();
        path.to_path_buf()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn default_profile_state_root_resolves_outside_temp() {
        let root = default_profile_state_root(DEFAULT_PROFILE_ID).unwrap();
        let temp = std::env::temp_dir();
        assert!(!root.starts_with(&temp));

        #[cfg(windows)]
        assert!(
            root.ends_with(
                Path::new("OwnCode")
                    .join("profiles")
                    .join("default")
                    .join("launcher")
            )
        );
        #[cfg(not(windows))]
        assert!(
            root.ends_with(
                Path::new("owncode")
                    .join("profiles")
                    .join("default")
                    .join("launcher")
            )
        );
    }

    #[test]
    fn profile_id_validation_rejects_traversal_and_reserved_names() {
        assert!(validate_profile_id("default").is_ok());
        assert!(validate_profile_id("work_profile-01").is_ok());

        for bad in ["", "../escape", "a/b", "a\\b", "CON", "nul", "com1", "a.b"] {
            assert!(
                validate_profile_id(bad).is_err(),
                "expected profile_id {bad:?} to be rejected"
            );
        }
    }

    #[test]
    fn resolver_fails_closed_when_env_missing_or_relative() {
        let err_win =
            resolve_profile_state_root_from_env_windows("default", None, None).unwrap_err();
        assert_eq!(err_win.kind(), io::ErrorKind::NotFound);

        let err_rel = resolve_profile_state_root_from_env_windows(
            "default",
            Some(OsStr::new("relative\\dir")),
            Some(OsStr::new("")),
        )
        .unwrap_err();
        assert_eq!(err_rel.kind(), io::ErrorKind::NotFound);

        let err_unix =
            resolve_profile_state_root_from_env_unix("default", None, None, None).unwrap_err();
        assert_eq!(err_unix.kind(), io::ErrorKind::NotFound);
    }
}
