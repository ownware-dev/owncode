//! RAII Win32 handles, SIDs, LocalAlloc buffers, and UTF-16 command/environment builders.

use std::ffi::c_void;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{
    CloseHandle, HANDLE, HLOCAL, INVALID_HANDLE_VALUE, LocalFree,
};
use windows_sys::Win32::Security::FreeSid;

/// Owning wrapper around a Win32 `HANDLE` that closes it on drop.
#[derive(Debug)]
pub struct OwnedHandle(HANDLE);

// SAFETY: Win32 kernel object handles (`Job`, `Process`, `Thread`, `Token`, `Pipe`, `IOCP`)
// are safe to transfer across threads.
unsafe impl Send for OwnedHandle {}

impl OwnedHandle {
    /// Wraps a raw handle if it is non-null and not `INVALID_HANDLE_VALUE`.
    pub fn from_raw(raw: HANDLE) -> Option<Self> {
        if raw.is_null() || raw == INVALID_HANDLE_VALUE {
            None
        } else {
            Some(Self(raw))
        }
    }

    pub fn as_raw(&self) -> HANDLE {
        self.0
    }

    /// Consumes the wrapper and returns the raw handle without closing it.
    pub fn into_raw(self) -> HANDLE {
        let raw = self.0;
        std::mem::forget(self);
        raw
    }
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            // SAFETY: `self.0` is a valid owned Win32 handle not yet closed.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

/// Owning wrapper around an AppContainer SID allocated by `CreateAppContainerProfile`.
#[derive(Debug)]
pub struct OwnedSid(pub *mut c_void);

impl Drop for OwnedSid {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: `self.0` was allocated by `CreateAppContainerProfile` and must be freed with `FreeSid`.
            unsafe {
                FreeSid(self.0);
            }
            self.0 = null_mut();
        }
    }
}

/// Owning wrapper around a `LocalAlloc` pointer (such as security descriptors or ACLs).
#[derive(Debug)]
pub struct LocalAllocPtr(pub *mut c_void);

impl Drop for LocalAllocPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: `self.0` was allocated by Win32 security APIs via `LocalAlloc`.
            unsafe {
                LocalFree(self.0 as HLOCAL);
            }
            self.0 = null_mut();
        }
    }
}

/// Encodes a Rust string into a NUL-terminated UTF-16 buffer.
pub fn to_wide_null(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Builds a double-NUL-terminated Unicode environment block (`KEY=VALUE\0...\0\0`) sorted
/// case-insensitively by variable name as required by `CreateProcessW`.
pub fn build_unicode_env_block(entries: &[(String, String)]) -> Vec<u16> {
    let mut sorted: Vec<(&str, &str)> = entries
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    sorted.sort_by_key(|(k, _)| k.to_ascii_uppercase());

    let mut block = Vec::new();
    for (k, v) in sorted {
        block.extend(k.encode_utf16());
        block.push(u16::from(b'='));
        block.extend(v.encode_utf16());
        block.push(0);
    }
    block.push(0);
    block
}

/// Quotes one Windows argument according to `CommandLineToArgvW` / MSVCRT rules.
pub fn quote_windows_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '\n', '\x0b', '"']) {
        return arg.to_owned();
    }

    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    let mut backslashes = 0usize;

    for ch in arg.chars() {
        if ch == '\\' {
            backslashes += 1;
        } else if ch == '"' {
            for _ in 0..=(backslashes * 2) {
                out.push('\\');
            }
            out.push('"');
            backslashes = 0;
        } else {
            for _ in 0..backslashes {
                out.push('\\');
            }
            backslashes = 0;
            out.push(ch);
        }
    }

    for _ in 0..(backslashes * 2) {
        out.push('\\');
    }
    out.push('"');
    out
}

/// Builds a mutable NUL-terminated UTF-16 command line (`CreateProcessW` mutates `lpCommandLine`).
pub fn build_command_line_wide(executable: &str, args: &[String]) -> Vec<u16> {
    let mut joined = quote_windows_arg(executable);
    for arg in args {
        joined.push(' ');
        joined.push_str(&quote_windows_arg(arg));
    }
    to_wide_null(&joined)
}
