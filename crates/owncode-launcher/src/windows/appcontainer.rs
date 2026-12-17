//! Hardened Windows AppContainer backend (`JOB_OBJECT_UILIMIT_*` + Win32k disable + token verification).

use std::ffi::c_void;
use std::fs::File;
use std::io;
use std::mem::{size_of, zeroed};
use std::os::windows::io::FromRawHandle;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use owncode_core::{
    CleanupState, DenialCode, ExecutionReceipt, IsolationBackend, IsolationDenial, LaunchGrant,
    NetworkIsolationPolicy, TerminationStatus, UiIsolationMode,
};
use windows_sys::Win32::Foundation::{
    ERROR_INSUFFICIENT_BUFFER, GetLastError, HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation,
    WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Security::Isolation::{
    CreateAppContainerProfile, DeleteAppContainerProfile,
};
use windows_sys::Win32::Security::SECURITY_CAPABILITIES;
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
    DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess,
    InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
    PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY,
    PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, PROCESS_INFORMATION, ResumeThread,
    STARTF_USESTDHANDLES, STARTUPINFOEXW, TerminateProcess, UpdateProcThreadAttribute,
    WaitForSingleObject,
};

use super::acl::grant_sid_directory_access;
use super::handle::{
    OwnedHandle, OwnedSid, build_command_line_wide, build_unicode_env_block, to_wide_null,
};
use super::job::{JobConfig, Win32Job};
use super::token::verify_appcontainer_token;
use crate::cleanup::{CleanupLedger, LedgerRecord, LedgerState};
use crate::io_bounded::BoundedCollector;
use crate::liveness::ExclusiveFileLock;
use crate::staging::{TaskStaging, remove_dir_tree_no_follow};

const PROCESS_CREATION_MITIGATION_POLICY_WIN32K_SYSTEM_CALL_DISABLE_ALWAYS_ON: u64 = 1u64 << 28;
const HRESULT_ERROR_FILE_NOT_FOUND: i32 = 0x8007_0002_u32.cast_signed();
const HRESULT_ERROR_NOT_FOUND: i32 = 0x8007_0490_u32.cast_signed();
const HRESULT_ERROR_ALREADY_EXISTS: i32 = 0x8007_00B7_u32.cast_signed();

/// Ephemeral per-task Windows AppContainer profile and SID.
#[derive(Debug)]
pub struct AppContainerProfile {
    name: String,
    sid: OwnedSid,
}

impl AppContainerProfile {
    /// Provisions a fresh AppContainer profile with zero capabilities.
    pub fn create(profile_name: String) -> io::Result<Self> {
        let wide_name = to_wide_null(&profile_name);
        let wide_display = to_wide_null("OwnCode Isolated Task");
        let wide_desc = to_wide_null("Ephemeral per-task OwnCode containment profile");
        let mut raw_sid: *mut c_void = null_mut();

        // SAFETY: Strings are NUL-terminated UTF-16; zero optional capabilities are passed.
        let hr = unsafe {
            CreateAppContainerProfile(
                wide_name.as_ptr(),
                wide_display.as_ptr(),
                wide_desc.as_ptr(),
                null(),
                0,
                &raw mut raw_sid,
            )
        };
        if hr == HRESULT_ERROR_ALREADY_EXISTS {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!(
                    "AppContainer profile identity collision: {profile_name} already exists (HRESULT 0x{hr:08x})"
                ),
            ));
        }
        if hr < 0 || raw_sid.is_null() {
            return Err(io::Error::other(format!(
                "CreateAppContainerProfile({profile_name}) failed with HRESULT 0x{hr:08x}"
            )));
        }

        Ok(Self {
            name: profile_name,
            sid: OwnedSid(raw_sid),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn sid(&self) -> *mut c_void {
        self.sid.0
    }

    /// Deletes the AppContainer profile via `DeleteAppContainerProfile`.
    pub fn delete(self) -> Result<(), String> {
        delete_profile_by_name(&self.name)
    }
}

/// Deletes an AppContainer profile by name, treating "already absent" as cleaned up.
pub fn delete_profile_by_name(profile_name: &str) -> Result<(), String> {
    let wide_name = to_wide_null(profile_name);
    // SAFETY: `wide_name` is a NUL-terminated UTF-16 profile moniker.
    let hr = unsafe { DeleteAppContainerProfile(wide_name.as_ptr()) };
    if hr >= 0 || hr == HRESULT_ERROR_FILE_NOT_FOUND || hr == HRESULT_ERROR_NOT_FOUND {
        Ok(())
    } else {
        Err(format!(
            "DeleteAppContainerProfile({profile_name}) failed with HRESULT 0x{hr:08x}"
        ))
    }
}

struct ProcThreadAttrList {
    storage: Vec<usize>,
    initialized: bool,
}

impl ProcThreadAttrList {
    fn new(attribute_count: u32) -> io::Result<Self> {
        let mut size: usize = 0;
        // SAFETY: First call queries required attribute-list byte size.
        let _ = unsafe {
            InitializeProcThreadAttributeList(null_mut(), attribute_count, 0, &raw mut size)
        };
        // SAFETY: `GetLastError` immediately inspects the size-query failure code.
        let last_err = unsafe { GetLastError() };
        if last_err != ERROR_INSUFFICIENT_BUFFER || size == 0 {
            return Err(io::Error::from_raw_os_error(
                i32::try_from(last_err).unwrap_or(87),
            ));
        }

        let words = size.div_ceil(size_of::<usize>());
        let mut storage = vec![0usize; words];
        // SAFETY: `storage` is `usize`-aligned and has at least `size` bytes.
        let ok = unsafe {
            InitializeProcThreadAttributeList(
                storage.as_mut_ptr().cast(),
                attribute_count,
                0,
                &raw mut size,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }

        Ok(Self {
            storage,
            initialized: true,
        })
    }

    fn as_mut_ptr(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.storage.as_mut_ptr().cast()
    }

    fn update(&mut self, attribute: u32, value: *const c_void, size: usize) -> io::Result<()> {
        // SAFETY: `self.storage` is initialized and `value` remains pinned by the caller.
        let ok = unsafe {
            UpdateProcThreadAttribute(
                self.as_mut_ptr(),
                0,
                usize::try_from(attribute).unwrap_or(0),
                value,
                size,
                null_mut(),
                null(),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for ProcThreadAttrList {
    fn drop(&mut self) {
        if self.initialized {
            // SAFETY: `self.storage` was initialized by `InitializeProcThreadAttributeList`.
            unsafe {
                DeleteProcThreadAttributeList(self.as_mut_ptr());
            }
            self.initialized = false;
        }
    }
}

/// Executes a validated [`LaunchGrant`] inside a Hardened AppContainer + Job Object.
#[allow(clippy::too_many_lines)]
pub fn run_hardened_appcontainer(
    grant: &LaunchGrant,
    staging: &TaskStaging,
    ledger: &CleanupLedger,
    mut record: LedgerRecord,
    task_lock: ExclusiveFileLock,
    started_at: Instant,
) -> ExecutionReceipt {
    let mut task_lock = Some(task_lock);
    match &grant.network {
        NetworkIsolationPolicy::DenyAll => {}
        NetworkIsolationPolicy::ScopedOAuthLoopback { .. } => {
            record.appcontainer_profile = None;
            return failed_setup(
                grant,
                IsolationDenial::new(
                    DenialCode::LoopbackOAuthRequiresPsec,
                    "AppContainer blocks host-to-container loopback OAuth without forbidden admin LoopbackExempt",
                ),
                finalize_cleanup(None, staging, ledger, &mut record, task_lock.take()),
                started_at,
            );
        }
        NetworkIsolationPolicy::LoopbackProxy { .. } => {
            record.appcontainer_profile = None;
            return failed_setup(
                grant,
                IsolationDenial::new(
                    DenialCode::ProxyRequiresMxc,
                    "LoopbackProxy enforcement requires MXC ProcessContainer",
                ),
                finalize_cleanup(None, staging, ledger, &mut record, task_lock.take()),
                started_at,
            );
        }
    }

    let profile_name = record
        .appcontainer_profile
        .clone()
        .unwrap_or_else(|| ledger.expected_appcontainer_profile(grant.task_id));
    let profile = match AppContainerProfile::create(profile_name) {
        Ok(profile) => profile,
        Err(err) => {
            // Never delete a pre-existing colliding AppContainer profile we did not create.
            record.appcontainer_profile = None;
            let denial = IsolationDenial::new(DenialCode::SpawnFailed, err.to_string());
            let cleanup = finalize_cleanup(None, staging, ledger, &mut record, task_lock.take());
            return failed_setup(grant, denial, cleanup, started_at);
        }
    };

    if let Err(err) = grant_task_directory_acls(staging, profile.sid()) {
        let denial = IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!("failed to scope task staging ACLs: {err}"),
        );
        let cleanup = finalize_cleanup(
            Some(profile),
            staging,
            ledger,
            &mut record,
            task_lock.take(),
        );
        return failed_setup(grant, denial, cleanup, started_at);
    }

    let job = match Win32Job::create(JobConfig {
        max_memory_bytes: grant.limits.max_memory_bytes,
        active_process_limit: grant.limits.max_contained_processes,
        enforce_ui_limits: true,
    }) {
        Ok(job) => job,
        Err(err) => {
            let denial = IsolationDenial::new(
                DenialCode::JobVerificationFailed,
                format!("Win32Job creation failed: {err}"),
            );
            let cleanup = finalize_cleanup(
                Some(profile),
                staging,
                ledger,
                &mut record,
                task_lock.take(),
            );
            return failed_setup(grant, denial, cleanup, started_at);
        }
    };

    let launch_res =
        spawn_and_run_appcontainer(grant, staging, &profile, &job, ledger, &mut record);
    drop(job);
    let cleanup = finalize_cleanup(
        Some(profile),
        staging,
        ledger,
        &mut record,
        task_lock.take(),
    );

    match launch_res {
        Ok((termination, stdout, stderr)) => ExecutionReceipt {
            task_id: grant.task_id,
            grant_version: grant.grant_version,
            backend: IsolationBackend::HardenedAppContainer,
            termination,
            stdout: stdout.bytes,
            stderr: stderr.bytes,
            stdout_truncated: stdout.truncated,
            stderr_truncated: stderr.truncated,
            cleanup,
            duration_ms: elapsed_ms(started_at),
            warnings: Vec::new(),
        },
        Err(denial) => failed_setup(grant, denial, cleanup, started_at),
    }
}

fn grant_task_directory_acls(staging: &TaskStaging, sid: *mut c_void) -> io::Result<()> {
    // SAFETY: `sid` comes from a live `AppContainerProfile`.
    unsafe {
        grant_sid_directory_access(staging.input_dir(), sid, false)?;
        grant_sid_directory_access(staging.scratch_dir(), sid, true)?;
        grant_sid_directory_access(staging.home_dir(), sid, true)?;
    }
    Ok(())
}

#[allow(clippy::too_many_lines)]
fn spawn_and_run_appcontainer(
    grant: &LaunchGrant,
    staging: &TaskStaging,
    profile: &AppContainerProfile,
    job: &Win32Job,
    ledger: &CleanupLedger,
    record: &mut LedgerRecord,
) -> Result<
    (
        TerminationStatus,
        crate::io_bounded::BoundedStreamOutput,
        crate::io_bounded::BoundedStreamOutput,
    ),
    IsolationDenial,
> {
    let (stdin_r, stdin_w) = create_pipe_pair().map_err(|e| {
        IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!("CreatePipe stdin failed: {e}"),
        )
    })?;
    let (stdout_r, stdout_w) = create_pipe_pair().map_err(|e| {
        IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!("CreatePipe stdout failed: {e}"),
        )
    })?;
    let (stderr_r, stderr_w) = create_pipe_pair().map_err(|e| {
        IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!("CreatePipe stderr failed: {e}"),
        )
    })?;

    for child_handle in [stdin_r.as_raw(), stdout_w.as_raw(), stderr_w.as_raw()] {
        set_inheritable(child_handle, true).map_err(|e| {
            IsolationDenial::new(
                DenialCode::SpawnFailed,
                format!("SetHandleInformation failed: {e}"),
            )
        })?;
    }

    let attr_count = if grant.ui == UiIsolationMode::Disabled {
        3
    } else {
        2
    };
    let mut attr_list = ProcThreadAttrList::new(attr_count).map_err(|e| {
        IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!("InitializeProcThreadAttributeList failed: {e}"),
        )
    })?;

    let security_caps = SECURITY_CAPABILITIES {
        AppContainerSid: profile.sid(),
        Capabilities: null_mut(),
        CapabilityCount: 0,
        Reserved: 0,
    };
    attr_list
        .update(
            PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
            (&raw const security_caps).cast(),
            size_of::<SECURITY_CAPABILITIES>(),
        )
        .map_err(|e| {
            IsolationDenial::new(
                DenialCode::SpawnFailed,
                format!("UpdateProcThreadAttribute(SECURITY_CAPABILITIES) failed: {e}"),
            )
        })?;

    let handle_list: [HANDLE; 3] = [stdin_r.as_raw(), stdout_w.as_raw(), stderr_w.as_raw()];
    attr_list
        .update(
            PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
            handle_list.as_ptr().cast(),
            size_of::<[HANDLE; 3]>(),
        )
        .map_err(|e| {
            IsolationDenial::new(
                DenialCode::SpawnFailed,
                format!("UpdateProcThreadAttribute(HANDLE_LIST) failed: {e}"),
            )
        })?;

    let mitigation_policy = PROCESS_CREATION_MITIGATION_POLICY_WIN32K_SYSTEM_CALL_DISABLE_ALWAYS_ON;
    if grant.ui == UiIsolationMode::Disabled {
        attr_list
            .update(
                PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY,
                (&raw const mitigation_policy).cast(),
                size_of::<u64>(),
            )
            .map_err(|e| {
                IsolationDenial::new(
                    DenialCode::SpawnFailed,
                    format!("UpdateProcThreadAttribute(MITIGATION_POLICY) failed: {e}"),
                )
            })?;
    }

    let app_wide = to_wide_null(&grant.executable_path);
    let mut cmd_wide = build_command_line_wide(&grant.executable_path, &grant.args);
    let env_entries = build_curated_appcontainer_env(grant, staging);
    let env_wide = build_unicode_env_block(&env_entries);
    let working_dir = grant.working_directory.as_deref().map_or_else(
        || staging.scratch_dir().to_string_lossy().into_owned(),
        str::to_owned,
    );
    let working_dir_wide = to_wide_null(&working_dir);

    // SAFETY: `STARTUPINFOEXW` is a plain C struct safe to zero-initialize.
    let mut si: STARTUPINFOEXW = unsafe { zeroed() };
    si.StartupInfo.cb = u32::try_from(size_of::<STARTUPINFOEXW>()).unwrap_or(0);
    si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    si.StartupInfo.hStdInput = stdin_r.as_raw();
    si.StartupInfo.hStdOutput = stdout_w.as_raw();
    si.StartupInfo.hStdError = stderr_w.as_raw();
    si.lpAttributeList = attr_list.as_mut_ptr();

    // SAFETY: `PROCESS_INFORMATION` is a plain C struct safe to zero-initialize.
    let mut pi: PROCESS_INFORMATION = unsafe { zeroed() };
    let flags = CREATE_SUSPENDED
        | CREATE_NO_WINDOW
        | EXTENDED_STARTUPINFO_PRESENT
        | CREATE_UNICODE_ENVIRONMENT;

    // SAFETY: All pointers (`app_wide`, `cmd_wide`, `env_wide`, `working_dir_wide`, `si`, `pi`) and
    // attribute-list targets (`security_caps`, `handle_list`, `mitigation_policy`) remain live
    // across `CreateProcessW`.
    let created = unsafe {
        CreateProcessW(
            app_wide.as_ptr(),
            cmd_wide.as_mut_ptr(),
            null(),
            null(),
            1,
            flags,
            env_wide.as_ptr().cast(),
            working_dir_wide.as_ptr(),
            &raw const si.StartupInfo,
            &raw mut pi,
        )
    };
    drop(attr_list);

    if created == 0 {
        return Err(IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!("CreateProcessW failed: {}", io::Error::last_os_error()),
        ));
    }

    let proc_handle = OwnedHandle::from_raw(pi.hProcess).ok_or_else(|| {
        IsolationDenial::new(
            DenialCode::SpawnFailed,
            "CreateProcessW returned null hProcess",
        )
    })?;
    let thread_handle = OwnedHandle::from_raw(pi.hThread).ok_or_else(|| {
        IsolationDenial::new(
            DenialCode::SpawnFailed,
            "CreateProcessW returned null hThread",
        )
    })?;

    // Close parent ends of child pipes and stdin write end immediately.
    drop(stdin_r);
    drop(stdin_w);
    drop(stdout_w);
    drop(stderr_w);

    // Pre-resume fail-closed verification of Job membership + AppContainer token + SID + Low Integrity.
    if let Err(err) = job.assign_and_verify(&proc_handle) {
        abort_suspended_process(&proc_handle, job);
        return Err(IsolationDenial::new(
            DenialCode::JobVerificationFailed,
            format!("pre-resume job assignment/verification failed: {err}"),
        ));
    }

    // SAFETY: `profile.sid()` is a valid SID owned by `profile` for the entire function.
    if let Err(denial) = unsafe { verify_appcontainer_token(&proc_handle, profile.sid()) } {
        abort_suspended_process(&proc_handle, job);
        return Err(denial);
    }

    record.state = LedgerState::Running;
    if let Err(err) = ledger.update_record(record) {
        abort_suspended_process(&proc_handle, job);
        return Err(IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!("failed to transition ledger to Running: {err}"),
        ));
    }

    // SAFETY: `stdout_r` and `stderr_r` are valid owned Win32 pipe handles transferred to `File`.
    let stdout_file = unsafe { File::from_raw_handle(stdout_r.into_raw()) };
    // SAFETY: `stderr_r` is a valid owned Win32 pipe handle transferred to `File`.
    let stderr_file = unsafe { File::from_raw_handle(stderr_r.into_raw()) };
    let stdout_collector = BoundedCollector::spawn(stdout_file, grant.limits.max_stdout_bytes);
    let stderr_collector = BoundedCollector::spawn(stderr_file, grant.limits.max_stderr_bytes);

    // SAFETY: `thread_handle` is the primary suspended thread of the verified child process.
    let resume_res = unsafe { ResumeThread(thread_handle.as_raw()) };
    if resume_res == u32::MAX {
        abort_suspended_process(&proc_handle, job);
        let _ = stdout_collector.finish();
        let _ = stderr_collector.finish();
        return Err(IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!("ResumeThread failed: {}", io::Error::last_os_error()),
        ));
    }

    let status = wait_for_process_with_deadline(proc_handle.as_raw(), job, grant.limits.timeout_ms);
    let _ = job.terminate(0);
    let stdout_out = stdout_collector.finish();
    let stderr_out = stderr_collector.finish();

    Ok((status, stdout_out, stderr_out))
}

fn wait_for_process_with_deadline(
    process_handle: HANDLE,
    job: &Win32Job,
    timeout_ms: u64,
) -> TerminationStatus {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            let _ = job.terminate(1);
            // SAFETY: Bounded wait for process handle signaling after `TerminateJobObject`.
            unsafe {
                WaitForSingleObject(process_handle, 2_000);
            }
            return TerminationStatus::TimedOut;
        }
        let slice_ms = u32::try_from(remaining.as_millis().min(60_000)).unwrap_or(60_000);
        // SAFETY: `process_handle` is a valid Win32 process handle.
        let wait_rc = unsafe { WaitForSingleObject(process_handle, slice_ms) };
        if wait_rc == WAIT_OBJECT_0 {
            break;
        }
        if wait_rc != WAIT_TIMEOUT {
            let _ = job.terminate(1);
            return TerminationStatus::Exited { code: -1 };
        }
    }

    let mut exit_code: u32 = 0;
    // SAFETY: `process_handle` is signaled and `exit_code` is a valid stack `u32`.
    let got_exit = unsafe { GetExitCodeProcess(process_handle, &raw mut exit_code) };
    if let Some(reason) = job.drain_memory_limit_hit() {
        return TerminationStatus::LimitExceeded { reason };
    }
    if got_exit == 0 {
        return TerminationStatus::Exited { code: -1 };
    }
    TerminationStatus::Exited {
        code: i32::from_ne_bytes(exit_code.to_ne_bytes()),
    }
}

fn abort_suspended_process(proc_handle: &OwnedHandle, job: &Win32Job) {
    // SAFETY: `proc_handle` is a valid process handle created suspended.
    unsafe {
        TerminateProcess(proc_handle.as_raw(), 1);
    }
    let _ = job.terminate(1);
}

fn create_pipe_pair() -> io::Result<(OwnedHandle, OwnedHandle)> {
    let mut read_h: HANDLE = null_mut();
    let mut write_h: HANDLE = null_mut();
    // SAFETY: Both pointers are stack locals; default non-inheritable security attributes are used.
    let ok = unsafe { CreatePipe(&raw mut read_h, &raw mut write_h, null(), 0) };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    let r = OwnedHandle::from_raw(read_h).ok_or_else(io::Error::last_os_error)?;
    let w = OwnedHandle::from_raw(write_h).ok_or_else(io::Error::last_os_error)?;
    Ok((r, w))
}

fn set_inheritable(handle: HANDLE, inheritable: bool) -> io::Result<()> {
    let flags = if inheritable { HANDLE_FLAG_INHERIT } else { 0 };
    // SAFETY: `handle` is a valid pipe handle owned by the current process.
    let ok = unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, flags) };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn build_curated_appcontainer_env(
    grant: &LaunchGrant,
    staging: &TaskStaging,
) -> Vec<(String, String)> {
    let mut env = Vec::new();
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_owned());
    let win_dir = std::env::var("WINDIR").unwrap_or_else(|_| sys_root.clone());
    let local_app_data = std::env::var("LOCALAPPDATA")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| staging.home_dir().to_string_lossy().into_owned());

    env.push(("SystemRoot".to_owned(), sys_root));
    env.push(("WINDIR".to_owned(), win_dir));
    env.push(("LOCALAPPDATA".to_owned(), local_app_data));
    env.push((
        "USERPROFILE".to_owned(),
        staging.home_dir().to_string_lossy().into_owned(),
    ));
    env.push((
        "HOME".to_owned(),
        staging.home_dir().to_string_lossy().into_owned(),
    ));
    if !grant.preserve_host_localappdata {
        let scratch = staging.scratch_dir().to_string_lossy().into_owned();
        env.push(("TEMP".to_owned(), scratch.clone()));
        env.push(("TMP".to_owned(), scratch));
    }

    for (key, value) in &grant.env_overrides {
        env.retain(|(existing, _)| !existing.eq_ignore_ascii_case(key));
        env.push((key.clone(), value.clone()));
    }

    env
}

fn finalize_cleanup(
    profile: Option<AppContainerProfile>,
    staging: &TaskStaging,
    ledger: &CleanupLedger,
    record: &mut LedgerRecord,
    mut task_lock: Option<ExclusiveFileLock>,
) -> CleanupState {
    let mut errors = Vec::new();
    if let Some(profile) = profile
        && let Err(err) = profile.delete()
    {
        errors.push(err);
    }
    if let Err(err) = remove_dir_tree_no_follow(staging.root_dir()) {
        errors.push(format!("staging cleanup failed: {err}"));
    }

    if errors.is_empty() {
        drop(task_lock.take());
        if let Err(err) = ledger.mark_closed(record.task_id) {
            return CleanupState::Quarantined {
                reason: format!("failed to close ledger record: {err}"),
            };
        }
        CleanupState::Verified
    } else {
        let reason = errors.join("; ");
        let _ = ledger.mark_quarantined(record, reason.clone());
        drop(task_lock.take());
        CleanupState::Quarantined { reason }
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
        backend: IsolationBackend::HardenedAppContainer,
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn duplicate_appcontainer_profile_creation_fails_with_already_exists() {
        let name = format!("owncode.test.collision.{}", Uuid::new_v4().simple());
        let first = AppContainerProfile::create(name.clone()).unwrap();
        let err = AppContainerProfile::create(name.clone()).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        first.delete().unwrap();
    }
}
