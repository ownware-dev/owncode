//! Scoped NTFS DACL grants on OwnCode-owned per-task staging directories only.

use std::ffi::c_void;
use std::io;
use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::Security::Authorization::{
    EXPLICIT_ACCESS_W, GRANT_ACCESS, GetSecurityInfo, NO_MULTIPLE_TRUSTEE, SE_FILE_OBJECT,
    SetEntriesInAclW, SetSecurityInfo, TRUSTEE_IS_SID, TRUSTEE_IS_UNKNOWN,
    TRUSTEE_IS_WELL_KNOWN_GROUP, TRUSTEE_W,
};
use windows_sys::Win32::Security::{
    ACL, DACL_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
    SUB_CONTAINERS_AND_OBJECTS_INHERIT,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_ALL_ACCESS, FILE_DELETE_CHILD, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ,
    FILE_GENERIC_WRITE,
};

use super::fs_safe::{open_directory_handle_for_dacl, query_private_dir_allowed_sids};
use super::handle::LocalAllocPtr;

/// Least-privilege access mask for writable task directories (`scratch` / `home`).
/// Explicitly omits `WRITE_DAC` and `WRITE_OWNER` so contained children cannot lock out cleanup.
pub const WRITABLE_APPCONTAINER_ACCESS_MASK: u32 =
    FILE_GENERIC_READ | FILE_GENERIC_WRITE | FILE_GENERIC_EXECUTE | DELETE | FILE_DELETE_CHILD;

/// Least-privilege access mask for immutable task input directories (`input`).
pub const READONLY_APPCONTAINER_ACCESS_MASK: u32 = FILE_GENERIC_READ | FILE_GENERIC_EXECUTE;

/// Grants `sid` either read+execute (`writable == false`) or scoped read+write+delete
/// (`writable == true`, excluding `WRITE_DAC`/`WRITE_OWNER`) inherited by child objects on an
/// OwnCode-created non-reparse directory via handle-based `GetSecurityInfo` / `SetSecurityInfo`.
///
/// # Safety
/// `sid` must be a valid non-null Win32 SID pointer (`PSID`).
pub unsafe fn grant_sid_directory_access(
    path: &Path,
    sid: *mut c_void,
    writable: bool,
) -> io::Result<()> {
    let dir_handle = open_directory_handle_for_dacl(path)?;
    let mut old_dacl: *mut ACL = null_mut();
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();

    // SAFETY: `dir_handle` is a verified directory handle opened with `READ_CONTROL | WRITE_DAC`;
    // `old_dacl` and `sd` receive valid pointers when `GetSecurityInfo` returns `ERROR_SUCCESS`.
    let status = unsafe {
        GetSecurityInfo(
            dir_handle.as_raw(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &raw mut old_dacl,
            null_mut(),
            &raw mut sd,
        )
    };
    let _sd_guard = LocalAllocPtr(sd);
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(
            i32::try_from(status).unwrap_or(5),
        ));
    }

    let access_mask = if writable {
        WRITABLE_APPCONTAINER_ACCESS_MASK
    } else {
        READONLY_APPCONTAINER_ACCESS_MASK
    };

    let ea = EXPLICIT_ACCESS_W {
        grfAccessPermissions: access_mask,
        grfAccessMode: GRANT_ACCESS,
        grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
        Trustee: TRUSTEE_W {
            pMultipleTrustee: null_mut(),
            MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
            TrusteeForm: TRUSTEE_IS_SID,
            TrusteeType: TRUSTEE_IS_WELL_KNOWN_GROUP,
            ptstrName: sid.cast(),
        },
    };

    let mut new_dacl: *mut ACL = null_mut();
    // SAFETY: `ea` points to a valid `EXPLICIT_ACCESS_W` containing a valid SID; `old_dacl` may be null.
    let acl_status = unsafe { SetEntriesInAclW(1, &raw const ea, old_dacl, &raw mut new_dacl) };
    let _new_dacl_guard = LocalAllocPtr(new_dacl.cast());
    if acl_status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(
            i32::try_from(acl_status).unwrap_or(5),
        ));
    }

    // SAFETY: `dir_handle` and `new_dacl` are valid for the duration of `SetSecurityInfo`.
    let set_status = unsafe {
        SetSecurityInfo(
            dir_handle.as_raw(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            new_dacl,
            null(),
        )
    };
    if set_status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(
            i32::try_from(set_status).unwrap_or(5),
        ));
    }

    Ok(())
}

/// Replaces a directory's DACL with a protected user-only DACL (current user/owner,
/// `LocalSystem`, and `Administrators`), stripping inherited ACEs from parent directories.
pub fn harden_private_directory_dacl(path: &Path) -> io::Result<()> {
    let dir_handle = open_directory_handle_for_dacl(path)?;
    let allowed = query_private_dir_allowed_sids()?;
    let sid_ptrs = allowed.sid_ptrs();

    let entries: Vec<EXPLICIT_ACCESS_W> = sid_ptrs
        .into_iter()
        .map(|sid| EXPLICIT_ACCESS_W {
            grfAccessPermissions: FILE_ALL_ACCESS,
            grfAccessMode: GRANT_ACCESS,
            grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
            Trustee: TRUSTEE_W {
                pMultipleTrustee: null_mut(),
                MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
                TrusteeForm: TRUSTEE_IS_SID,
                TrusteeType: TRUSTEE_IS_UNKNOWN,
                ptstrName: sid.cast(),
            },
        })
        .collect();

    let entry_count = u32::try_from(entries.len()).unwrap_or(0);
    let mut new_dacl: *mut ACL = null_mut();
    // SAFETY: `entries` holds `entry_count` valid `EXPLICIT_ACCESS_W` entries pointing to SIDs
    // backed by `allowed`; passing null `old_dacl` creates a fresh minimal DACL.
    let acl_status =
        unsafe { SetEntriesInAclW(entry_count, entries.as_ptr(), null(), &raw mut new_dacl) };
    let _new_dacl_guard = LocalAllocPtr(new_dacl.cast());
    if acl_status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(
            i32::try_from(acl_status).unwrap_or(5),
        ));
    }

    // SAFETY: `dir_handle` and `new_dacl` are valid; `PROTECTED_DACL_SECURITY_INFORMATION`
    // prevents unapproved ACE inheritance from parent directories (such as `%TEMP%`).
    let set_status = unsafe {
        SetSecurityInfo(
            dir_handle.as_raw(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            new_dacl,
            null(),
        )
    };
    if set_status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(
            i32::try_from(set_status).unwrap_or(5),
        ));
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use tempfile::tempdir;
    use windows_sys::Win32::Security::{CreateWellKnownSid, SECURITY_MAX_SID_SIZE, WinWorldSid};
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_APPEND_DATA, FILE_WRITE_ATTRIBUTES, FILE_WRITE_DATA, FILE_WRITE_EA, WRITE_DAC,
        WRITE_OWNER,
    };

    const CREATE_NO_WINDOW_FLAG: u32 = 0x0800_0000;

    #[test]
    fn access_masks_omit_write_dac_and_write_owner() {
        assert_eq!(
            WRITABLE_APPCONTAINER_ACCESS_MASK & (WRITE_DAC | WRITE_OWNER),
            0
        );
        assert_eq!(
            READONLY_APPCONTAINER_ACCESS_MASK
                & (WRITE_DAC
                    | WRITE_OWNER
                    | FILE_WRITE_DATA
                    | FILE_APPEND_DATA
                    | FILE_WRITE_EA
                    | FILE_WRITE_ATTRIBUTES
                    | DELETE
                    | FILE_DELETE_CHILD),
            0
        );
    }

    #[test]
    fn rejects_ntfs_junction_without_modifying_target() {
        let tmp = tempdir().unwrap();
        let target = tmp.path().join("external_victim");
        let junction = tmp.path().join("junction_dir");
        fs::create_dir_all(&target).unwrap();

        let status = Command::new("cmd")
            .args([
                "/C",
                "mklink",
                "/J",
                &junction.to_string_lossy(),
                &target.to_string_lossy(),
            ])
            .creation_flags(CREATE_NO_WINDOW_FLAG)
            .status()
            .unwrap();
        assert!(status.success(), "mklink /J failed: {status}");

        let mut sid_buf = [0u8; SECURITY_MAX_SID_SIZE as usize];
        let mut sid_len = u32::try_from(sid_buf.len()).unwrap();
        // SAFETY: `sid_buf` has `SECURITY_MAX_SID_SIZE` capacity for `WinWorldSid`.
        let ok = unsafe {
            CreateWellKnownSid(
                WinWorldSid,
                null_mut(),
                sid_buf.as_mut_ptr().cast(),
                &raw mut sid_len,
            )
        };
        assert_ne!(ok, 0);

        // SAFETY: `sid_buf` holds a valid initialized Win32 SID.
        let err = unsafe {
            grant_sid_directory_access(&junction, sid_buf.as_mut_ptr().cast(), true).unwrap_err()
        };
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
    }

    #[test]
    fn preexisting_dir_with_world_acl_is_rejected_by_private_state_root() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("insecure_state");
        fs::create_dir_all(&state_root).unwrap();

        let mut world_sid = [0u8; SECURITY_MAX_SID_SIZE as usize];
        let mut sid_len = u32::try_from(world_sid.len()).unwrap();
        // SAFETY: `world_sid` has `SECURITY_MAX_SID_SIZE` capacity for `WinWorldSid`.
        let ok = unsafe {
            CreateWellKnownSid(
                WinWorldSid,
                null_mut(),
                world_sid.as_mut_ptr().cast(),
                &raw mut sid_len,
            )
        };
        assert_ne!(ok, 0);

        // SAFETY: `world_sid` holds a valid initialized Win32 SID.
        unsafe {
            grant_sid_directory_access(&state_root, world_sid.as_mut_ptr().cast(), true).unwrap();
        }

        let err = crate::state_root::ensure_private_state_root(&state_root).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
    }
}
