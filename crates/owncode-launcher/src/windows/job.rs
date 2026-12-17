//! Win32 Job Object enforcement (`KILL_ON_JOB_CLOSE`, memory cap, process cap, UI limits, IOCP).

use std::io;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::IO::{CreateIoCompletionPort, GetQueuedCompletionStatus};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
    JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_JOB_MEMORY,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_UILIMIT_DESKTOP,
    JOB_OBJECT_UILIMIT_DISPLAYSETTINGS, JOB_OBJECT_UILIMIT_EXITWINDOWS,
    JOB_OBJECT_UILIMIT_GLOBALATOMS, JOB_OBJECT_UILIMIT_HANDLES, JOB_OBJECT_UILIMIT_READCLIPBOARD,
    JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS, JOB_OBJECT_UILIMIT_WRITECLIPBOARD,
    JOBOBJECT_ASSOCIATE_COMPLETION_PORT, JOBOBJECT_BASIC_UI_RESTRICTIONS,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectAssociateCompletionPortInformation,
    JobObjectBasicUIRestrictions, JobObjectExtendedLimitInformation, SetInformationJobObject,
    TerminateJobObject,
};
use windows_sys::Win32::System::SystemServices::{
    JOB_OBJECT_MSG_JOB_MEMORY_LIMIT, JOB_OBJECT_MSG_PROCESS_MEMORY_LIMIT,
};

use super::handle::OwnedHandle;

/// Configuration for a Win32 Job Object boundary.
#[derive(Debug, Clone, Copy)]
pub struct JobConfig {
    pub max_memory_bytes: u64,
    pub active_process_limit: u32,
    pub enforce_ui_limits: bool,
}

/// Owned Win32 Job Object paired with an I/O completion port for limit notifications.
#[derive(Debug)]
pub struct Win32Job {
    job: OwnedHandle,
    iocp: OwnedHandle,
}

impl Win32Job {
    /// Creates a configured Job Object with `KILL_ON_JOB_CLOSE`, memory/process limits,
    /// optional UI restrictions, and an associated completion port.
    pub fn create(config: JobConfig) -> io::Result<Self> {
        // SAFETY: Passing null security attributes and null name creates an anonymous private job.
        let raw_job = unsafe { CreateJobObjectW(null(), null()) };
        let job = OwnedHandle::from_raw(raw_job).ok_or_else(io::Error::last_os_error)?;

        // SAFETY: `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` is a plain C struct safe to zero-initialize.
        let mut ext: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
        ext.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            | JOB_OBJECT_LIMIT_JOB_MEMORY
            | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
            | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
        ext.BasicLimitInformation.ActiveProcessLimit = config.active_process_limit;
        ext.JobMemoryLimit = usize::try_from(config.max_memory_bytes).unwrap_or(usize::MAX);

        let ext_len = u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
            .map_err(|_| io::Error::other("job struct size overflow"))?;
        // SAFETY: `job` is valid and `ext` matches `JobObjectExtendedLimitInformation` size/layout.
        let ok = unsafe {
            SetInformationJobObject(
                job.as_raw(),
                JobObjectExtendedLimitInformation,
                (&raw const ext).cast(),
                ext_len,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }

        if config.enforce_ui_limits {
            let ui = JOBOBJECT_BASIC_UI_RESTRICTIONS {
                UIRestrictionsClass: JOB_OBJECT_UILIMIT_READCLIPBOARD
                    | JOB_OBJECT_UILIMIT_WRITECLIPBOARD
                    | JOB_OBJECT_UILIMIT_HANDLES
                    | JOB_OBJECT_UILIMIT_GLOBALATOMS
                    | JOB_OBJECT_UILIMIT_DESKTOP
                    | JOB_OBJECT_UILIMIT_DISPLAYSETTINGS
                    | JOB_OBJECT_UILIMIT_EXITWINDOWS
                    | JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS,
            };
            let ui_len = u32::try_from(size_of::<JOBOBJECT_BASIC_UI_RESTRICTIONS>())
                .map_err(|_| io::Error::other("ui limit struct size overflow"))?;
            // SAFETY: `job` is valid and `ui` matches `JobObjectBasicUIRestrictions`.
            let ok = unsafe {
                SetInformationJobObject(
                    job.as_raw(),
                    JobObjectBasicUIRestrictions,
                    (&raw const ui).cast(),
                    ui_len,
                )
            };
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
        }

        // SAFETY: `CreateIoCompletionPort(INVALID_HANDLE_VALUE, ...)` allocates a standalone IOCP.
        let raw_iocp = unsafe { CreateIoCompletionPort(INVALID_HANDLE_VALUE, null_mut(), 0, 1) };
        let iocp = OwnedHandle::from_raw(raw_iocp).ok_or_else(io::Error::last_os_error)?;

        let assoc = JOBOBJECT_ASSOCIATE_COMPLETION_PORT {
            CompletionKey: job.as_raw(),
            CompletionPort: iocp.as_raw(),
        };
        let assoc_len = u32::try_from(size_of::<JOBOBJECT_ASSOCIATE_COMPLETION_PORT>())
            .map_err(|_| io::Error::other("iocp assoc struct size overflow"))?;
        // SAFETY: `job` and `iocp` are live handles for the duration of `Win32Job`.
        let ok = unsafe {
            SetInformationJobObject(
                job.as_raw(),
                JobObjectAssociateCompletionPortInformation,
                (&raw const assoc).cast(),
                assoc_len,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }

        Ok(Self { job, iocp })
    }

    /// Assigns `process_handle` to the job and verifies membership via `IsProcessInJob`.
    pub fn assign_and_verify(&self, process_handle: &OwnedHandle) -> io::Result<()> {
        // SAFETY: Both `self.job` and `process_handle` are valid Win32 handles.
        let assigned =
            unsafe { AssignProcessToJobObject(self.job.as_raw(), process_handle.as_raw()) };
        if assigned == 0 {
            return Err(io::Error::last_os_error());
        }

        let mut in_job = 0i32;
        // SAFETY: `in_job` points to a valid `BOOL` out-parameter.
        let queried =
            unsafe { IsProcessInJob(process_handle.as_raw(), self.job.as_raw(), &raw mut in_job) };
        if queried == 0 {
            return Err(io::Error::last_os_error());
        }
        if in_job == 0 {
            return Err(io::Error::other(
                "IsProcessInJob returned FALSE immediately after AssignProcessToJobObject",
            ));
        }

        Ok(())
    }

    /// Forcefully terminates every process in the job tree with `exit_code`.
    pub fn terminate(&self, exit_code: u32) -> io::Result<()> {
        // SAFETY: `self.job` is an active job object handle.
        let ok = unsafe { TerminateJobObject(self.job.as_raw(), exit_code) };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Non-blockingly drains all queued completion events and reports whether the job memory
    /// ceiling was exceeded during execution.
    pub fn drain_memory_limit_hit(&self) -> Option<String> {
        let mut hit = None;
        loop {
            let mut msg: u32 = 0;
            let mut key: usize = 0;
            let mut overlapped = null_mut();
            // SAFETY: Pointers refer to stack locals and `0` timeout performs a non-blocking poll.
            let ok = unsafe {
                GetQueuedCompletionStatus(
                    self.iocp.as_raw(),
                    &raw mut msg,
                    &raw mut key,
                    &raw mut overlapped,
                    0,
                )
            };
            if ok == 0 {
                break;
            }
            if msg == JOB_OBJECT_MSG_JOB_MEMORY_LIMIT {
                hit = Some("Win32 JobMemoryLimit exceeded".to_owned());
            } else if msg == JOB_OBJECT_MSG_PROCESS_MEMORY_LIMIT && hit.is_none() {
                hit = Some("Win32 ProcessMemoryLimit exceeded".to_owned());
            }
        }
        hit
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::IO::PostQueuedCompletionStatus;

    #[test]
    fn drain_memory_limit_hit_drains_past_256_packets() {
        let job = Win32Job::create(JobConfig {
            max_memory_bytes: 64 * 1024 * 1024,
            active_process_limit: 1,
            enforce_ui_limits: false,
        })
        .unwrap();

        for _ in 0..300 {
            // SAFETY: Posting synthetic benign packet to our private IOCP handle.
            let ok = unsafe { PostQueuedCompletionStatus(job.iocp.as_raw(), 0, 0, null()) };
            assert_ne!(ok, 0);
        }
        // SAFETY: Posting `JOB_OBJECT_MSG_JOB_MEMORY_LIMIT` after 300 packets verifies unbounded drain.
        let ok = unsafe {
            PostQueuedCompletionStatus(
                job.iocp.as_raw(),
                JOB_OBJECT_MSG_JOB_MEMORY_LIMIT,
                0,
                null(),
            )
        };
        assert_ne!(ok, 0);

        assert_eq!(
            job.drain_memory_limit_hit().as_deref(),
            Some("Win32 JobMemoryLimit exceeded")
        );
    }
}
