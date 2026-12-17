//! Handle-anchored Windows filesystem verification preventing symlink/junction TOCTOU.

use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::{size_of, zeroed};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS, GetLastError, HANDLE,
};
use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_FILE_OBJECT};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION, AclSizeInformation,
    CreateWellKnownSid, DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetAclInformation,
    GetTokenInformation, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    SECURITY_MAX_SID_SIZE, TOKEN_INFORMATION_CLASS, TOKEN_OWNER, TOKEN_QUERY, TOKEN_USER,
    TokenOwner, TokenUser, WinBuiltinAdministratorsSid, WinLocalSystemSid,
};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, CreateFileW, FILE_ATTRIBUTE_DIRECTORY,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TYPE_DISK,
    GetFileInformationByHandle, GetFileType, OPEN_EXISTING, READ_CONTROL, WRITE_DAC,
};
use windows_sys::Win32::System::SystemServices::{
    ACCESS_ALLOWED_ACE_TYPE, ACCESS_ALLOWED_CALLBACK_ACE_TYPE,
    ACCESS_ALLOWED_CALLBACK_OBJECT_ACE_TYPE, ACCESS_ALLOWED_OBJECT_ACE_TYPE,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use super::handle::{LocalAllocPtr, OwnedHandle, to_wide_null};

/// Opens an existing directory without traversing reparse points and verifies that the handle
/// refers to a non-reparse directory owned by the current user token.
pub fn open_directory_no_reparse_owned(
    path: &Path,
    desired_access: u32,
) -> io::Result<OwnedHandle> {
    let wide = to_wide_null(&path.to_string_lossy());
    // SAFETY: `wide` is NUL-terminated UTF-16; `FILE_FLAG_OPEN_REPARSE_POINT` prevents opening
    // the reparse target if `path` is a junction or symlink.
    let raw = unsafe {
        CreateFileW(
            wide.as_ptr(),
            desired_access,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            null_mut(),
        )
    };
    let handle = OwnedHandle::from_raw(raw).ok_or_else(io::Error::last_os_error)?;

    // SAFETY: `info` is a plain C struct safe to zero-initialize.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { zeroed() };
    // SAFETY: `handle` is an open directory handle and `info` is valid for writes.
    let ok = unsafe { GetFileInformationByHandle(handle.as_raw(), &raw mut info) };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }

    if (info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "refusing reparse point / junction directory: {}",
                path.display()
            ),
        ));
    }
    if (info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "expected directory, found non-directory: {}",
                path.display()
            ),
        ));
    }

    verify_handle_owned_by_current_user(&handle, path)?;
    Ok(handle)
}

/// Verifies an existing directory handle with `READ_CONTROL` without following reparse points.
pub fn verify_directory_no_reparse_owned(path: &Path) -> io::Result<OwnedHandle> {
    open_directory_no_reparse_owned(path, READ_CONTROL)
}

/// Verifies an existing directory handle is non-reparse, owned by the current user, and has a
/// restrictive DACL permitting only the current user/owner, `LocalSystem`, and `Administrators`.
pub fn verify_private_directory_no_reparse_owned(path: &Path) -> io::Result<OwnedHandle> {
    let handle = open_directory_no_reparse_owned(path, READ_CONTROL)?;
    let mut dacl: *mut ACL = null_mut();
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();

    // SAFETY: `handle` is opened with `READ_CONTROL`; `dacl` and `sd` receive valid pointers
    // when `GetSecurityInfo` returns `ERROR_SUCCESS`. `_sd_guard` frees `sd` via `LocalFree`.
    let status = unsafe {
        GetSecurityInfo(
            handle.as_raw(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &raw mut dacl,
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
    if dacl.is_null() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("directory {} has null DACL (unrestricted)", path.display()),
        ));
    }

    // SAFETY: `ACL_SIZE_INFORMATION` is a plain C struct safe to zero-initialize.
    let mut size_info: ACL_SIZE_INFORMATION = unsafe { zeroed() };
    let size_len = u32::try_from(size_of::<ACL_SIZE_INFORMATION>()).unwrap_or(12);
    // SAFETY: `dacl` is a non-null ACL owned by `_sd_guard` and `size_info` is valid for writes.
    let ok = unsafe {
        GetAclInformation(
            dacl.cast_const(),
            (&raw mut size_info).cast::<c_void>(),
            size_len,
            AclSizeInformation,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }

    let allowed = query_private_dir_allowed_sids()?;
    let allowed_ptrs = allowed.sid_ptrs();

    for idx in 0..size_info.AceCount {
        let mut ace_ptr: *mut c_void = null_mut();
        // SAFETY: `idx < size_info.AceCount` and `dacl` is valid for `_sd_guard`'s lifetime.
        let got = unsafe { GetAce(dacl.cast_const(), idx, &raw mut ace_ptr) };
        if got == 0 || ace_ptr.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `ace_ptr` points to a valid Win32 ACE beginning with `ACE_HEADER`.
        let header = unsafe { std::ptr::read_unaligned(ace_ptr.cast::<ACE_HEADER>()) };
        let ace_type = u32::from(header.AceType);

        if ace_type == ACCESS_ALLOWED_ACE_TYPE {
            // SAFETY: `ace_ptr` is an `ACCESS_ALLOWED_ACE` whose `SidStart` starts the SID.
            let sid_ptr = unsafe {
                std::ptr::addr_of!((*ace_ptr.cast::<ACCESS_ALLOWED_ACE>()).SidStart)
                    .cast_mut()
                    .cast::<c_void>()
            };
            let is_allowed = allowed_ptrs
                .iter()
                // SAFETY: `sid_ptr` is inside the valid ACE and `allowed_sid` points into `allowed`.
                .any(|&allowed_sid| unsafe { EqualSid(sid_ptr, allowed_sid) } != 0);
            if !is_allowed {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!(
                        "directory {} has unapproved allow ACE in DACL",
                        path.display()
                    ),
                ));
            }
        } else if matches!(
            ace_type,
            ACCESS_ALLOWED_OBJECT_ACE_TYPE
                | ACCESS_ALLOWED_CALLBACK_ACE_TYPE
                | ACCESS_ALLOWED_CALLBACK_OBJECT_ACE_TYPE
        ) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "directory {} contains unsupported allow ACE type {ace_type}",
                    path.display()
                ),
            ));
        }
    }

    Ok(handle)
}

/// Opens a verified non-reparse, current-user-owned directory handle for DACL modification.
pub fn open_directory_handle_for_dacl(path: &Path) -> io::Result<OwnedHandle> {
    open_directory_no_reparse_owned(path, READ_CONTROL | WRITE_DAC)
}

/// Verifies that an open `File` handle backs an on-disk regular file (not a pipe, device,
/// directory, or reparse point).
pub fn verify_regular_file_handle(file: &File, path: &Path) -> io::Result<()> {
    let raw = file.as_raw_handle() as HANDLE;
    // SAFETY: `raw` is a live file handle owned by `file`.
    let file_type = unsafe { GetFileType(raw) };
    if file_type != FILE_TYPE_DISK {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "refusing non-disk file handle (type {file_type}): {}",
                path.display()
            ),
        ));
    }

    // SAFETY: `info` is a plain C struct safe to zero-initialize.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { zeroed() };
    // SAFETY: `raw` is a live handle and `info` is valid for writes.
    let ok = unsafe { GetFileInformationByHandle(raw, &raw mut info) };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    if (info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("refusing reparse point / symlink file: {}", path.display()),
        ));
    }
    if (info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("expected regular file, found directory: {}", path.display()),
        ));
    }

    Ok(())
}

/// Opens an existing regular file without following reparse points and verifies its handle.
pub fn open_regular_file_no_follow(path: &Path, deny_write_share: bool) -> io::Result<File> {
    let share = if deny_write_share {
        FILE_SHARE_READ
    } else {
        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE
    };
    let file = OpenOptions::new()
        .read(true)
        .share_mode(share)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    verify_regular_file_handle(&file, path)?;
    Ok(file)
}

/// Creates a brand-new regular file exclusively without following reparse points.
pub fn create_new_file_no_follow(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    verify_regular_file_handle(&file, path)?;
    Ok(file)
}

pub(crate) struct PrivateDirAllowedSids {
    user_buf: Vec<u8>,
    owner_buf: Option<Vec<u8>>,
    system_sid: [u8; SECURITY_MAX_SID_SIZE as usize],
    admins_sid: [u8; SECURITY_MAX_SID_SIZE as usize],
}

impl PrivateDirAllowedSids {
    pub(crate) fn sid_ptrs(&self) -> Vec<PSID> {
        let mut ptrs = Vec::with_capacity(4);
        if let Some(user_sid) = extract_token_user_sid(&self.user_buf) {
            ptrs.push(user_sid);
        }
        if let Some(owner_buf) = &self.owner_buf
            && let Some(owner_sid) = extract_token_owner_sid(owner_buf)
            && !ptrs
                .iter()
                // SAFETY: Both `owner_sid` and existing `p` are valid SIDs for `self`'s lifetime.
                .any(|&p| unsafe { EqualSid(p, owner_sid) } != 0)
        {
            ptrs.push(owner_sid);
        }
        let sys_ptr = self.system_sid.as_ptr().cast_mut().cast::<c_void>();
        // SAFETY: `sys_ptr` and existing `p` are valid SIDs.
        if !ptrs.iter().any(|&p| unsafe { EqualSid(p, sys_ptr) } != 0) {
            ptrs.push(sys_ptr);
        }
        let admins_ptr = self.admins_sid.as_ptr().cast_mut().cast::<c_void>();
        // SAFETY: `admins_ptr` and existing `p` are valid SIDs.
        if !ptrs
            .iter()
            // SAFETY: `admins_ptr` and existing `p` are valid SIDs.
            .any(|&p| unsafe { EqualSid(p, admins_ptr) } != 0)
        {
            ptrs.push(admins_ptr);
        }
        ptrs
    }
}

pub(crate) fn query_current_user_and_owner_sids() -> io::Result<(Vec<u8>, Option<Vec<u8>>)> {
    let mut raw_token: HANDLE = null_mut();
    // SAFETY: `GetCurrentProcess()` returns a pseudo-handle valid for the calling process.
    let ok = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut raw_token) };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    let token = OwnedHandle::from_raw(raw_token).ok_or_else(io::Error::last_os_error)?;

    let user_buf = query_token_info(token.as_raw(), TokenUser)?;
    if user_buf.len() < size_of::<TOKEN_USER>() {
        return Err(io::Error::other("TokenUser buffer too small"));
    }

    let owner_buf = match query_token_info(token.as_raw(), TokenOwner) {
        Ok(buf) if buf.len() >= size_of::<TOKEN_OWNER>() => Some(buf),
        _ => None,
    };

    Ok((user_buf, owner_buf))
}

pub(crate) fn query_private_dir_allowed_sids() -> io::Result<PrivateDirAllowedSids> {
    let (user_buf, owner_buf) = query_current_user_and_owner_sids()?;
    let mut system_sid = [0u8; SECURITY_MAX_SID_SIZE as usize];
    let mut system_len = u32::try_from(system_sid.len()).unwrap_or(68);
    // SAFETY: `system_sid` has `SECURITY_MAX_SID_SIZE` bytes for `WinLocalSystemSid`.
    let sys_ok = unsafe {
        CreateWellKnownSid(
            WinLocalSystemSid,
            null_mut(),
            system_sid.as_mut_ptr().cast(),
            &raw mut system_len,
        )
    };
    if sys_ok == 0 {
        return Err(io::Error::last_os_error());
    }

    let mut admins_sid = [0u8; SECURITY_MAX_SID_SIZE as usize];
    let mut admins_len = u32::try_from(admins_sid.len()).unwrap_or(68);
    // SAFETY: `admins_sid` has `SECURITY_MAX_SID_SIZE` bytes for `WinBuiltinAdministratorsSid`.
    let admins_ok = unsafe {
        CreateWellKnownSid(
            WinBuiltinAdministratorsSid,
            null_mut(),
            admins_sid.as_mut_ptr().cast(),
            &raw mut admins_len,
        )
    };
    if admins_ok == 0 {
        return Err(io::Error::last_os_error());
    }

    Ok(PrivateDirAllowedSids {
        user_buf,
        owner_buf,
        system_sid,
        admins_sid,
    })
}

fn extract_token_user_sid(user_buf: &[u8]) -> Option<PSID> {
    if user_buf.len() < size_of::<TOKEN_USER>() {
        return None;
    }
    // SAFETY: `user_buf` is at least `size_of::<TOKEN_USER>()` bytes; inner SID pointer points into `user_buf`.
    let token_user = unsafe { std::ptr::read_unaligned(user_buf.as_ptr().cast::<TOKEN_USER>()) };
    (!token_user.User.Sid.is_null()).then_some(token_user.User.Sid)
}

fn extract_token_owner_sid(owner_buf: &[u8]) -> Option<PSID> {
    if owner_buf.len() < size_of::<TOKEN_OWNER>() {
        return None;
    }
    // SAFETY: `owner_buf` is at least `size_of::<TOKEN_OWNER>()` bytes; inner SID pointer points into `owner_buf`.
    let token_owner = unsafe { std::ptr::read_unaligned(owner_buf.as_ptr().cast::<TOKEN_OWNER>()) };
    (!token_owner.Owner.is_null()).then_some(token_owner.Owner)
}

fn verify_handle_owned_by_current_user(handle: &OwnedHandle, path: &Path) -> io::Result<()> {
    let mut owner_sid: PSID = null_mut();
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: `handle` is an open object handle with `READ_CONTROL`; `owner_sid` and `sd` receive
    // pointers valid until `_sd_guard` frees `sd` via `LocalFree`.
    let status = unsafe {
        GetSecurityInfo(
            handle.as_raw(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &raw mut owner_sid,
            null_mut(),
            null_mut(),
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
    if owner_sid.is_null() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("directory {} has null owner SID", path.display()),
        ));
    }

    let (user_buf, owner_buf) = query_current_user_and_owner_sids()?;
    if let Some(user_sid) = extract_token_user_sid(&user_buf) {
        // SAFETY: Both `owner_sid` (backed by `_sd_guard`) and `user_sid` (backed by `user_buf`) are valid SIDs.
        if unsafe { EqualSid(owner_sid, user_sid) } != 0 {
            return Ok(());
        }
    }

    if let Some(owner_buf) = &owner_buf
        && let Some(tok_owner_sid) = extract_token_owner_sid(owner_buf)
    {
        // SAFETY: Both `owner_sid` and `tok_owner_sid` are valid SIDs.
        if unsafe { EqualSid(owner_sid, tok_owner_sid) } != 0 {
            return Ok(());
        }
    }

    Err(io::Error::new(
        io::ErrorKind::PermissionDenied,
        format!(
            "directory {} is not owned by the current user",
            path.display()
        ),
    ))
}

fn query_token_info(token: HANDLE, class: TOKEN_INFORMATION_CLASS) -> io::Result<Vec<u8>> {
    let mut needed: u32 = 0;
    // SAFETY: Query required buffer length with null output buffer.
    let _ = unsafe { GetTokenInformation(token, class, null_mut(), 0, &raw mut needed) };
    // SAFETY: Immediately inspect `GetLastError` after `GetTokenInformation`.
    let last_err = unsafe { GetLastError() };
    if last_err != ERROR_INSUFFICIENT_BUFFER || needed == 0 {
        return Err(io::Error::from_raw_os_error(
            i32::try_from(last_err).unwrap_or(5),
        ));
    }
    let mut buf = vec![0u8; usize::try_from(needed).unwrap_or(256)];
    let mut actual: u32 = 0;
    // SAFETY: `buf` has capacity `needed` bytes for `GetTokenInformation`.
    let ok = unsafe {
        GetTokenInformation(
            token,
            class,
            buf.as_mut_ptr().cast::<c_void>(),
            needed,
            &raw mut actual,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(buf)
}
