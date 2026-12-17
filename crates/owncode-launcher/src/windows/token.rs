//! Pre-resume Win32 process token verification (AppContainer flag, SID match, Low Integrity).

use std::ffi::c_void;
use std::io;
use std::mem::size_of;
use std::ptr::null_mut;

use owncode_core::{DenialCode, IsolationDenial};
use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, GetLastError, HANDLE};
use windows_sys::Win32::Security::{
    EqualSid, GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation,
    TOKEN_APPCONTAINER_INFORMATION, TOKEN_GROUPS, TOKEN_INFORMATION_CLASS, TOKEN_MANDATORY_LABEL,
    TOKEN_QUERY, TokenAppContainerSid, TokenCapabilities, TokenIntegrityLevel, TokenIsAppContainer,
};
use windows_sys::Win32::System::SystemServices::SECURITY_MANDATORY_LOW_RID;
use windows_sys::Win32::System::Threading::OpenProcessToken;

use super::handle::OwnedHandle;

/// Verifies on a suspended child process that its token is an AppContainer matching
/// `expected_sid` at Low Integrity (`SECURITY_MANDATORY_LOW_RID`).
///
/// # Safety
/// `expected_sid` must be a valid non-null Win32 SID pointer (`PSID`).
pub unsafe fn verify_appcontainer_token(
    process_handle: &OwnedHandle,
    expected_sid: *mut c_void,
) -> Result<(), IsolationDenial> {
    let mut raw_token: HANDLE = null_mut();
    // SAFETY: `process_handle` is a valid suspended process handle.
    let ok = unsafe { OpenProcessToken(process_handle.as_raw(), TOKEN_QUERY, &raw mut raw_token) };
    if ok == 0 {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            format!("OpenProcessToken failed: {}", io::Error::last_os_error()),
        ));
    }
    let token = OwnedHandle::from_raw(raw_token).ok_or_else(|| {
        IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "OpenProcessToken returned a null handle",
        )
    })?;

    // 1. Check `TokenIsAppContainer`.
    let mut is_appcontainer: u32 = 0;
    let mut ret_len: u32 = 0;
    let u32_len = u32::try_from(size_of::<u32>()).unwrap_or(4);
    // SAFETY: `is_appcontainer` is a stack `u32` buffer matching `TokenIsAppContainer`.
    let ok = unsafe {
        GetTokenInformation(
            token.as_raw(),
            TokenIsAppContainer,
            (&raw mut is_appcontainer).cast(),
            u32_len,
            &raw mut ret_len,
        )
    };
    if ok == 0 || is_appcontainer == 0 {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "process token is not an AppContainer token",
        ));
    }

    // 2. Check `TokenAppContainerSid` == `expected_sid`.
    let sid_buf = query_token_info_bytes(token.as_raw(), TokenAppContainerSid)?;
    if sid_buf.len() < size_of::<TOKEN_APPCONTAINER_INFORMATION>() {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "TokenAppContainerSid buffer too small",
        ));
    }
    // SAFETY: `sid_buf` has at least `size_of::<TOKEN_APPCONTAINER_INFORMATION>()` bytes and
    // is read via unaligned copy; pointers inside refer into `sid_buf`.
    let info = unsafe {
        std::ptr::read_unaligned(sid_buf.as_ptr().cast::<TOKEN_APPCONTAINER_INFORMATION>())
    };
    if info.TokenAppContainer.is_null() {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "TokenAppContainerSid returned null SID",
        ));
    }
    // SAFETY: Both `info.TokenAppContainer` (inside `sid_buf`) and `expected_sid` are valid SIDs.
    let sids_equal = unsafe { EqualSid(info.TokenAppContainer, expected_sid) };
    if sids_equal == 0 {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "TokenAppContainerSid did not match the provisioned task SID",
        ));
    }

    // 3. Check `TokenIntegrityLevel` <= `SECURITY_MANDATORY_LOW_RID`.
    verify_low_integrity_rid(token.as_raw())?;

    // 4. Verify `TokenCapabilities` has zero granted capabilities.
    let caps_buf = query_token_info_bytes(token.as_raw(), TokenCapabilities)?;
    verify_zero_capabilities_bytes(&caps_buf)?;

    Ok(())
}

fn verify_low_integrity_rid(token: HANDLE) -> Result<(), IsolationDenial> {
    let il_buf = query_token_info_bytes(token, TokenIntegrityLevel)?;
    if il_buf.len() < size_of::<TOKEN_MANDATORY_LABEL>() {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "TokenIntegrityLevel buffer too small",
        ));
    }
    // SAFETY: `il_buf` contains `TOKEN_MANDATORY_LABEL` whose `Label.Sid` points inside `il_buf`.
    let label =
        unsafe { std::ptr::read_unaligned(il_buf.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()) };
    if label.Label.Sid.is_null() {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "TokenIntegrityLevel returned null SID",
        ));
    }
    // SAFETY: `label.Label.Sid` is a valid integrity SID inside `il_buf`.
    let count_ptr = unsafe { GetSidSubAuthorityCount(label.Label.Sid) };
    if count_ptr.is_null() {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "GetSidSubAuthorityCount returned null",
        ));
    }
    // SAFETY: `count_ptr` is non-null and points to the sub-authority count byte.
    let count = unsafe { *count_ptr };
    if count == 0 {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "integrity SID has zero sub-authorities",
        ));
    }
    // SAFETY: `u32::from(count - 1)` is within `[0, count)`.
    let rid_ptr = unsafe { GetSidSubAuthority(label.Label.Sid, u32::from(count - 1)) };
    if rid_ptr.is_null() {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "GetSidSubAuthority returned null",
        ));
    }
    // SAFETY: `rid_ptr` points to the final RID `u32` of the integrity SID.
    let rid = unsafe { *rid_ptr };
    let expected_low_rid = u32::try_from(SECURITY_MANDATORY_LOW_RID).unwrap_or(0x1000);
    if rid > expected_low_rid {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            format!("unexpected integrity RID 0x{rid:x} (expected <= 0x{expected_low_rid:x})"),
        ));
    }
    Ok(())
}

fn verify_zero_capabilities_bytes(caps_buf: &[u8]) -> Result<(), IsolationDenial> {
    const {
        assert!(std::mem::offset_of!(TOKEN_GROUPS, GroupCount) == 0);
    }
    if caps_buf.len() < size_of::<u32>() {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            "TokenCapabilities buffer too small",
        ));
    }
    // SAFETY: `caps_buf` has at least `size_of::<u32>()` bytes and `GroupCount` is at offset 0 of `TOKEN_GROUPS`.
    let group_count = unsafe { std::ptr::read_unaligned(caps_buf.as_ptr().cast::<u32>()) };
    if group_count != 0 {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            format!("AppContainer token has {group_count} unexpected capabilities (expected 0)"),
        ));
    }
    Ok(())
}

fn query_token_info_bytes(
    token: HANDLE,
    class: TOKEN_INFORMATION_CLASS,
) -> Result<Vec<u8>, IsolationDenial> {
    let mut needed: u32 = 0;
    // SAFETY: Querying required buffer length with null buffer and zero length.
    let _ = unsafe { GetTokenInformation(token, class, null_mut(), 0, &raw mut needed) };
    // SAFETY: `GetLastError` is called immediately after `GetTokenInformation`.
    let last_err = unsafe { GetLastError() };
    if last_err != ERROR_INSUFFICIENT_BUFFER || needed == 0 {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            format!("GetTokenInformation size query failed (win32={last_err})"),
        ));
    }

    let mut buf = vec![0u8; usize::try_from(needed).unwrap_or(4096)];
    let mut actual: u32 = 0;
    // SAFETY: `buf` has length `needed` bytes.
    let ok = unsafe {
        GetTokenInformation(
            token,
            class,
            buf.as_mut_ptr().cast(),
            needed,
            &raw mut actual,
        )
    };
    if ok == 0 {
        return Err(IsolationDenial::new(
            DenialCode::TokenVerificationFailed,
            format!("GetTokenInformation failed: {}", io::Error::last_os_error()),
        ));
    }
    Ok(buf)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::mem::{size_of, zeroed};
    use std::ptr::{null, null_mut};
    use uuid::Uuid;
    use windows_sys::Win32::Security::Isolation::{
        CreateAppContainerProfile, DeleteAppContainerProfile,
    };
    use windows_sys::Win32::Security::{
        CreateWellKnownSid, SECURITY_CAPABILITIES, SECURITY_MAX_SID_SIZE, SID_AND_ATTRIBUTES,
        WinCapabilityInternetClientSid,
    };
    use windows_sys::Win32::System::SystemServices::SE_GROUP_ENABLED;
    use windows_sys::Win32::System::Threading::{
        CREATE_NO_WINDOW, CREATE_SUSPENDED, CreateProcessW, DeleteProcThreadAttributeList,
        EXTENDED_STARTUPINFO_PRESENT, InitializeProcThreadAttributeList,
        PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, PROCESS_INFORMATION, STARTUPINFOEXW,
        TerminateProcess, UpdateProcThreadAttribute,
    };

    use super::super::handle::{OwnedSid, build_command_line_wide, to_wide_null};

    #[test]
    fn verify_zero_capabilities_bytes_rejects_short_or_nonzero_counts() {
        assert!(verify_zero_capabilities_bytes(&0u32.to_ne_bytes()).is_ok());
        assert_eq!(
            verify_zero_capabilities_bytes(&[0u8; 3]).unwrap_err().code,
            DenialCode::TokenVerificationFailed
        );
        assert_eq!(
            verify_zero_capabilities_bytes(&1u32.to_ne_bytes())
                .unwrap_err()
                .code,
            DenialCode::TokenVerificationFailed
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn verify_appcontainer_token_rejects_nonzero_capabilities() {
        let profile_name = format!("owncode.test.tokencap.{}", Uuid::new_v4().simple());
        let wide_name = to_wide_null(&profile_name);
        let wide_disp = to_wide_null("OwnCode TokenCap Test");
        let mut raw_sid: *mut c_void = null_mut();
        // SAFETY: Strings are NUL-terminated UTF-16; `raw_sid` receives the allocated profile SID.
        let hr = unsafe {
            CreateAppContainerProfile(
                wide_name.as_ptr(),
                wide_disp.as_ptr(),
                wide_disp.as_ptr(),
                null(),
                0,
                &raw mut raw_sid,
            )
        };
        assert!(
            hr >= 0 && !raw_sid.is_null(),
            "CreateAppContainerProfile failed: 0x{hr:08x}"
        );
        let profile_sid = OwnedSid(raw_sid);

        let mut cap_sid = [0u8; SECURITY_MAX_SID_SIZE as usize];
        let mut cap_len = u32::try_from(cap_sid.len()).unwrap();
        // SAFETY: `cap_sid` has `SECURITY_MAX_SID_SIZE` bytes for `WinCapabilityInternetClientSid`.
        let ok = unsafe {
            CreateWellKnownSid(
                WinCapabilityInternetClientSid,
                null_mut(),
                cap_sid.as_mut_ptr().cast(),
                &raw mut cap_len,
            )
        };
        assert_ne!(ok, 0);

        let mut cap_entry = SID_AND_ATTRIBUTES {
            Sid: cap_sid.as_mut_ptr().cast(),
            Attributes: u32::try_from(SE_GROUP_ENABLED).unwrap(),
        };
        let sec_caps = SECURITY_CAPABILITIES {
            AppContainerSid: profile_sid.0,
            Capabilities: &raw mut cap_entry,
            CapabilityCount: 1,
            Reserved: 0,
        };

        let mut attr_size: usize = 0;
        // SAFETY: Size query for a 1-entry `PROC_THREAD_ATTRIBUTE_LIST`.
        let _ = unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &raw mut attr_size) };
        let mut attr_storage = vec![0usize; attr_size.div_ceil(size_of::<usize>())];
        // SAFETY: `attr_storage` is aligned and sized for `attr_size` bytes.
        let ok = unsafe {
            InitializeProcThreadAttributeList(
                attr_storage.as_mut_ptr().cast(),
                1,
                0,
                &raw mut attr_size,
            )
        };
        assert_ne!(ok, 0);

        // SAFETY: `sec_caps` stays live until after `CreateProcessW`.
        let ok = unsafe {
            UpdateProcThreadAttribute(
                attr_storage.as_mut_ptr().cast(),
                0,
                usize::try_from(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES).unwrap(),
                (&raw const sec_caps).cast(),
                size_of::<SECURITY_CAPABILITIES>(),
                null_mut(),
                null(),
            )
        };
        assert_ne!(ok, 0);

        let exe = std::env::current_exe().unwrap();
        let exe_str = exe.to_string_lossy();
        let app_wide = to_wide_null(&exe_str);
        let mut cmd_wide = build_command_line_wide(&exe_str, &[]);
        // SAFETY: Plain Win32 structs safe to zero-initialize.
        let mut si: STARTUPINFOEXW = unsafe { zeroed() };
        si.StartupInfo.cb = u32::try_from(size_of::<STARTUPINFOEXW>()).unwrap();
        si.lpAttributeList = attr_storage.as_mut_ptr().cast();
        // SAFETY: Plain Win32 struct safe to zero-initialize.
        let mut pi: PROCESS_INFORMATION = unsafe { zeroed() };

        // SAFETY: All pointers and `attr_storage` stay live across `CreateProcessW`.
        let created = unsafe {
            CreateProcessW(
                app_wide.as_ptr(),
                cmd_wide.as_mut_ptr(),
                null(),
                null(),
                0,
                CREATE_SUSPENDED | CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT,
                null(),
                null(),
                &raw const si.StartupInfo,
                &raw mut pi,
            )
        };
        // SAFETY: `attr_storage` was initialized by `InitializeProcThreadAttributeList`.
        unsafe {
            DeleteProcThreadAttributeList(attr_storage.as_mut_ptr().cast());
        }
        assert_ne!(
            created,
            0,
            "CreateProcessW failed: {}",
            io::Error::last_os_error()
        );

        let proc_handle = OwnedHandle::from_raw(pi.hProcess).unwrap();
        let _thread_handle = OwnedHandle::from_raw(pi.hThread).unwrap();

        // SAFETY: `profile_sid.0` is a valid AppContainer SID.
        let err = unsafe { verify_appcontainer_token(&proc_handle, profile_sid.0) }.unwrap_err();
        assert_eq!(err.code, DenialCode::TokenVerificationFailed);
        assert!(
            err.reason.contains("unexpected capabilities"),
            "unexpected denial reason: {}",
            err.reason
        );

        // SAFETY: Terminate suspended test child immediately and delete profile.
        unsafe {
            TerminateProcess(proc_handle.as_raw(), 1);
            DeleteAppContainerProfile(wide_name.as_ptr());
        }
    }
}
