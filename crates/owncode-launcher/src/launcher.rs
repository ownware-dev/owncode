//! Backend selection, fail-closed grant execution, and quarantine reconciliation.

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use owncode_core::{
    CleanupState, DenialCode, ExecutionReceipt, HostIsolationCapabilities, IsolationBackend,
    IsolationDenial, LaunchGrant, LaunchPurpose, NetworkIsolationPolicy, TerminationStatus,
};
use uuid::Uuid;

use crate::cleanup::{BacklogReport, CleanupLedger, LedgerRecord, LedgerState, ReconcileReport};
use crate::liveness::{ExclusiveFileLock, OwnerMetadata, current_owner_metadata};
use crate::staging::{TaskStaging, open_verified_executable, remove_dir_tree_no_follow};
use crate::state_root::ensure_private_state_root;

#[cfg(windows)]
use crate::windows;

/// Default maximum count of unresolved/quarantined tasks before new launches fail closed.
pub const DEFAULT_MAX_QUARANTINED_BACKLOG: usize = 8;

/// Platform-isolated process launcher enforcing `ADR-0011` and `docs/agent-isolation.md`.
#[derive(Debug, Clone)]
pub struct IsolatedLauncher {
    state_root: PathBuf,
    mxc_helper_path: Option<PathBuf>,
    max_quarantined_backlog: usize,
    owner_generation: Uuid,
    owner_lock: Arc<Mutex<Option<ExclusiveFileLock>>>,
}

impl IsolatedLauncher {
    /// Creates a launcher storing per-task staging directories and cleanup records under `state_root`.
    pub fn new(state_root: impl Into<PathBuf>) -> Self {
        Self {
            state_root: state_root.into(),
            mxc_helper_path: None,
            max_quarantined_backlog: DEFAULT_MAX_QUARANTINED_BACKLOG,
            owner_generation: Uuid::new_v4(),
            owner_lock: Arc::new(Mutex::new(None)),
        }
    }

    /// Returns the owner identity metadata associated with this launcher instance.
    pub fn owner_metadata(&self) -> OwnerMetadata {
        current_owner_metadata(self.owner_generation)
    }

    /// Acquires and holds the kernel-managed `owner.lock` for this launcher instance under `state_root`.
    pub fn acquire_owner_lock(&self) -> io::Result<()> {
        let mut guard = self
            .owner_lock
            .lock()
            .map_err(|_| io::Error::other("owner_lock mutex poisoned"))?;
        if guard.is_some() {
            return Ok(());
        }
        ensure_private_state_root(&self.state_root)?;
        let lock = ExclusiveFileLock::acquire(
            &self.state_root.join("owner.lock"),
            &self.owner_metadata(),
        )?;
        *guard = Some(lock);
        Ok(())
    }

    /// Releases the held `owner.lock` for this launcher instance, if any.
    pub fn release_owner_lock(&self) {
        if let Ok(mut guard) = self.owner_lock.lock() {
            drop(guard.take());
        }
    }

    /// Configures an explicit path to the isolated `owncode-mxc-helper` binary.
    #[must_use]
    pub fn with_mxc_helper(mut self, helper_path: impl Into<PathBuf>) -> Self {
        self.mxc_helper_path = Some(helper_path.into());
        self
    }

    /// Configures the maximum unresolved/quarantined record backlog allowed before blocking new launches.
    #[must_use]
    pub fn with_max_quarantined_backlog(mut self, max_backlog: usize) -> Self {
        self.max_quarantined_backlog = max_backlog;
        self
    }

    pub fn state_root(&self) -> &Path {
        &self.state_root
    }

    /// Probes the local host's available isolation backends without executing any untrusted code.
    pub fn probe_host(&self) -> HostIsolationCapabilities {
        #[cfg(windows)]
        {
            let helper = windows::mxc_bridge::discover_mxc_helper(self.mxc_helper_path.as_deref());
            let (mxc_probe, mxc_psec_qualified) = match &helper {
                Some(path) => match windows::mxc_bridge::probe_mxc_helper(path) {
                    Ok(report) => {
                        let qualified =
                            windows::mxc_bridge::is_mxc_psec_qualified(&report).unwrap_or(false);
                        (Some(report), qualified)
                    }
                    Err(_) => (None, false),
                },
                None => (None, false),
            };

            HostIsolationCapabilities {
                os: std::env::consts::OS.to_owned(),
                arch: std::env::consts::ARCH.to_owned(),
                hardened_appcontainer_available: true,
                mxc_helper_path: helper.map(|p| p.to_string_lossy().into_owned()),
                mxc_probe,
                mxc_psec_qualified,
            }
        }

        #[cfg(not(windows))]
        {
            HostIsolationCapabilities {
                os: std::env::consts::OS.to_owned(),
                arch: std::env::consts::ARCH.to_owned(),
                hardened_appcontainer_available: false,
                mxc_helper_path: None,
                mxc_probe: None,
                mxc_psec_qualified: false,
            }
        }
    }

    /// Resolves the exact [`IsolationBackend`] for `grant`, failing closed instead of weakening
    /// boundaries or silently downgrading an explicit backend request.
    pub fn select_backend(
        &self,
        grant: &LaunchGrant,
        caps: &HostIsolationCapabilities,
    ) -> Result<IsolationBackend, IsolationDenial> {
        grant.validate()?;

        if let Some(preferred) = grant.preferred_backend {
            return select_explicit_backend(preferred, grant, caps);
        }

        match &grant.network {
            NetworkIsolationPolicy::ScopedOAuthLoopback { .. } => {
                check_mxc_available(caps, DenialCode::LoopbackOAuthRequiresPsec)?;
                return Ok(IsolationBackend::MxcProcessContainer);
            }
            NetworkIsolationPolicy::LoopbackProxy { .. } => {
                check_mxc_available(caps, DenialCode::ProxyRequiresMxc)?;
                return Ok(IsolationBackend::MxcProcessContainer);
            }
            NetworkIsolationPolicy::DenyAll => {}
        }

        match grant.purpose {
            LaunchPurpose::OfficialCliTask | LaunchPurpose::OfficialCliOAuthLogin => {
                if caps.mxc_psec_qualified {
                    Ok(IsolationBackend::MxcProcessContainer)
                } else if caps.hardened_appcontainer_available {
                    Ok(IsolationBackend::HardenedAppContainer)
                } else {
                    Err(IsolationDenial::new(
                        DenialCode::NoQualifiedBackend,
                        "no qualified OS isolation backend is available on this host",
                    ))
                }
            }
            LaunchPurpose::VersionProbe | LaunchPurpose::FixedHelper => {
                if caps.hardened_appcontainer_available {
                    Ok(IsolationBackend::HardenedAppContainer)
                } else if caps.mxc_psec_qualified {
                    Ok(IsolationBackend::MxcProcessContainer)
                } else {
                    Err(IsolationDenial::new(
                        DenialCode::NoQualifiedBackend,
                        "no qualified OS isolation backend is available on this host",
                    ))
                }
            }
        }
    }

    /// Validates, stages, launches, supervises, and cleans up one isolated execution.
    pub fn execute(&self, grant: &LaunchGrant) -> ExecutionReceipt {
        let started_at = Instant::now();
        self.execute_inner(grant, started_at, None)
    }

    #[cfg(test)]
    fn execute_with_post_staging_hook<'a, F>(
        &self,
        grant: &LaunchGrant,
        post_staging_hook: F,
    ) -> ExecutionReceipt
    where
        F: FnOnce(&TaskStaging) + 'a,
    {
        let started_at = Instant::now();
        self.execute_inner(grant, started_at, Some(Box::new(post_staging_hook)))
    }

    fn execute_inner(
        &self,
        grant: &LaunchGrant,
        started_at: Instant,
        post_staging_hook: Option<PostStagingHook<'_>>,
    ) -> ExecutionReceipt {
        let prepared = match self.prepare_execution(grant, started_at, post_staging_hook) {
            Ok(prepared) => prepared,
            Err(receipt) => return *receipt,
        };

        dispatch_execution(
            grant,
            prepared.backend,
            &prepared.ledger,
            &prepared.staging,
            prepared.record,
            prepared.task_lock,
            prepared.exe_guard,
            prepared.mxc_helper_path.as_deref(),
            started_at,
        )
    }

    #[allow(clippy::too_many_lines)]
    fn prepare_execution(
        &self,
        grant: &LaunchGrant,
        started_at: Instant,
        post_staging_hook: Option<PostStagingHook<'_>>,
    ) -> Result<PreparedExecution, Box<ExecutionReceipt>> {
        if let Err(denial) = grant.validate() {
            return Err(Box::new(denied_before_staging(
                grant,
                IsolationBackend::Unsupported,
                denial,
                started_at,
            )));
        }

        if let Err(err) = self.acquire_owner_lock() {
            return Err(Box::new(denied_before_staging(
                grant,
                IsolationBackend::Unsupported,
                IsolationDenial::new(
                    DenialCode::SpawnFailed,
                    format!("failed to acquire owner liveness lock: {err}"),
                ),
                started_at,
            )));
        }

        let ledger = CleanupLedger::new(&self.state_root).map_err(|err| {
            Box::new(denied_before_staging(
                grant,
                IsolationBackend::Unsupported,
                IsolationDenial::new(
                    DenialCode::SpawnFailed,
                    format!("failed to initialize cleanup ledger: {err}"),
                ),
                started_at,
            ))
        })?;

        match ledger.count_unfinished_or_quarantined() {
            Ok(count) if count >= self.max_quarantined_backlog => {
                return Err(Box::new(denied_before_staging(
                    grant,
                    IsolationBackend::Unsupported,
                    IsolationDenial::new(
                        DenialCode::CleanupBacklogExceeded,
                        format!(
                            "quarantine/unfinished cleanup backlog ({count}) reached limit ({})",
                            self.max_quarantined_backlog
                        ),
                    ),
                    started_at,
                )));
            }
            Ok(_) => {}
            Err(err) => {
                return Err(Box::new(denied_before_staging(
                    grant,
                    IsolationBackend::Unsupported,
                    IsolationDenial::new(
                        DenialCode::CleanupBacklogExceeded,
                        format!("failed to inspect cleanup ledger: {err}"),
                    ),
                    started_at,
                )));
            }
        }

        let caps = self.probe_host();
        let backend = self.select_backend(grant, &caps).map_err(|denial| {
            Box::new(denied_before_staging(
                grant,
                IsolationBackend::Unsupported,
                denial,
                started_at,
            ))
        })?;

        let exe_guard = open_verified_executable(
            Path::new(&grant.executable_path),
            grant.executable_sha256.as_deref(),
        )
        .map_err(|denial| Box::new(denied_before_staging(grant, backend, denial, started_at)))?;

        let owner_meta = self.owner_metadata();
        let mut record = LedgerRecord {
            task_id: grant.task_id,
            backend,
            staging_dir: ledger
                .expected_staging_dir(grant.task_id)
                .to_string_lossy()
                .into_owned(),
            appcontainer_profile: (backend == IsolationBackend::HardenedAppContainer)
                .then(|| ledger.expected_appcontainer_profile(grant.task_id)),
            state: LedgerState::Reserved,
            last_error: None,
            owner: Some(owner_meta.clone()),
        };

        // Reserve exclusively in the ledger BEFORE creating any directory or OS profile.
        if let Err(err) = ledger.reserve_record(&record) {
            return Err(Box::new(denied_before_staging(
                grant,
                backend,
                IsolationDenial::new(
                    DenialCode::SpawnFailed,
                    format!("failed to reserve cleanup ledger record: {err}"),
                ),
                started_at,
            )));
        }

        let task_lock = match ledger.acquire_task_lock(grant.task_id, &owner_meta) {
            Ok(lock) => lock,
            Err(err) => {
                record.appcontainer_profile = None;
                let cleanup = match ledger.mark_closed(grant.task_id) {
                    Ok(()) => CleanupState::Verified,
                    Err(close_err) => {
                        let reason = format!(
                            "task lock failed ({err}) and closing reservation failed: {close_err}"
                        );
                        let _ = ledger.mark_quarantined(&mut record, reason.clone());
                        CleanupState::Quarantined { reason }
                    }
                };
                return Err(Box::new(ExecutionReceipt {
                    task_id: grant.task_id,
                    grant_version: grant.grant_version,
                    backend,
                    termination: TerminationStatus::SetupFailed(IsolationDenial::new(
                        DenialCode::SpawnFailed,
                        format!("failed to acquire per-task liveness lock: {err}"),
                    )),
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                    stdout_truncated: false,
                    stderr_truncated: false,
                    cleanup,
                    duration_ms: u64::try_from(started_at.elapsed().as_millis())
                        .unwrap_or(u64::MAX),
                    warnings: Vec::new(),
                }));
            }
        };

        let staging = match TaskStaging::create(&self.state_root, grant.task_id) {
            Ok(staging) => staging,
            Err(err) => {
                record.appcontainer_profile = None;
                drop(task_lock);
                let cleanup = match ledger.mark_closed(grant.task_id) {
                    Ok(()) => CleanupState::Verified,
                    Err(close_err) => {
                        let reason = format!(
                            "staging failed ({err}) and closing reservation failed: {close_err}"
                        );
                        let _ = ledger.mark_quarantined(&mut record, reason.clone());
                        CleanupState::Quarantined { reason }
                    }
                };
                return Err(Box::new(ExecutionReceipt {
                    task_id: grant.task_id,
                    grant_version: grant.grant_version,
                    backend,
                    termination: TerminationStatus::SetupFailed(IsolationDenial::new(
                        DenialCode::SpawnFailed,
                        format!("failed to create task staging directory: {err}"),
                    )),
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                    stdout_truncated: false,
                    stderr_truncated: false,
                    cleanup,
                    duration_ms: u64::try_from(started_at.elapsed().as_millis())
                        .unwrap_or(u64::MAX),
                    warnings: Vec::new(),
                }));
            }
        };

        if let Some(hook) = post_staging_hook {
            hook(&staging);
        }

        if let Err(denial) = staging.materialize_inputs(&grant.inputs) {
            record.appcontainer_profile = None;
            let cleanup = cleanup_staging_and_close_or_quarantine(
                &staging,
                &ledger,
                &mut record,
                Some(task_lock),
            );
            return Err(Box::new(ExecutionReceipt {
                task_id: grant.task_id,
                grant_version: grant.grant_version,
                backend,
                termination: TerminationStatus::SetupFailed(denial),
                stdout: Vec::new(),
                stderr: Vec::new(),
                stdout_truncated: false,
                stderr_truncated: false,
                cleanup,
                duration_ms: u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX),
                warnings: Vec::new(),
            }));
        }

        record.state = LedgerState::Prepared;
        if let Err(err) = ledger.update_record(&record) {
            record.appcontainer_profile = None;
            let cleanup = cleanup_staging_and_close_or_quarantine(
                &staging,
                &ledger,
                &mut record,
                Some(task_lock),
            );
            return Err(Box::new(ExecutionReceipt {
                task_id: grant.task_id,
                grant_version: grant.grant_version,
                backend,
                termination: TerminationStatus::SetupFailed(IsolationDenial::new(
                    DenialCode::SpawnFailed,
                    format!("failed to transition ledger to Prepared: {err}"),
                )),
                stdout: Vec::new(),
                stderr: Vec::new(),
                stdout_truncated: false,
                stderr_truncated: false,
                cleanup,
                duration_ms: u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX),
                warnings: Vec::new(),
            }));
        }

        Ok(PreparedExecution {
            backend,
            ledger,
            staging,
            record,
            task_lock,
            exe_guard,
            mxc_helper_path: caps.mxc_helper_path,
        })
    }

    /// Inspects unfinished, quarantined, malformed, mismatched, and orphaned launcher artifacts.
    pub fn inspect_backlog(&self) -> io::Result<BacklogReport> {
        CleanupLedger::new(&self.state_root)?.inspect_backlog()
    }

    /// Retries deterministic cleanup for quarantined or interrupted task records while leaving
    /// live tasks untouched and isolating malformed or mismatched entries into forensic quarantine.
    pub fn reconcile_quarantine_report(&self) -> io::Result<ReconcileReport> {
        let ledger = CleanupLedger::new(&self.state_root)?;

        #[cfg(windows)]
        {
            ledger.reconcile_report_with(windows::appcontainer::delete_profile_by_name)
        }

        #[cfg(not(windows))]
        {
            ledger.reconcile_report_with(|_| Ok(()))
        }
    }

    /// Retries cleanup for any quarantined or interrupted task records under `state_root`.
    pub fn reconcile_quarantine(&self) -> usize {
        self.reconcile_quarantine_report()
            .map_or(0, |report| report.reconciled)
    }
}

type PostStagingHook<'a> = Box<dyn FnOnce(&TaskStaging) + 'a>;

struct PreparedExecution {
    backend: IsolationBackend,
    ledger: CleanupLedger,
    staging: TaskStaging,
    record: LedgerRecord,
    task_lock: ExclusiveFileLock,
    exe_guard: File,
    mxc_helper_path: Option<String>,
}

fn cleanup_staging_and_close_or_quarantine(
    staging: &TaskStaging,
    ledger: &CleanupLedger,
    record: &mut LedgerRecord,
    mut task_lock: Option<ExclusiveFileLock>,
) -> CleanupState {
    match remove_dir_tree_no_follow(staging.root_dir()) {
        Ok(()) => {
            drop(task_lock.take());
            match ledger.mark_closed(record.task_id) {
                Ok(()) => CleanupState::Verified,
                Err(err) => {
                    let reason = format!("failed to close ledger record: {err}");
                    let _ = ledger.mark_quarantined(record, reason.clone());
                    CleanupState::Quarantined { reason }
                }
            }
        }
        Err(err) => {
            let reason = format!("staging cleanup failed: {err}");
            let _ = ledger.mark_quarantined(record, reason.clone());
            drop(task_lock.take());
            CleanupState::Quarantined { reason }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn dispatch_execution(
    grant: &LaunchGrant,
    backend: IsolationBackend,
    ledger: &CleanupLedger,
    staging: &TaskStaging,
    mut record: LedgerRecord,
    task_lock: ExclusiveFileLock,
    _exe_guard: File,
    mxc_helper_path: Option<&str>,
    started_at: Instant,
) -> ExecutionReceipt {
    #[cfg(windows)]
    {
        match backend {
            IsolationBackend::HardenedAppContainer => {
                windows::appcontainer::run_hardened_appcontainer(
                    grant, staging, ledger, record, task_lock, started_at,
                )
            }
            IsolationBackend::MxcProcessContainer => {
                let Some(helper_path) = mxc_helper_path else {
                    record.appcontainer_profile = None;
                    let cleanup = cleanup_staging_and_close_or_quarantine(
                        staging,
                        ledger,
                        &mut record,
                        Some(task_lock),
                    );
                    return setup_failed_receipt(
                        grant,
                        backend,
                        DenialCode::MxcHelperUnavailable,
                        "MXC helper path disappeared before launch",
                        cleanup,
                        started_at,
                    );
                };
                windows::mxc_bridge::run_mxc_container(
                    Path::new(helper_path),
                    grant,
                    staging,
                    ledger,
                    record,
                    task_lock,
                    started_at,
                )
            }
            IsolationBackend::Unsupported => {
                record.appcontainer_profile = None;
                let cleanup = cleanup_staging_and_close_or_quarantine(
                    staging,
                    ledger,
                    &mut record,
                    Some(task_lock),
                );
                setup_failed_receipt(
                    grant,
                    backend,
                    DenialCode::NoQualifiedBackend,
                    "no qualified OS backend",
                    cleanup,
                    started_at,
                )
            }
        }
    }

    #[cfg(not(windows))]
    {
        let _ = mxc_helper_path;
        record.appcontainer_profile = None;
        let cleanup =
            cleanup_staging_and_close_or_quarantine(staging, ledger, &mut record, Some(task_lock));
        ExecutionReceipt {
            task_id: grant.task_id,
            grant_version: grant.grant_version,
            backend: IsolationBackend::Unsupported,
            termination: TerminationStatus::SetupFailed(IsolationDenial::new(
                DenialCode::NoQualifiedBackend,
                "isolated execution backend is not yet qualified on this OS",
            )),
            stdout: Vec::new(),
            stderr: Vec::new(),
            stdout_truncated: false,
            stderr_truncated: false,
            cleanup,
            duration_ms: u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX),
            warnings: Vec::new(),
        }
    }
}

fn select_explicit_backend(
    preferred: IsolationBackend,
    grant: &LaunchGrant,
    caps: &HostIsolationCapabilities,
) -> Result<IsolationBackend, IsolationDenial> {
    match preferred {
        IsolationBackend::Unsupported => Err(IsolationDenial::new(
            DenialCode::NoQualifiedBackend,
            "IsolationBackend::Unsupported cannot execute tasks",
        )),
        IsolationBackend::MxcProcessContainer => {
            check_mxc_available(caps, DenialCode::NoQualifiedBackend)?;
            Ok(IsolationBackend::MxcProcessContainer)
        }
        IsolationBackend::HardenedAppContainer => {
            if matches!(
                grant.network,
                NetworkIsolationPolicy::ScopedOAuthLoopback { .. }
            ) {
                return Err(IsolationDenial::new(
                    DenialCode::LoopbackOAuthRequiresPsec,
                    "HardenedAppContainer cannot serve host-to-container OAuth loopback without admin LoopbackExempt",
                ));
            }
            if matches!(grant.network, NetworkIsolationPolicy::LoopbackProxy { .. }) {
                return Err(IsolationDenial::new(
                    DenialCode::ProxyRequiresMxc,
                    "LoopbackProxy requires MXC ProcessContainer",
                ));
            }
            if !caps.hardened_appcontainer_available {
                return Err(IsolationDenial::new(
                    DenialCode::NoQualifiedBackend,
                    "HardenedAppContainer is unavailable on this OS",
                ));
            }
            Ok(IsolationBackend::HardenedAppContainer)
        }
    }
}

fn check_mxc_available(
    caps: &HostIsolationCapabilities,
    missing_code: DenialCode,
) -> Result<(), IsolationDenial> {
    if let Some(report) = &caps.mxc_probe
        && (report.is_utc_routed || report.required_collection_eligible)
    {
        return Err(IsolationDenial::new(
            DenialCode::MxcTelemetryNotDisabled,
            "MXC helper reported Microsoft UTC/Required telemetry enabled",
        ));
    }
    if caps.mxc_helper_path.is_none() {
        let code = if missing_code == DenialCode::NoQualifiedBackend {
            DenialCode::MxcHelperUnavailable
        } else {
            missing_code
        };
        return Err(IsolationDenial::new(
            code,
            "owncode-mxc-helper executable is unavailable",
        ));
    }
    if !caps.mxc_psec_qualified {
        return Err(IsolationDenial::new(
            missing_code,
            "MXC ProcessContainer (native PSEC base-container) is not qualified on this host",
        ));
    }
    Ok(())
}

fn setup_failed_receipt(
    grant: &LaunchGrant,
    backend: IsolationBackend,
    code: DenialCode,
    reason: &str,
    cleanup: CleanupState,
    started_at: Instant,
) -> ExecutionReceipt {
    ExecutionReceipt {
        task_id: grant.task_id,
        grant_version: grant.grant_version,
        backend,
        termination: TerminationStatus::SetupFailed(IsolationDenial::new(code, reason)),
        stdout: Vec::new(),
        stderr: Vec::new(),
        stdout_truncated: false,
        stderr_truncated: false,
        cleanup,
        duration_ms: u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX),
        warnings: Vec::new(),
    }
}

fn denied_before_staging(
    grant: &LaunchGrant,
    backend: IsolationBackend,
    denial: IsolationDenial,
    started_at: Instant,
) -> ExecutionReceipt {
    ExecutionReceipt {
        task_id: grant.task_id,
        grant_version: grant.grant_version,
        backend,
        termination: TerminationStatus::SetupFailed(denial),
        stdout: Vec::new(),
        stderr: Vec::new(),
        stdout_truncated: false,
        stderr_truncated: false,
        cleanup: CleanupState::Verified,
        duration_ms: u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX),
        warnings: Vec::new(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use owncode_core::{GRANT_SCHEMA_VERSION, ResourceLimits, UiIsolationMode};
    use tempfile::tempdir;
    use uuid::Uuid;

    fn base_grant(purpose: LaunchPurpose) -> LaunchGrant {
        LaunchGrant {
            grant_version: GRANT_SCHEMA_VERSION,
            task_id: Uuid::new_v4(),
            purpose,
            executable_path: "C:\\Windows\\System32\\cmd.exe".to_owned(),
            executable_sha256: None,
            args: Vec::new(),
            working_directory: None,
            env_overrides: Vec::new(),
            preserve_host_localappdata: false,
            inputs: Vec::new(),
            readonly_paths: Vec::new(),
            readwrite_paths: Vec::new(),
            denied_paths: Vec::new(),
            ui: UiIsolationMode::Disabled,
            network: NetworkIsolationPolicy::DenyAll,
            limits: ResourceLimits::fixed_helper_defaults(),
            preferred_backend: None,
        }
    }

    fn caps_both() -> HostIsolationCapabilities {
        HostIsolationCapabilities {
            os: "windows".to_owned(),
            arch: "x86_64".to_owned(),
            hardened_appcontainer_available: true,
            mxc_helper_path: Some("owncode-mxc-helper.exe".to_owned()),
            mxc_probe: None,
            mxc_psec_qualified: true,
        }
    }

    #[test]
    fn oauth_loopback_denies_appcontainer_and_requires_psec() {
        let tmp = tempdir().unwrap();
        let launcher = IsolatedLauncher::new(tmp.path());
        let mut grant = base_grant(LaunchPurpose::OfficialCliOAuthLogin);
        grant.network = NetworkIsolationPolicy::ScopedOAuthLoopback { allow_egress: true };

        let mut no_mxc = caps_both();
        no_mxc.mxc_psec_qualified = false;
        let err = launcher.select_backend(&grant, &no_mxc).unwrap_err();
        assert_eq!(err.code, DenialCode::LoopbackOAuthRequiresPsec);

        grant.preferred_backend = Some(IsolationBackend::HardenedAppContainer);
        let err = launcher.select_backend(&grant, &caps_both()).unwrap_err();
        assert_eq!(err.code, DenialCode::LoopbackOAuthRequiresPsec);
    }

    #[test]
    fn explicit_mxc_never_silently_downgrades_to_appcontainer() {
        let tmp = tempdir().unwrap();
        let launcher = IsolatedLauncher::new(tmp.path());
        let mut grant = base_grant(LaunchPurpose::FixedHelper);
        grant.preferred_backend = Some(IsolationBackend::MxcProcessContainer);

        let mut no_mxc = caps_both();
        no_mxc.mxc_psec_qualified = false;
        let err = launcher.select_backend(&grant, &no_mxc).unwrap_err();
        assert_eq!(err.code, DenialCode::NoQualifiedBackend);
    }

    #[cfg(windows)]
    #[test]
    fn duplicate_task_id_fails_closed_without_clobbering_existing_record() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let launcher = IsolatedLauncher::new(&state_root);
        let ledger = CleanupLedger::new(&state_root).unwrap();

        let task_id = Uuid::new_v4();
        let existing_staging = TaskStaging::create(&state_root, task_id).unwrap();
        std::fs::write(existing_staging.scratch_dir().join("keep.txt"), b"original").unwrap();
        let expected_profile = ledger.expected_appcontainer_profile(task_id);
        let original_record = LedgerRecord {
            task_id,
            backend: IsolationBackend::HardenedAppContainer,
            staging_dir: existing_staging.root_dir().to_string_lossy().into_owned(),
            appcontainer_profile: Some(expected_profile.clone()),
            state: LedgerState::Running,
            last_error: None,
            owner: None,
        };
        ledger.reserve_record(&original_record).unwrap();

        let mut grant = base_grant(LaunchPurpose::FixedHelper);
        grant.task_id = task_id;
        grant.preferred_backend = Some(IsolationBackend::HardenedAppContainer);

        let receipt = launcher.execute(&grant);
        match receipt.termination {
            TerminationStatus::SetupFailed(d) => assert_eq!(d.code, DenialCode::SpawnFailed),
            other => panic!("expected SetupFailed(SpawnFailed), got {other:?}"),
        }
        assert_eq!(
            std::fs::read(existing_staging.scratch_dir().join("keep.txt")).unwrap(),
            b"original"
        );
        let persisted = ledger.read_record(task_id).unwrap();
        assert_eq!(persisted.state, LedgerState::Running);
        assert_eq!(
            persisted.appcontainer_profile.as_deref(),
            Some(expected_profile.as_str())
        );
    }

    #[cfg(windows)]
    #[test]
    fn failed_materialize_cleanup_quarantines_ledger_and_reconciles() {
        use std::os::windows::fs::OpenOptionsExt;

        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let launcher = IsolatedLauncher::new(&state_root);

        let src = tmp.path().join("src.txt");
        std::fs::write(&src, b"hello").unwrap();

        let mut grant = base_grant(LaunchPurpose::FixedHelper);
        grant.preferred_backend = Some(IsolationBackend::HardenedAppContainer);
        grant.inputs.push(owncode_core::SelectedInput {
            logical_name: "src.txt".to_owned(),
            source_path: src.to_string_lossy().into_owned(),
            expected_sha256: "f".repeat(64),
            expected_bytes: 5,
        });

        let mut lock_handle: Option<std::fs::File> = None;
        let receipt = launcher.execute_with_post_staging_hook(&grant, |staging| {
            let locked_path = staging.scratch_dir().join("locked.tmp");
            let file = std::fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .share_mode(0)
                .open(&locked_path)
                .unwrap();
            lock_handle = Some(file);
        });

        match receipt.termination {
            TerminationStatus::SetupFailed(d) => assert_eq!(d.code, DenialCode::UntrustedInput),
            other => panic!("expected SetupFailed(UntrustedInput), got {other:?}"),
        }
        assert!(matches!(receipt.cleanup, CleanupState::Quarantined { .. }));

        let ledger = CleanupLedger::new(&state_root).unwrap();
        assert_eq!(ledger.count_unfinished_or_quarantined().unwrap(), 1);
        assert!(TaskStaging::expected_root(&state_root, grant.task_id).exists());

        drop(lock_handle);
        assert_eq!(launcher.reconcile_quarantine(), 1);
        assert_eq!(ledger.count_unfinished_or_quarantined().unwrap(), 0);
        assert!(!TaskStaging::expected_root(&state_root, grant.task_id).exists());
    }

    #[cfg(windows)]
    #[test]
    fn malformed_or_forged_backlog_blocks_launches_even_after_reconcile() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let launcher = IsolatedLauncher::new(&state_root).with_max_quarantined_backlog(1);
        let ledger = CleanupLedger::new(&state_root).unwrap();

        std::fs::write(
            ledger.state_root().join("ledger").join("corrupt.json"),
            b"{bad",
        )
        .unwrap();

        let mut grant = base_grant(LaunchPurpose::FixedHelper);
        grant.preferred_backend = Some(IsolationBackend::HardenedAppContainer);

        let blocked_before = launcher.execute(&grant);
        match blocked_before.termination {
            TerminationStatus::SetupFailed(d) => {
                assert_eq!(d.code, DenialCode::CleanupBacklogExceeded);
            }
            other => panic!("expected CleanupBacklogExceeded, got {other:?}"),
        }

        let report = launcher.reconcile_quarantine_report().unwrap();
        assert_eq!(report.reconciled, 0);
        assert_eq!(report.forensic_quarantined, 1);

        let blocked_after = launcher.execute(&grant);
        match blocked_after.termination {
            TerminationStatus::SetupFailed(d) => {
                assert_eq!(d.code, DenialCode::CleanupBacklogExceeded);
            }
            other => {
                panic!("expected CleanupBacklogExceeded after forensic quarantine, got {other:?}")
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn live_owner_lock_protects_running_task_from_concurrent_reconciler() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let owner_launcher = IsolatedLauncher::new(&state_root);
        owner_launcher.acquire_owner_lock().unwrap();
        let ledger = CleanupLedger::new(&state_root).unwrap();

        let task_id = Uuid::new_v4();
        let staging = TaskStaging::create(&state_root, task_id).unwrap();
        let active_file = staging.scratch_dir().join("live.txt");
        std::fs::write(&active_file, b"in-flight").unwrap();

        let record = LedgerRecord {
            task_id,
            backend: IsolationBackend::HardenedAppContainer,
            staging_dir: ledger
                .expected_staging_dir(task_id)
                .to_string_lossy()
                .into_owned(),
            appcontainer_profile: Some(ledger.expected_appcontainer_profile(task_id)),
            state: LedgerState::Running,
            last_error: None,
            owner: Some(owner_launcher.owner_metadata()),
        };
        ledger.reserve_record(&record).unwrap();

        let peer_reconciler = IsolatedLauncher::new(&state_root);
        let first_pass = peer_reconciler.reconcile_quarantine_report().unwrap();
        assert_eq!(first_pass.skipped_live, 1);
        assert_eq!(first_pass.reconciled, 0);
        assert!(active_file.exists());

        owner_launcher.release_owner_lock();
        let mut crashed_record = record;
        let mut dead_owner = owner_launcher.owner_metadata();
        dead_owner.process_birth_time_100ns = dead_owner.process_birth_time_100ns.saturating_add(1);
        crashed_record.owner = Some(dead_owner);
        ledger.update_record(&crashed_record).unwrap();

        let second_pass = peer_reconciler.reconcile_quarantine_report().unwrap();
        assert_eq!(second_pass.reconciled, 1);
        assert!(!staging.root_dir().exists());
    }
}
