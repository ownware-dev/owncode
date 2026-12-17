//! Kernel-managed exclusive lock files and PID + creation-time liveness verification on Windows.

use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::mem::zeroed;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use windows_sys::Win32::Foundation::{
    ERROR_LOCK_VIOLATION, FILETIME, GetLastError, HANDLE, STILL_ACTIVE,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE, LOCKFILE_EXCLUSIVE_LOCK,
    LOCKFILE_FAIL_IMMEDIATELY, LockFileEx, UnlockFileEx,
};
use windows_sys::Win32::System::IO::OVERLAPPED;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, GetExitCodeProcess, GetProcessTimes, OpenProcess,
    PROCESS_QUERY_LIMITED_INFORMATION,
};

use super::fs_safe::verify_regular_file_handle;
use super::handle::OwnedHandle;

/// Lock byte region at 1 GiB offset so mandatory Windows locks never block reading metadata at byte 0.
const LOCK_REGION_OFFSET_LOW: u32 = 0x4000_0000;

fn filetime_to_u64(ft: FILETIME) -> u64 {
    (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime)
}

/// Returns the Windows creation time (100-ns intervals since 1601-01-01 UTC) of the current process.
pub fn current_process_birth_time_100ns() -> u64 {
    // SAFETY: `FILETIME` is a plain C struct safe to zero-initialize.
    let (mut creation, mut exit, mut kernel, mut user): (FILETIME, FILETIME, FILETIME, FILETIME) =
        unsafe { zeroed() };
    // SAFETY: `GetCurrentProcess()` returns a valid pseudo-handle and output pointers are valid.
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &raw mut creation,
            &raw mut exit,
            &raw mut kernel,
            &raw mut user,
        )
    };
    if ok == 0 {
        return 0;
    }
    filetime_to_u64(creation)
}

/// Verifies whether `pid` is still running with the exact recorded `expected_birth_time_100ns`,
/// resisting OS PID reuse after crashes.
pub fn is_process_alive_with_birth_time(pid: u32, expected_birth_time_100ns: u64) -> bool {
    if pid == 0 || expected_birth_time_100ns == 0 {
        return false;
    }

    // SAFETY: `GetCurrentProcessId` takes no parameters and returns the calling PID.
    if pid == unsafe { GetCurrentProcessId() } {
        return current_process_birth_time_100ns() == expected_birth_time_100ns;
    }

    // SAFETY: `OpenProcess` with `PROCESS_QUERY_LIMITED_INFORMATION` inspects exit status and times.
    let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    let Some(handle) = OwnedHandle::from_raw(raw) else {
        return false;
    };

    let mut exit_code: u32 = 0;
    // SAFETY: `handle` is a valid process handle and `exit_code` is valid for writes.
    let got_exit = unsafe { GetExitCodeProcess(handle.as_raw(), &raw mut exit_code) };
    if got_exit == 0 || exit_code != u32::from_ne_bytes(STILL_ACTIVE.to_ne_bytes()) {
        return false;
    }

    // SAFETY: `FILETIME` is a plain C struct safe to zero-initialize.
    let (mut creation, mut exit, mut kernel, mut user): (FILETIME, FILETIME, FILETIME, FILETIME) =
        unsafe { zeroed() };
    // SAFETY: `handle` is a valid process handle and output `FILETIME` pointers are valid.
    let got_times = unsafe {
        GetProcessTimes(
            handle.as_raw(),
            &raw mut creation,
            &raw mut exit,
            &raw mut kernel,
            &raw mut user,
        )
    };
    if got_times == 0 {
        return false;
    }

    filetime_to_u64(creation) == expected_birth_time_100ns
}

/// Opens or creates `path` without following reparse points and acquires an immediate exclusive
/// byte-range lock via `LockFileEx`.
pub fn open_and_lock_exclusive(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    verify_regular_file_handle(&file, path)?;

    let mut overlapped = lock_region_overlapped();
    let raw = file.as_raw_handle() as HANDLE;
    // SAFETY: `raw` is a live regular file handle and `overlapped` specifies byte offset 1 GiB.
    let ok = unsafe {
        LockFileEx(
            raw,
            LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
            0,
            1,
            0,
            &raw mut overlapped,
        )
    };
    if ok == 0 {
        // SAFETY: Immediately inspect `GetLastError` after failed `LockFileEx`.
        let err = unsafe { GetLastError() };
        if err == ERROR_LOCK_VIOLATION {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                format!("exclusive lock already held on {}", path.display()),
            ));
        }
        return Err(io::Error::from_raw_os_error(
            i32::try_from(err).unwrap_or(5),
        ));
    }

    Ok(file)
}

/// Releases the 1-byte lock region at `LOCK_REGION_OFFSET_LOW` on `file` (best effort).
pub fn unlock_file_region(file: &File) {
    let mut overlapped = lock_region_overlapped();
    let raw = file.as_raw_handle() as HANDLE;
    // SAFETY: `raw` is a live file handle owned by `file`.
    let _ = unsafe { UnlockFileEx(raw, 0, 1, 0, &raw mut overlapped) };
}

/// Probes an existing lock file without blocking, reading its JSON payload and testing whether
/// an exclusive `LockFileEx` lock is currently held by another handle/process.
pub fn probe_lock_file_raw(path: &Path) -> io::Result<(bool, Vec<u8>)> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    verify_regular_file_handle(&file, path)?;

    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;

    let mut overlapped = lock_region_overlapped();
    let raw = file.as_raw_handle() as HANDLE;
    // SAFETY: `raw` is a live regular file handle and `overlapped` targets the 1 GiB lock byte.
    let ok = unsafe {
        LockFileEx(
            raw,
            LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
            0,
            1,
            0,
            &raw mut overlapped,
        )
    };
    if ok != 0 {
        unlock_file_region(&file);
        return Ok((false, bytes));
    }

    // SAFETY: Immediately inspect `GetLastError` after failed `LockFileEx`.
    let err = unsafe { GetLastError() };
    if err == ERROR_LOCK_VIOLATION {
        Ok((true, bytes))
    } else {
        Err(io::Error::from_raw_os_error(
            i32::try_from(err).unwrap_or(5),
        ))
    }
}

fn lock_region_overlapped() -> OVERLAPPED {
    let mut overlapped = OVERLAPPED::default();
    overlapped.Anonymous.Anonymous.Offset = LOCK_REGION_OFFSET_LOW;
    overlapped
}
