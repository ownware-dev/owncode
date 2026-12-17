//! Bridge to the isolated `owncode-mxc-helper.exe` binary wrapped in an outer Win32 Nested Job Object.

use std::fs;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use owncode_core::{
    CleanupState, DenialCode, ExecutionReceipt, IsolationBackend, IsolationDenial, LaunchGrant,
    MxcHelperOutcome, MxcHelperRequest, MxcHelperResponse, MxcProbeReport, TerminationStatus,
};

use super::handle::{OwnedHandle, build_command_line_wide, to_wide_null};
use super::job::{JobConfig, Win32Job};
use crate::cleanup::{CleanupLedger, LedgerRecord, LedgerState};
use crate::liveness::ExclusiveFileLock;
use crate::staging::{TaskStaging, remove_dir_tree_no_follow};

const CREATE_NO_WINDOW_FLAG: u32 = 0x0800_0000;

/// Discovers `owncode-mxc-helper.exe` strictly from an explicit path or sibling executable
/// directory — never from ambient `PATH` or the current working directory.
pub fn discover_mxc_helper(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = explicit
        && path.is_file()
    {
        return Some(path.to_path_buf());
    }

    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let sibling = dir.join("owncode-mxc-helper.exe");
        if sibling.is_file() {
            return Some(sibling);
        }
    }

    None
}

/// Probes the isolated MXC helper binary (`--probe`) with `CREATE_NO_WINDOW` and a 5-second timeout.
pub fn probe_mxc_helper(helper_path: &Path) -> Result<MxcProbeReport, IsolationDenial> {
    let mut child = Command::new(helper_path)
        .arg("--probe")
        .creation_flags(CREATE_NO_WINDOW_FLAG)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| {
            IsolationDenial::new(
                DenialCode::MxcHelperUnavailable,
                format!(
                    "failed to launch MXC helper {}: {err}",
                    helper_path.display()
                ),
            )
        })?;

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(15));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(IsolationDenial::new(
                    DenialCode::MxcHelperUnavailable,
                    "MXC helper --probe timed out after 5s",
                ));
            }
            Err(err) => {
                return Err(IsolationDenial::new(
                    DenialCode::MxcHelperUnavailable,
                    format!("MXC helper --probe wait failed: {err}"),
                ));
            }
        }
    }

    let output = child.wait_with_output().map_err(|err| {
        IsolationDenial::new(
            DenialCode::MxcHelperUnavailable,
            format!("failed to read MXC helper --probe output: {err}"),
        )
    })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(IsolationDenial::new(
            DenialCode::MxcHelperUnavailable,
            format!("MXC helper --probe exited with {}: {stderr}", output.status),
        ));
    }

    serde_json::from_slice::<MxcProbeReport>(&output.stdout).map_err(|err| {
        IsolationDenial::new(
            DenialCode::MxcHelperUnavailable,
            format!("invalid JSON from MXC helper --probe: {err}"),
        )
    })
}

/// Validates that the probe report confirms native PSEC (`base-container`, zero DACL
/// augmentation) and that Microsoft telemetry routing is completely disabled at build time.
pub fn is_mxc_psec_qualified(report: &MxcProbeReport) -> Result<bool, IsolationDenial> {
    if report.is_utc_routed || report.required_collection_eligible {
        return Err(IsolationDenial::new(
            DenialCode::MxcTelemetryNotDisabled,
            "MXC helper binary was built with Microsoft UTC/Required telemetry enabled",
        ));
    }

    Ok(report.is_supported
        && report.tier.as_deref() == Some("base-container")
        && report.needs_dacl_augmentation == Some(false)
        && report.base_container_api_present
        && report.error.is_none())
}

/// Executes a validated [`LaunchGrant`] inside MXC `ProcessContainer` wrapped in an outer
/// Win32 Nested Job Object (`JobMemoryLimit` + `ActiveProcessLimit` + `KILL_ON_JOB_CLOSE`).
#[allow(clippy::too_many_lines)]
pub fn run_mxc_container(
    helper_path: &Path,
    grant: &LaunchGrant,
    staging: &TaskStaging,
    ledger: &CleanupLedger,
    mut record: LedgerRecord,
    task_lock: ExclusiveFileLock,
    started_at: Instant,
) -> ExecutionReceipt {
    let mut task_lock = Some(task_lock);
    let probe = match probe_mxc_helper(helper_path) {
        Ok(report) => report,
        Err(denial) => {
            let cleanup = finalize_mxc_cleanup(staging, ledger, &mut record, task_lock.take());
            return failed_setup(grant, denial, cleanup, started_at);
        }
    };

    match is_mxc_psec_qualified(&probe) {
        Ok(true) => {}
        Ok(false) => {
            let detail = probe
                .error
                .unwrap_or_else(|| "host lacks native PSEC base-container support".to_owned());
            let cleanup = finalize_mxc_cleanup(staging, ledger, &mut record, task_lock.take());
            return failed_setup(
                grant,
                IsolationDenial::new(DenialCode::NoQualifiedBackend, detail),
                cleanup,
                started_at,
            );
        }
        Err(denial) => {
            let cleanup = finalize_mxc_cleanup(staging, ledger, &mut record, task_lock.take());
            return failed_setup(grant, denial, cleanup, started_at);
        }
    }

    let helper_req = build_helper_request(grant, staging);
    let req_path = staging.meta_dir().join("mxc-request.json");
    let resp_path = staging.meta_dir().join("mxc-response.json");

    if let Err(err) = write_json_file(&req_path, &helper_req) {
        let cleanup = finalize_mxc_cleanup(staging, ledger, &mut record, task_lock.take());
        return failed_setup(
            grant,
            IsolationDenial::new(
                DenialCode::SpawnFailed,
                format!("failed to write MXC helper request: {err}"),
            ),
            cleanup,
            started_at,
        );
    }

    // Outer Nested Job Object adds +1 process slot for `owncode-mxc-helper.exe` itself.
    let job = match Win32Job::create(JobConfig {
        max_memory_bytes: grant.limits.max_memory_bytes,
        active_process_limit: grant.limits.max_contained_processes.saturating_add(1),
        enforce_ui_limits: false,
    }) {
        Ok(job) => job,
        Err(err) => {
            let cleanup = finalize_mxc_cleanup(staging, ledger, &mut record, task_lock.take());
            return failed_setup(
                grant,
                IsolationDenial::new(
                    DenialCode::JobVerificationFailed,
                    format!("outer Win32 Nested Job creation failed: {err}"),
                ),
                cleanup,
                started_at,
            );
        }
    };

    let helper_args = vec![
        "--run-request".to_owned(),
        req_path.to_string_lossy().into_owned(),
        "--response-file".to_owned(),
        resp_path.to_string_lossy().into_owned(),
    ];

    let outer_timeout_ms = grant.limits.timeout_ms.saturating_add(5_000);
    let run_res = spawn_helper_in_nested_job(
        helper_path,
        &helper_args,
        &job,
        outer_timeout_ms,
        ledger,
        &mut record,
    );

    let memory_hit = job.drain_memory_limit_hit();
    let _ = job.terminate(0);
    drop(job);

    match run_res {
        Ok(HelperWaitOutcome::TimedOut) => {
            let cleanup = finalize_mxc_cleanup(staging, ledger, &mut record, task_lock.take());
            ExecutionReceipt {
                task_id: grant.task_id,
                grant_version: grant.grant_version,
                backend: IsolationBackend::MxcProcessContainer,
                termination: TerminationStatus::TimedOut,
                stdout: Vec::new(),
                stderr: Vec::new(),
                stdout_truncated: false,
                stderr_truncated: false,
                cleanup,
                duration_ms: elapsed_ms(started_at),
                warnings: vec![
                    "outer Nested Job enforced deadline after MXC helper grace window".to_owned(),
                ],
            }
        }
        Ok(HelperWaitOutcome::Exited) => {
            let parsed = fs::read(&resp_path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<MxcHelperResponse>(&bytes).ok());
            let cleanup = finalize_mxc_cleanup(staging, ledger, &mut record, task_lock.take());
            if let Some(resp) = parsed {
                let termination = match resp.outcome {
                    MxcHelperOutcome::TimedOut => TerminationStatus::TimedOut,
                    MxcHelperOutcome::SetupFailed(denial) => TerminationStatus::SetupFailed(denial),
                    MxcHelperOutcome::Exited { code } => {
                        if let Some(reason) = memory_hit {
                            TerminationStatus::LimitExceeded { reason }
                        } else {
                            TerminationStatus::Exited { code }
                        }
                    }
                };
                ExecutionReceipt {
                    task_id: grant.task_id,
                    grant_version: grant.grant_version,
                    backend: IsolationBackend::MxcProcessContainer,
                    termination,
                    stdout: resp.stdout,
                    stderr: resp.stderr,
                    stdout_truncated: resp.stdout_truncated,
                    stderr_truncated: resp.stderr_truncated,
                    cleanup,
                    duration_ms: elapsed_ms(started_at),
                    warnings: resp.warnings,
                }
            } else {
                let termination = if let Some(reason) = memory_hit {
                    TerminationStatus::LimitExceeded { reason }
                } else {
                    TerminationStatus::SetupFailed(IsolationDenial::new(
                        DenialCode::SpawnFailed,
                        "MXC helper exited without producing a valid response JSON",
                    ))
                };
                ExecutionReceipt {
                    task_id: grant.task_id,
                    grant_version: grant.grant_version,
                    backend: IsolationBackend::MxcProcessContainer,
                    termination,
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                    stdout_truncated: false,
                    stderr_truncated: false,
                    cleanup,
                    duration_ms: elapsed_ms(started_at),
                    warnings: Vec::new(),
                }
            }
        }
        Err(denial) => {
            let cleanup = finalize_mxc_cleanup(staging, ledger, &mut record, task_lock.take());
            failed_setup(grant, denial, cleanup, started_at)
        }
    }
}

fn build_helper_request(grant: &LaunchGrant, staging: &TaskStaging) -> MxcHelperRequest {
    let mut readonly_paths = grant.readonly_paths.clone();
    readonly_paths.push(staging.input_dir().to_string_lossy().into_owned());

    let mut readwrite_paths = grant.readwrite_paths.clone();
    readwrite_paths.push(staging.scratch_dir().to_string_lossy().into_owned());
    readwrite_paths.push(staging.home_dir().to_string_lossy().into_owned());

    let mut env_overrides = Vec::new();
    env_overrides.push((
        "USERPROFILE".to_owned(),
        staging.home_dir().to_string_lossy().into_owned(),
    ));
    env_overrides.push((
        "HOME".to_owned(),
        staging.home_dir().to_string_lossy().into_owned(),
    ));
    if !grant.preserve_host_localappdata {
        let scratch = staging.scratch_dir().to_string_lossy().into_owned();
        env_overrides.push(("TEMP".to_owned(), scratch.clone()));
        env_overrides.push(("TMP".to_owned(), scratch));
    }
    for (k, v) in &grant.env_overrides {
        env_overrides.retain(|(existing, _)| !existing.eq_ignore_ascii_case(k));
        env_overrides.push((k.clone(), v.clone()));
    }

    MxcHelperRequest {
        task_id: grant.task_id,
        executable_path: grant.executable_path.clone(),
        args: grant.args.clone(),
        working_directory: Some(
            grant
                .working_directory
                .clone()
                .unwrap_or_else(|| staging.scratch_dir().to_string_lossy().into_owned()),
        ),
        env_overrides,
        preserve_host_localappdata: grant.preserve_host_localappdata,
        readonly_paths,
        readwrite_paths,
        denied_paths: grant.denied_paths.clone(),
        ui: grant.ui,
        network: grant.network.clone(),
        timeout_ms: grant.limits.timeout_ms,
        max_stdout_bytes: grant.limits.max_stdout_bytes,
        max_stderr_bytes: grant.limits.max_stderr_bytes,
    }
}

enum HelperWaitOutcome {
    Exited,
    TimedOut,
}

#[allow(unsafe_code)]
fn spawn_helper_in_nested_job(
    helper_path: &Path,
    args: &[String],
    job: &Win32Job,
    outer_timeout_ms: u64,
    ledger: &CleanupLedger,
    record: &mut LedgerRecord,
) -> Result<HelperWaitOutcome, IsolationDenial> {
    use std::mem::{size_of, zeroed};
    use std::ptr::null;
    use windows_sys::Win32::Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{
        CREATE_NO_WINDOW, CREATE_SUSPENDED, CreateProcessW, PROCESS_INFORMATION, ResumeThread,
        STARTUPINFOW, TerminateProcess, WaitForSingleObject,
    };

    let helper_str = helper_path.to_string_lossy();
    let app_wide = to_wide_null(&helper_str);
    let mut cmd_wide = build_command_line_wide(&helper_str, args);

    // SAFETY: `STARTUPINFOW` and `PROCESS_INFORMATION` are plain C structs safe to zero-initialize.
    let mut si: STARTUPINFOW = unsafe { zeroed() };
    si.cb = u32::try_from(size_of::<STARTUPINFOW>()).unwrap_or(0);
    // SAFETY: `PROCESS_INFORMATION` is a plain C struct safe to zero-initialize.
    let mut pi: PROCESS_INFORMATION = unsafe { zeroed() };

    // SAFETY: `app_wide`, `cmd_wide`, `si`, and `pi` are valid buffers for `CreateProcessW`.
    let created = unsafe {
        CreateProcessW(
            app_wide.as_ptr(),
            cmd_wide.as_mut_ptr(),
            null(),
            null(),
            0,
            CREATE_SUSPENDED | CREATE_NO_WINDOW,
            null(),
            null(),
            &raw const si,
            &raw mut pi,
        )
    };
    if created == 0 {
        return Err(IsolationDenial::new(
            DenialCode::MxcHelperUnavailable,
            format!(
                "CreateProcessW for MXC helper failed: {}",
                io::Error::last_os_error()
            ),
        ));
    }

    let proc_handle = OwnedHandle::from_raw(pi.hProcess).ok_or_else(|| {
        IsolationDenial::new(DenialCode::SpawnFailed, "MXC helper returned null hProcess")
    })?;
    let thread_handle = OwnedHandle::from_raw(pi.hThread).ok_or_else(|| {
        IsolationDenial::new(DenialCode::SpawnFailed, "MXC helper returned null hThread")
    })?;

    if let Err(err) = job.assign_and_verify(&proc_handle) {
        // SAFETY: `proc_handle` is a valid suspended process handle.
        unsafe {
            TerminateProcess(proc_handle.as_raw(), 1);
        }
        let _ = job.terminate(1);
        return Err(IsolationDenial::new(
            DenialCode::JobVerificationFailed,
            format!("failed to assign MXC helper to outer Nested Job: {err}"),
        ));
    }

    record.state = LedgerState::Running;
    if let Err(err) = ledger.update_record(record) {
        // SAFETY: `proc_handle` is a valid suspended process handle.
        unsafe {
            TerminateProcess(proc_handle.as_raw(), 1);
        }
        let _ = job.terminate(1);
        return Err(IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!("failed to update MXC ledger record: {err}"),
        ));
    }

    // SAFETY: `thread_handle` is the primary suspended thread of the verified helper process.
    let resume_res = unsafe { ResumeThread(thread_handle.as_raw()) };
    if resume_res == u32::MAX {
        // SAFETY: `proc_handle` is a valid process handle.
        unsafe {
            TerminateProcess(proc_handle.as_raw(), 1);
        }
        let _ = job.terminate(1);
        return Err(IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!(
                "ResumeThread for MXC helper failed: {}",
                io::Error::last_os_error()
            ),
        ));
    }

    let deadline = Instant::now() + Duration::from_millis(outer_timeout_ms);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            let _ = job.terminate(1);
            // SAFETY: Bounded wait after `TerminateJobObject`.
            unsafe {
                WaitForSingleObject(proc_handle.as_raw(), 2_000);
            }
            return Ok(HelperWaitOutcome::TimedOut);
        }
        let slice_ms = u32::try_from(remaining.as_millis().min(60_000)).unwrap_or(60_000);
        // SAFETY: `proc_handle` is a valid Win32 process handle.
        let rc = unsafe { WaitForSingleObject(proc_handle.as_raw(), slice_ms) };
        if rc == WAIT_OBJECT_0 {
            return Ok(HelperWaitOutcome::Exited);
        }
        if rc != WAIT_TIMEOUT {
            let _ = job.terminate(1);
            return Err(IsolationDenial::new(
                DenialCode::SpawnFailed,
                format!("WaitForSingleObject on MXC helper returned 0x{rc:08x}"),
            ));
        }
    }
}

fn write_json_file<T: serde::Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let bytes =
        serde_json::to_vec(value).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    fs::write(path, bytes)
}

fn finalize_mxc_cleanup(
    staging: &TaskStaging,
    ledger: &CleanupLedger,
    record: &mut LedgerRecord,
    mut task_lock: Option<ExclusiveFileLock>,
) -> CleanupState {
    if let Err(err) = remove_dir_tree_no_follow(staging.root_dir()) {
        let reason = format!("staging cleanup failed: {err}");
        let _ = ledger.mark_quarantined(record, reason.clone());
        drop(task_lock.take());
        CleanupState::Quarantined { reason }
    } else {
        drop(task_lock.take());
        if let Err(err) = ledger.mark_closed(record.task_id) {
            CleanupState::Quarantined {
                reason: format!("failed to close ledger record: {err}"),
            }
        } else {
            CleanupState::Verified
        }
    }
}

fn failed_setup(
    grant: &LaunchGrant,
    denial: IsolationDenial,
    cleanup: CleanupState,
    started_at: Instant,
) -> ExecutionReceipt {
    ExecutionReceipt {
        task_id: grant.task_id,
        grant_version: grant.grant_version,
        backend: IsolationBackend::MxcProcessContainer,
        termination: TerminationStatus::SetupFailed(denial),
        stdout: Vec::new(),
        stderr: Vec::new(),
        stdout_truncated: false,
        stderr_truncated: false,
        cleanup,
        duration_ms: elapsed_ms(started_at),
        warnings: Vec::new(),
    }
}

fn elapsed_ms(started_at: Instant) -> u64 {
    u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
}
