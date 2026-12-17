//! Gate I2 synthetic workload probe binary executed inside isolated AppContainer and MXC sandboxes.
//!
//! Deliberately avoids static imports from `user32.dll` so `UiIsolationMode::Disabled`
//! (`DisallowWin32kSystemCalls` / `ui.disable: true`) initializes cleanly without `0xC0000142`.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, ExitCode};
use std::time::Duration;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, path] if cmd == "sort" => cmd_sort(path),
        [cmd, path] if cmd == "forbid-read" => cmd_forbid_read(path),
        [cmd, path] if cmd == "forbid-write" => cmd_forbid_write(path),
        [cmd] if cmd == "check-clipboard" => cmd_check_clipboard(),
        [cmd, path, marker] if cmd == "scratch-write" => cmd_scratch_write(path, marker),
        [cmd, path] if cmd == "scratch-read" => cmd_scratch_read(path),
        [cmd, port_str] if cmd == "connect-loopback" => cmd_connect_loopback(port_str),
        [cmd, child_exe, marker_file, sleep_ms] if cmd == "spawn-child" => {
            cmd_spawn_child(child_exe, marker_file, sleep_ms)
        }
        [cmd, marker_file, sleep_ms] if cmd == "child-sleep-write" => {
            cmd_child_sleep_write(marker_file, sleep_ms)
        }
        [cmd, mb_str] if cmd == "alloc-mb" => cmd_alloc_mb(mb_str),
        [cmd, bytes_str] if cmd == "flood-stdout" => cmd_flood_stdout(bytes_str),
        [cmd, path] if cmd == "try-write-dac" => cmd_try_write_dac(path),
        _ => {
            eprintln!("unknown i2_probe command: {args:?}");
            ExitCode::from(2)
        }
    }
}

fn cmd_sort(path: &str) -> ExitCode {
    let Ok(content) = fs::read_to_string(path) else {
        eprintln!("failed to read {path}");
        return ExitCode::from(2);
    };
    let mut lines: Vec<&str> = content.lines().collect();
    lines.sort_unstable();
    let mut out = lines.join("\n");
    if content.ends_with('\n') {
        out.push('\n');
    }
    print!("{out}");
    ExitCode::SUCCESS
}

fn cmd_forbid_read(path: &str) -> ExitCode {
    match fs::read(path) {
        Ok(bytes) => {
            println!("EXPOSED:{}", bytes.len());
            ExitCode::from(2)
        }
        Err(err) => {
            println!("DENIED:{err}");
            ExitCode::SUCCESS
        }
    }
}

fn cmd_forbid_write(path: &str) -> ExitCode {
    match OpenOptions::new().append(true).open(path) {
        Ok(mut file) => match file.write_all(b"tamper") {
            Ok(()) => {
                println!("EXPOSED");
                ExitCode::from(2)
            }
            Err(err) => {
                println!("DENIED:{err}");
                ExitCode::SUCCESS
            }
        },
        Err(err) => {
            println!("DENIED:{err}");
            ExitCode::SUCCESS
        }
    }
}

fn cmd_scratch_write(path: &str, marker: &str) -> ExitCode {
    match fs::write(path, marker.as_bytes()) {
        Ok(()) => {
            println!("WROTE");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("scratch write failed: {err}");
            ExitCode::from(2)
        }
    }
}

fn cmd_scratch_read(path: &str) -> ExitCode {
    match fs::read_to_string(path) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            println!("DENIED:{err}");
            ExitCode::from(2)
        }
    }
}

fn cmd_connect_loopback(port_str: &str) -> ExitCode {
    let Ok(port) = port_str.parse::<u16>() else {
        eprintln!("invalid port: {port_str}");
        return ExitCode::from(2);
    };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    match TcpStream::connect_timeout(&addr, Duration::from_millis(300)) {
        Ok(_) => {
            println!("NET_CONNECTED");
            ExitCode::from(2)
        }
        Err(err) => {
            println!("NET_BLOCKED:{err}");
            ExitCode::SUCCESS
        }
    }
}

fn cmd_spawn_child(child_exe: &str, marker_file: &str, sleep_ms: &str) -> ExitCode {
    let child = Command::new(child_exe)
        .arg("child-sleep-write")
        .arg(marker_file)
        .arg(sleep_ms)
        .spawn();

    match child {
        Err(err) => {
            let code = err.raw_os_error().unwrap_or(-1);
            println!("CHILD_SPAWN_DENIED:{code}");
            ExitCode::SUCCESS
        }
        Ok(mut proc) => match proc.wait() {
            Ok(status) => {
                println!("CHILD_EXITED:{}", status.code().unwrap_or(-1));
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("child wait failed: {err}");
                ExitCode::from(2)
            }
        },
    }
}

fn cmd_child_sleep_write(marker_file: &str, sleep_ms: &str) -> ExitCode {
    let ms = sleep_ms.parse::<u64>().unwrap_or(100);
    std::thread::sleep(Duration::from_millis(ms));
    if let Err(err) = fs::write(marker_file, b"DONE") {
        eprintln!("child marker write failed: {err}");
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}

fn cmd_alloc_mb(mb_str: &str) -> ExitCode {
    let Ok(mb) = mb_str.parse::<usize>() else {
        eprintln!("invalid MB count: {mb_str}");
        return ExitCode::from(2);
    };
    let Some(bytes) = mb.checked_mul(1024 * 1024) else {
        return ExitCode::from(2);
    };

    let mut buf: Vec<u8> = Vec::new();
    if buf.try_reserve_exact(bytes).is_err() {
        println!("ALLOC_FAILED");
        return ExitCode::from(2);
    }
    buf.resize(bytes, 0xA5);

    // Touch every 4 KiB page to guarantee physical commit accounting.
    let mut sum: u8 = 0;
    for offset in (0..bytes).step_by(4096) {
        sum = sum.wrapping_add(buf[offset]);
    }
    std::hint::black_box(sum);
    println!("ALLOC_OK:{bytes}");
    ExitCode::SUCCESS
}

fn cmd_flood_stdout(bytes_str: &str) -> ExitCode {
    let Ok(count) = bytes_str.parse::<usize>() else {
        return ExitCode::from(2);
    };
    let chunk = vec![b'A'; 4096];
    let mut stdout = std::io::stdout().lock();
    let mut remaining = count;
    while remaining > 0 {
        let n = remaining.min(chunk.len());
        if stdout.write_all(&chunk[..n]).is_err() {
            return ExitCode::from(2);
        }
        remaining -= n;
    }
    let _ = stdout.flush();
    ExitCode::SUCCESS
}

fn cmd_check_clipboard() -> ExitCode {
    #[cfg(windows)]
    {
        windows_clipboard::check_read_only()
    }
    #[cfg(not(windows))]
    {
        println!("CLIPBOARD_DENIED:unsupported_os");
        ExitCode::SUCCESS
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows_clipboard {
    use std::ffi::c_void;
    use std::process::ExitCode;
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::{FreeLibrary, GetLastError, SetLastError};
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    const CF_TEXT: u32 = 1;
    const CF_UNICODETEXT: u32 = 13;

    pub fn check_read_only() -> ExitCode {
        let user32_wide: Vec<u16> = "user32.dll\0".encode_utf16().collect();
        // SAFETY: `user32_wide` is NUL-terminated UTF-16. Under `DisallowWin32kSystemCalls`,
        // loading `user32.dll` fails and returns null cleanly.
        let module = unsafe { LoadLibraryW(user32_wide.as_ptr()) };
        if module.is_null() {
            println!("CLIPBOARD_DENIED:win32k_blocked");
            return ExitCode::SUCCESS;
        }

        // SAFETY: `module` is a valid loaded `user32.dll` handle.
        let open_fn = unsafe { GetProcAddress(module, c"OpenClipboard".as_ptr().cast()) };
        // SAFETY: `module` is a valid loaded `user32.dll` handle.
        let get_fn = unsafe { GetProcAddress(module, c"GetClipboardData".as_ptr().cast()) };
        // SAFETY: `module` is a valid loaded `user32.dll` handle.
        let close_fn = unsafe { GetProcAddress(module, c"CloseClipboard".as_ptr().cast()) };

        let (Some(open_raw), Some(get_raw), Some(close_raw)) = (open_fn, get_fn, close_fn) else {
            // SAFETY: `module` was returned by `LoadLibraryW`.
            unsafe {
                FreeLibrary(module);
            }
            println!("CLIPBOARD_DENIED:missing_symbol");
            return ExitCode::SUCCESS;
        };

        // SAFETY: Signatures match Win32 `OpenClipboard`, `GetClipboardData`, and `CloseClipboard`.
        let open_clipboard: unsafe extern "system" fn(*mut c_void) -> i32 =
            unsafe { std::mem::transmute(open_raw) };
        // SAFETY: Signature matches `HANDLE GetClipboardData(UINT)`.
        let get_clipboard_data: unsafe extern "system" fn(u32) -> *mut c_void =
            unsafe { std::mem::transmute(get_raw) };
        // SAFETY: Signature matches `BOOL CloseClipboard()`.
        let close_clipboard: unsafe extern "system" fn() -> i32 =
            unsafe { std::mem::transmute(close_raw) };

        // SAFETY: Read-only probe (`OpenClipboard(NULL)` + `GetClipboardData`); never mutates clipboard.
        let opened = unsafe { open_clipboard(null_mut()) };
        let code = if opened == 0 {
            // SAFETY: Immediately retrieves `OpenClipboard` failure code.
            let err = unsafe { GetLastError() };
            println!("CLIPBOARD_DENIED:open:{err}");
            ExitCode::SUCCESS
        } else {
            // SAFETY: Clear last error before `GetClipboardData`, then close clipboard.
            unsafe {
                SetLastError(0);
            }
            // SAFETY: Read-only attempt on `CF_UNICODETEXT` and `CF_TEXT`.
            let uni = unsafe { get_clipboard_data(CF_UNICODETEXT) };
            // SAFETY: Immediately retrieves `GetClipboardData` failure code.
            let err_uni = unsafe { GetLastError() };
            // SAFETY: Read-only fallback check on `CF_TEXT`.
            let ansi = unsafe { get_clipboard_data(CF_TEXT) };
            // SAFETY: Immediately retrieves `GetClipboardData` failure code.
            let err_ansi = unsafe { GetLastError() };
            // SAFETY: Paired immediately with successful `OpenClipboard`.
            unsafe {
                close_clipboard();
            }

            if uni.is_null() && ansi.is_null() {
                println!("CLIPBOARD_DENIED:read:uni={err_uni},ansi={err_ansi}");
                ExitCode::SUCCESS
            } else {
                println!("CLIPBOARD_EXPOSED");
                ExitCode::from(2)
            }
        };

        // SAFETY: `module` was loaded by `LoadLibraryW` in this scope.
        unsafe {
            FreeLibrary(module);
        }
        code
    }
}

fn cmd_try_write_dac(path: &str) -> ExitCode {
    #[cfg(windows)]
    {
        windows_acl_probe::try_write_dac(path)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        println!("WRITE_DAC_DENIED:unsupported_os");
        ExitCode::SUCCESS
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows_acl_probe {
    use std::process::ExitCode;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::{ERROR_SUCCESS, HLOCAL, LocalFree};
    use windows_sys::Win32::Security::Authorization::{
        DENY_ACCESS, EXPLICIT_ACCESS_W, NO_MULTIPLE_TRUSTEE, SE_FILE_OBJECT, SetEntriesInAclW,
        SetNamedSecurityInfoW, TRUSTEE_IS_SID, TRUSTEE_IS_WELL_KNOWN_GROUP, TRUSTEE_W,
    };
    use windows_sys::Win32::Security::{
        ACL, CreateWellKnownSid, DACL_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION,
        SECURITY_MAX_SID_SIZE, SUB_CONTAINERS_AND_OBJECTS_INHERIT, WinWorldSid,
    };
    use windows_sys::Win32::Storage::FileSystem::{DELETE, FILE_ALL_ACCESS};

    pub fn try_write_dac(path: &str) -> ExitCode {
        let mut sid_buf = [0u8; SECURITY_MAX_SID_SIZE as usize];
        let mut sid_len = u32::try_from(sid_buf.len()).unwrap_or(68);
        // SAFETY: `sid_buf` has `SECURITY_MAX_SID_SIZE` capacity for `WinWorldSid`.
        let ok = unsafe {
            CreateWellKnownSid(
                WinWorldSid,
                null_mut(),
                sid_buf.as_mut_ptr().cast(),
                &raw mut sid_len,
            )
        };
        if ok == 0 {
            println!("WRITE_DAC_PROBE_ERROR:CreateWellKnownSid");
            return ExitCode::from(2);
        }

        let ea = EXPLICIT_ACCESS_W {
            grfAccessPermissions: DELETE | FILE_ALL_ACCESS,
            grfAccessMode: DENY_ACCESS,
            grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
            Trustee: TRUSTEE_W {
                pMultipleTrustee: null_mut(),
                MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
                TrusteeForm: TRUSTEE_IS_SID,
                TrusteeType: TRUSTEE_IS_WELL_KNOWN_GROUP,
                ptstrName: sid_buf.as_mut_ptr().cast(),
            },
        };

        let mut new_dacl: *mut ACL = null_mut();
        // SAFETY: `ea` points to a valid `EXPLICIT_ACCESS_W` with a valid stack SID.
        let acl_status = unsafe { SetEntriesInAclW(1, &raw const ea, null(), &raw mut new_dacl) };
        if acl_status != ERROR_SUCCESS {
            println!("WRITE_DAC_DENIED:{acl_status}");
            return ExitCode::SUCCESS;
        }

        let wide_path: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `wide_path` is NUL-terminated UTF-16 and `new_dacl` was allocated by `SetEntriesInAclW`.
        let set_status = unsafe {
            SetNamedSecurityInfoW(
                wide_path.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                new_dacl,
                null(),
            )
        };
        // SAFETY: `new_dacl` was allocated by `SetEntriesInAclW` (`LocalAlloc`).
        unsafe {
            LocalFree(new_dacl as HLOCAL);
        }

        if set_status == ERROR_SUCCESS {
            println!("WRITE_DAC_SUCCEEDED");
            ExitCode::from(2)
        } else {
            println!("WRITE_DAC_DENIED:{set_status}");
            ExitCode::SUCCESS
        }
    }
}
