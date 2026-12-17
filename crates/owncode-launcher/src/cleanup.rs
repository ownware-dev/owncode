//! Durable cleanup and quarantine ledger for per-task staging resources and OS profiles.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use owncode_core::IsolationBackend;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::liveness::{
    ExclusiveFileLock, LockProbeState, OwnerMetadata, is_owner_process_alive, probe_lock_file,
};
use crate::staging::{
    create_exclusive_file, create_exclusive_verified_dir, open_verified_regular_file,
    remove_dir_tree_no_follow,
};
use crate::state_root::{
    ensure_private_state_root, ensure_private_subdir, strip_windows_verbatim_prefix,
    verify_private_directory,
};

/// Lifecycle phase of a persisted task resource record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LedgerState {
    Reserved,
    Prepared,
    Running,
    Quarantined,
    Closed,
}

/// Durable JSON record written before OS resource allocation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerRecord {
    pub task_id: Uuid,
    pub backend: IsolationBackend,
    pub staging_dir: String,
    pub appcontainer_profile: Option<String>,
    pub state: LedgerState,
    pub last_error: Option<String>,
    #[serde(default)]
    pub owner: Option<OwnerMetadata>,
}

/// Classification of an unfinished, malformed, mismatched, or quarantined launcher artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BacklogFindingKind {
    UnfinishedRecord,
    QuarantinedRecord,
    MalformedLedgerEntry,
    UnexpectedLedgerEntry,
    ForensicMismatch,
    OrphanTaskDir,
    ForensicQuarantinedArtifact,
}

/// Diagnostic finding surfaced when inspecting or reconciling the cleanup backlog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacklogFinding {
    pub kind: BacklogFindingKind,
    pub path: String,
    pub reason: String,
}

/// Summary of all active/unfinished/quarantined/malformed items blocking or awaiting cleanup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacklogReport {
    pub total_count: usize,
    pub findings: Vec<BacklogFinding>,
}

/// Detailed outcome of a deterministic reconciliation pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReconcileReport {
    pub reconciled: usize,
    pub skipped_live: usize,
    pub forensic_quarantined: usize,
    pub still_quarantined: usize,
    pub findings: Vec<BacklogFinding>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ForensicQuarantineManifest {
    incident_id: Uuid,
    kind: BacklogFindingKind,
    original_path: String,
    reason: String,
}

/// File-backed cleanup ledger stored under `<state_root>/ledger/`.
#[derive(Debug, Clone)]
pub struct CleanupLedger {
    state_root: PathBuf,
    ledger_dir: PathBuf,
    tasks_dir: PathBuf,
    locks_dir: PathBuf,
    quarantine_dir: PathBuf,
    profile_tag: String,
}

impl CleanupLedger {
    /// Opens or creates the ledger directory under `state_root`, verifying `state_root` and
    /// `ledger/` are private, non-reparse, and owned by the current user.
    pub fn new(state_root: &Path) -> io::Result<Self> {
        ensure_private_state_root(state_root)?;
        let canonical = strip_windows_verbatim_prefix(&fs::canonicalize(state_root)?);
        let ledger_dir = canonical.join("ledger");
        ensure_private_subdir(&ledger_dir)?;
        let tasks_dir = canonical.join("tasks");
        let locks_dir = canonical.join("locks");
        let quarantine_dir = canonical.join("quarantine");
        let profile_tag = derive_profile_tag(&canonical);

        Ok(Self {
            state_root: canonical,
            ledger_dir,
            tasks_dir,
            locks_dir,
            quarantine_dir,
            profile_tag,
        })
    }

    pub fn state_root(&self) -> &Path {
        &self.state_root
    }

    pub fn profile_tag(&self) -> &str {
        &self.profile_tag
    }

    pub fn owner_lock_path(&self) -> PathBuf {
        self.state_root.join("owner.lock")
    }

    pub fn task_lock_path(&self, task_id: Uuid) -> PathBuf {
        self.locks_dir.join(format!("{}.lock", task_id.simple()))
    }

    /// Acquires the exclusive per-task kernel lock under `<state_root>/locks/<task_id>.lock`.
    pub fn acquire_task_lock(
        &self,
        task_id: Uuid,
        owner: &OwnerMetadata,
    ) -> io::Result<ExclusiveFileLock> {
        ensure_private_subdir(&self.locks_dir)?;
        ExclusiveFileLock::acquire(&self.task_lock_path(task_id), owner)
    }

    /// Deterministically computes the expected staging directory under `<state_root>/tasks/`.
    pub fn expected_staging_dir(&self, task_id: Uuid) -> PathBuf {
        self.tasks_dir.join(task_id.simple().to_string())
    }

    /// Deterministically computes the scoped AppContainer profile moniker for `task_id`
    /// (`owncode.task.<12-hex-profile-tag>.<32-hex-task-id>`, 58 chars <= Win32 64-char limit).
    pub fn expected_appcontainer_profile(&self, task_id: Uuid) -> String {
        format!("owncode.task.{}.{}", self.profile_tag, task_id.simple())
    }

    /// Verifies that `recorded` matches the deterministic staging directory for `task_id`.
    pub fn matches_expected_staging_dir(&self, task_id: Uuid, recorded: &str) -> bool {
        if recorded.is_empty() || recorded.contains('\0') {
            return false;
        }
        let recorded_path = Path::new(recorded);
        if recorded_path
            .components()
            .any(|component| matches!(component, Component::ParentDir))
        {
            return false;
        }
        let expected = normalize_path_for_comparison(&self.expected_staging_dir(task_id));
        let actual = normalize_path_for_comparison(recorded_path);
        #[cfg(windows)]
        {
            actual.eq_ignore_ascii_case(&expected)
        }
        #[cfg(not(windows))]
        {
            actual == expected
        }
    }

    /// Verifies that `recorded` matches the deterministic AppContainer profile moniker for `task_id`.
    pub fn matches_expected_appcontainer_profile(&self, task_id: Uuid, recorded: &str) -> bool {
        recorded == self.expected_appcontainer_profile(task_id)
    }

    fn record_path(&self, task_id: Uuid) -> PathBuf {
        self.ledger_dir.join(format!("{}.json", task_id.simple()))
    }

    /// Atomically reserves a brand-new ledger record (`create_new`), failing closed with
    /// `AlreadyExists` if any record for `record.task_id` already exists.
    pub fn reserve_record(&self, record: &LedgerRecord) -> io::Result<()> {
        verify_private_directory(&self.state_root)?;
        verify_private_directory(&self.ledger_dir)?;
        let final_path = self.record_path(record.task_id);
        let bytes = serde_json::to_vec_pretty(record)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

        let mut file = create_exclusive_file(&final_path)?;
        if let Err(err) = file.write_all(&bytes).and_then(|()| file.sync_all()) {
            drop(file);
            let _ = fs::remove_file(&final_path);
            return Err(err);
        }

        Ok(())
    }

    /// Atomically updates an existing reserved ledger record via a unique temp file and rename.
    pub fn update_record(&self, record: &LedgerRecord) -> io::Result<()> {
        verify_private_directory(&self.state_root)?;
        verify_private_directory(&self.ledger_dir)?;
        let final_path = self.record_path(record.task_id);
        let existing = open_verified_regular_file(&final_path, false)?;
        drop(existing);

        let nonce = Uuid::new_v4();
        let temp_path = self.ledger_dir.join(format!(
            "{}.{}.json.tmp",
            record.task_id.simple(),
            nonce.simple()
        ));
        let bytes = serde_json::to_vec_pretty(record)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

        let mut file = create_exclusive_file(&temp_path)?;
        if let Err(err) = file.write_all(&bytes).and_then(|()| file.sync_all()) {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err(err);
        }
        drop(file);

        if let Err(err) = fs::rename(&temp_path, &final_path) {
            let _ = fs::remove_file(&temp_path);
            return Err(err);
        }
        Ok(())
    }

    /// Reads an existing ledger record after verifying it is a regular non-reparse file.
    pub fn read_record(&self, task_id: Uuid) -> io::Result<LedgerRecord> {
        let path = self.record_path(task_id);
        let mut file = open_verified_regular_file(&path, false)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        serde_json::from_slice::<LedgerRecord>(&bytes)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
    }

    /// Marks an active record as closed and removes its ledger record and task lock file.
    pub fn mark_closed(&self, task_id: Uuid) -> io::Result<()> {
        let path = self.record_path(task_id);
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }

        let lock_path = self.task_lock_path(task_id);
        match fs::remove_file(lock_path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Marks a record as quarantined with the observed cleanup failure reason.
    pub fn mark_quarantined(&self, record: &mut LedgerRecord, reason: String) -> io::Result<()> {
        record.state = LedgerState::Quarantined;
        record.last_error = Some(reason);
        match self.update_record(record) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => self.reserve_record(record),
            Err(err) => Err(err),
        }
    }

    /// Inspects `ledger/`, `tasks/`, and `quarantine/`, surfacing every unfinished, quarantined,
    /// malformed, `.tmp`, mismatched, or orphan artifact in the backlog count and diagnostics.
    pub fn inspect_backlog(&self) -> io::Result<BacklogReport> {
        verify_private_directory(&self.state_root)?;
        verify_private_directory(&self.ledger_dir)?;

        let mut findings = Vec::new();
        let valid_task_dir_names = self.inspect_ledger_entries(&mut findings)?;
        self.inspect_orphan_task_dirs(&valid_task_dir_names, &mut findings)?;
        self.inspect_quarantine_entries(&mut findings)?;

        Ok(BacklogReport {
            total_count: findings.len(),
            findings,
        })
    }

    fn inspect_ledger_entries(
        &self,
        findings: &mut Vec<BacklogFinding>,
    ) -> io::Result<HashSet<String>> {
        let mut valid_task_dir_names = HashSet::new();

        for entry_res in fs::read_dir(&self.ledger_dir)? {
            let entry = entry_res?;
            let path = entry.path();
            let file_name = entry.file_name();
            let Some(name_str) = file_name.to_str() else {
                findings.push(BacklogFinding {
                    kind: BacklogFindingKind::UnexpectedLedgerEntry,
                    path: path.to_string_lossy().into_owned(),
                    reason: "non-UTF-8 entry in ledger directory".to_owned(),
                });
                continue;
            };

            if is_temp_ledger_name(name_str) {
                if !self.is_live_temp_file(name_str) {
                    findings.push(BacklogFinding {
                        kind: BacklogFindingKind::MalformedLedgerEntry,
                        path: path.to_string_lossy().into_owned(),
                        reason: "leftover temporary ledger file (.json.tmp)".to_owned(),
                    });
                }
                continue;
            }

            if !is_json_file_name(name_str) {
                findings.push(BacklogFinding {
                    kind: BacklogFindingKind::UnexpectedLedgerEntry,
                    path: path.to_string_lossy().into_owned(),
                    reason: "unexpected non-JSON entry in ledger directory".to_owned(),
                });
                continue;
            }

            self.inspect_single_ledger_json(&path, name_str, &mut valid_task_dir_names, findings);
        }

        Ok(valid_task_dir_names)
    }

    fn inspect_single_ledger_json(
        &self,
        path: &Path,
        name_str: &str,
        valid_task_dir_names: &mut HashSet<String>,
        findings: &mut Vec<BacklogFinding>,
    ) {
        let record = match read_ledger_record_from_path(path) {
            Ok(record) => record,
            Err(err) => {
                findings.push(BacklogFinding {
                    kind: BacklogFindingKind::MalformedLedgerEntry,
                    path: path.to_string_lossy().into_owned(),
                    reason: format!("unreadable or malformed ledger JSON: {err}"),
                });
                return;
            }
        };

        let expected_name = format!("{}.json", record.task_id.simple());
        if name_str != expected_name {
            findings.push(BacklogFinding {
                kind: BacklogFindingKind::ForensicMismatch,
                path: path.to_string_lossy().into_owned(),
                reason: format!(
                    "ledger filename {name_str} does not match task_id {}",
                    record.task_id.simple()
                ),
            });
            return;
        }

        valid_task_dir_names.insert(record.task_id.simple().to_string());

        if let Some(mismatch) = self.check_forensic_mismatch(&record) {
            findings.push(BacklogFinding {
                kind: BacklogFindingKind::ForensicMismatch,
                path: path.to_string_lossy().into_owned(),
                reason: mismatch,
            });
            return;
        }

        match record.state {
            LedgerState::Quarantined => findings.push(BacklogFinding {
                kind: BacklogFindingKind::QuarantinedRecord,
                path: path.to_string_lossy().into_owned(),
                reason: record
                    .last_error
                    .unwrap_or_else(|| "quarantined cleanup record".to_owned()),
            }),
            LedgerState::Reserved | LedgerState::Prepared | LedgerState::Running => {
                findings.push(BacklogFinding {
                    kind: BacklogFindingKind::UnfinishedRecord,
                    path: path.to_string_lossy().into_owned(),
                    reason: format!("unfinished task record in state {:?}", record.state),
                });
            }
            LedgerState::Closed => {}
        }
    }

    fn inspect_orphan_task_dirs(
        &self,
        valid_task_dir_names: &HashSet<String>,
        findings: &mut Vec<BacklogFinding>,
    ) -> io::Result<()> {
        match fs::read_dir(&self.tasks_dir) {
            Ok(entries) => {
                verify_private_directory(&self.tasks_dir)?;
                for entry_res in entries {
                    let entry = entry_res?;
                    let name = entry.file_name();
                    let name_lossy = name.to_string_lossy();
                    if !valid_task_dir_names.contains(name_lossy.as_ref()) {
                        findings.push(BacklogFinding {
                            kind: BacklogFindingKind::OrphanTaskDir,
                            path: entry.path().to_string_lossy().into_owned(),
                            reason: "task directory has no matching ledger record".to_owned(),
                        });
                    }
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        Ok(())
    }

    fn inspect_quarantine_entries(&self, findings: &mut Vec<BacklogFinding>) -> io::Result<()> {
        match fs::read_dir(&self.quarantine_dir) {
            Ok(entries) => {
                verify_private_directory(&self.quarantine_dir)?;
                for entry_res in entries {
                    let entry = entry_res?;
                    let entry_path = entry.path();
                    let reason =
                        read_quarantine_manifest_reason(&entry_path).unwrap_or_else(|| {
                            "forensically quarantined artifact awaiting operator review".to_owned()
                        });
                    findings.push(BacklogFinding {
                        kind: BacklogFindingKind::ForensicQuarantinedArtifact,
                        path: entry_path.to_string_lossy().into_owned(),
                        reason,
                    });
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        Ok(())
    }

    /// Counts all unfinished, quarantined, malformed, mismatched, and orphaned backlog entries.
    pub fn count_unfinished_or_quarantined(&self) -> io::Result<usize> {
        Ok(self.inspect_backlog()?.total_count)
    }

    /// Reconciles interrupted or quarantined tasks deterministically while preserving live tasks
    /// (verified via kernel owner/task locks and PID + birth-time) and isolating malformed or
    /// mismatched artifacts into forensic quarantine without deleting external paths or profiles.
    pub fn reconcile_report_with<F>(&self, mut delete_profile: F) -> io::Result<ReconcileReport>
    where
        F: FnMut(&str) -> Result<(), String>,
    {
        verify_private_directory(&self.state_root)?;
        verify_private_directory(&self.ledger_dir)?;

        let owner_lock_state = probe_lock_file(&self.owner_lock_path());
        let mut report = ReconcileReport {
            reconciled: 0,
            skipped_live: 0,
            forensic_quarantined: 0,
            still_quarantined: 0,
            findings: Vec::new(),
        };
        let mut remaining_valid_task_names = HashSet::new();

        for entry_res in fs::read_dir(&self.ledger_dir)? {
            let entry = entry_res?;
            self.reconcile_ledger_entry(
                &entry.path(),
                &entry.file_name(),
                &owner_lock_state,
                &mut remaining_valid_task_names,
                &mut report,
                &mut delete_profile,
            );
        }

        self.reconcile_orphan_task_dirs(&remaining_valid_task_names, &mut report)?;
        Ok(report)
    }

    fn reconcile_ledger_entry<F>(
        &self,
        path: &Path,
        file_name: &std::ffi::OsStr,
        owner_lock_state: &LockProbeState,
        remaining_valid_task_names: &mut HashSet<String>,
        report: &mut ReconcileReport,
        delete_profile: &mut F,
    ) where
        F: FnMut(&str) -> Result<(), String>,
    {
        let Some(name_str) = file_name.to_str() else {
            self.quarantine_ledger_artifact(
                path,
                BacklogFindingKind::UnexpectedLedgerEntry,
                "non-UTF-8 entry in ledger directory".to_owned(),
                report,
            );
            return;
        };

        if is_temp_ledger_name(name_str) {
            if self.is_live_temp_file(name_str) {
                report.skipped_live += 1;
            } else {
                self.quarantine_ledger_artifact(
                    path,
                    BacklogFindingKind::MalformedLedgerEntry,
                    "leftover temporary ledger file (.json.tmp)".to_owned(),
                    report,
                );
            }
            return;
        }

        if !is_json_file_name(name_str) {
            self.quarantine_ledger_artifact(
                path,
                BacklogFindingKind::UnexpectedLedgerEntry,
                "unexpected non-JSON entry in ledger directory".to_owned(),
                report,
            );
            return;
        }

        let mut record = match read_ledger_record_from_path(path) {
            Ok(record) => record,
            Err(err) => {
                self.quarantine_ledger_artifact(
                    path,
                    BacklogFindingKind::MalformedLedgerEntry,
                    format!("unreadable or malformed ledger JSON: {err}"),
                    report,
                );
                return;
            }
        };

        let expected_name = format!("{}.json", record.task_id.simple());
        if name_str != expected_name {
            self.quarantine_ledger_artifact(
                path,
                BacklogFindingKind::ForensicMismatch,
                format!(
                    "ledger filename {name_str} does not match task_id {}",
                    record.task_id.simple()
                ),
                report,
            );
            return;
        }

        if let Some(mismatch) = self.check_forensic_mismatch(&record) {
            self.quarantine_ledger_artifact(
                path,
                BacklogFindingKind::ForensicMismatch,
                mismatch,
                report,
            );
            return;
        }

        if record.state == LedgerState::Closed {
            let _ = self.mark_closed(record.task_id);
            return;
        }

        if self.is_record_live(&record, owner_lock_state) {
            remaining_valid_task_names.insert(record.task_id.simple().to_string());
            report.skipped_live += 1;
            return;
        }

        self.cleanup_stale_record(
            path,
            &mut record,
            remaining_valid_task_names,
            report,
            delete_profile,
        );
    }

    fn cleanup_stale_record<F>(
        &self,
        record_path: &Path,
        record: &mut LedgerRecord,
        remaining_valid_task_names: &mut HashSet<String>,
        report: &mut ReconcileReport,
        delete_profile: &mut F,
    ) where
        F: FnMut(&str) -> Result<(), String>,
    {
        // Recompute deterministic targets; never trust `record.staging_dir` or
        // `record.appcontainer_profile` directly for deletion.
        let expected_staging = self.expected_staging_dir(record.task_id);
        let expected_profile = self.expected_appcontainer_profile(record.task_id);
        let mut errors = Vec::new();

        if expected_staging.parent() != Some(self.tasks_dir.as_path()) {
            errors.push("recomputed staging directory escaped tasks_dir".to_owned());
        } else if self.tasks_dir.exists()
            && let Err(err) = verify_private_directory(&self.tasks_dir)
        {
            errors.push(format!("tasks directory verification failed: {err}"));
        }

        if errors.is_empty() {
            if record.appcontainer_profile.is_some()
                && let Err(err) = delete_profile(&expected_profile)
            {
                errors.push(format!("profile {expected_profile}: {err}"));
            }

            if let Err(err) = remove_dir_tree_no_follow(&expected_staging) {
                errors.push(format!(
                    "staging {}: {err}",
                    expected_staging.to_string_lossy()
                ));
            }
        }

        if errors.is_empty() {
            if self.mark_closed(record.task_id).is_ok() {
                report.reconciled += 1;
            } else {
                remaining_valid_task_names.insert(record.task_id.simple().to_string());
                report.still_quarantined += 1;
            }
        } else {
            let reason = errors.join("; ");
            let _ = self.mark_quarantined(record, reason.clone());
            remaining_valid_task_names.insert(record.task_id.simple().to_string());
            report.still_quarantined += 1;
            report.findings.push(BacklogFinding {
                kind: BacklogFindingKind::QuarantinedRecord,
                path: record_path.to_string_lossy().into_owned(),
                reason,
            });
        }
    }

    fn reconcile_orphan_task_dirs(
        &self,
        remaining_valid_task_names: &HashSet<String>,
        report: &mut ReconcileReport,
    ) -> io::Result<()> {
        match fs::read_dir(&self.tasks_dir) {
            Ok(entries) => {
                verify_private_directory(&self.tasks_dir)?;
                for entry_res in entries {
                    let entry = entry_res?;
                    let entry_path = entry.path();
                    let name = entry.file_name();
                    let name_lossy = name.to_string_lossy();
                    if remaining_valid_task_names.contains(name_lossy.as_ref()) {
                        continue;
                    }
                    if let Ok(task_id) = Uuid::parse_str(name_lossy.as_ref())
                        && matches!(
                            probe_lock_file(&self.task_lock_path(task_id)),
                            LockProbeState::Held(_)
                        )
                    {
                        report.skipped_live += 1;
                        continue;
                    }
                    self.quarantine_ledger_artifact(
                        &entry_path,
                        BacklogFindingKind::OrphanTaskDir,
                        "orphan task directory has no matching ledger record".to_owned(),
                        report,
                    );
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        Ok(())
    }

    /// Retries safe cleanup of quarantined or interrupted task records using the supplied
    /// profile-removal callback. Returns the number of records successfully closed.
    pub fn reconcile_with<F>(&self, delete_profile: F) -> usize
    where
        F: FnMut(&str) -> Result<(), String>,
    {
        self.reconcile_report_with(delete_profile)
            .map_or(0, |report| report.reconciled)
    }

    fn is_live_temp_file(&self, name_str: &str) -> bool {
        let Some((head, _)) = name_str.split_once('.') else {
            return false;
        };
        let Ok(task_id) = Uuid::parse_str(head) else {
            return false;
        };
        matches!(
            probe_lock_file(&self.task_lock_path(task_id)),
            LockProbeState::Held(_)
        )
    }

    fn is_record_live(&self, record: &LedgerRecord, owner_lock_state: &LockProbeState) -> bool {
        if matches!(
            probe_lock_file(&self.task_lock_path(record.task_id)),
            LockProbeState::Held(_)
        ) {
            return true;
        }

        if matches!(
            record.state,
            LedgerState::Reserved | LedgerState::Prepared | LedgerState::Running
        ) {
            match owner_lock_state {
                LockProbeState::Held(Some(live_owner)) => {
                    if record.owner.as_ref().is_none_or(|recorded| {
                        recorded.owner_generation == live_owner.owner_generation
                    }) {
                        return true;
                    }
                }
                LockProbeState::Held(None) => return true,
                LockProbeState::Absent
                | LockProbeState::NotHeld(_)
                | LockProbeState::UntrustedOrUnreadable(_) => {}
            }

            if record.owner.as_ref().is_some_and(is_owner_process_alive) {
                return true;
            }
        }

        false
    }

    fn check_forensic_mismatch(&self, record: &LedgerRecord) -> Option<String> {
        if !self.matches_expected_staging_dir(record.task_id, &record.staging_dir) {
            return Some(format!(
                "forged or mismatched staging_dir {:?} (expected {})",
                record.staging_dir,
                self.expected_staging_dir(record.task_id).display()
            ));
        }

        if let Some(profile) = &record.appcontainer_profile
            && !self.matches_expected_appcontainer_profile(record.task_id, profile)
        {
            return Some(format!(
                "forged or mismatched appcontainer_profile {profile:?} (expected {})",
                self.expected_appcontainer_profile(record.task_id)
            ));
        }

        None
    }

    fn quarantine_ledger_artifact(
        &self,
        source_path: &Path,
        kind: BacklogFindingKind,
        reason: String,
        report: &mut ReconcileReport,
    ) {
        let finding_path = source_path.to_string_lossy().into_owned();
        if let Err(err) = self.move_to_forensic_quarantine(source_path, kind, &reason) {
            report.still_quarantined += 1;
            report.findings.push(BacklogFinding {
                kind,
                path: finding_path,
                reason: format!("{reason} (forensic quarantine move failed: {err})"),
            });
        } else {
            report.forensic_quarantined += 1;
            report.findings.push(BacklogFinding {
                kind,
                path: finding_path,
                reason,
            });
        }
    }

    fn move_to_forensic_quarantine(
        &self,
        source_path: &Path,
        kind: BacklogFindingKind,
        reason: &str,
    ) -> io::Result<PathBuf> {
        ensure_private_subdir(&self.quarantine_dir)?;

        let incident_id = Uuid::new_v4();
        let incident_dir = self.quarantine_dir.join(incident_id.simple().to_string());
        create_exclusive_verified_dir(&incident_dir)?;

        let artifact_dest = incident_dir.join("artifact");
        if let Err(err) = fs::rename(source_path, &artifact_dest) {
            let _ = fs::remove_dir(&incident_dir);
            return Err(err);
        }

        let manifest = ForensicQuarantineManifest {
            incident_id,
            kind,
            original_path: source_path.to_string_lossy().into_owned(),
            reason: reason.to_owned(),
        };
        let manifest_path = incident_dir.join("manifest.json");
        let bytes = serde_json::to_vec_pretty(&manifest)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        let mut file = create_exclusive_file(&manifest_path)?;
        file.write_all(&bytes)?;
        file.sync_all()?;

        Ok(incident_dir)
    }
}

fn is_temp_ledger_name(name: &str) -> bool {
    name.len() > ".json.tmp".len()
        && Path::new(name)
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("tmp"))
        && Path::new(&name[..name.len() - ".tmp".len()])
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
}

fn is_json_file_name(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext == "json")
}

fn read_ledger_record_from_path(path: &Path) -> io::Result<LedgerRecord> {
    let mut file = open_verified_regular_file(path, false)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    serde_json::from_slice::<LedgerRecord>(&bytes)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
}

fn read_quarantine_manifest_reason(incident_dir: &Path) -> Option<String> {
    let manifest_path = incident_dir.join("manifest.json");
    let mut file = open_verified_regular_file(&manifest_path, false).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let manifest = serde_json::from_slice::<ForensicQuarantineManifest>(&bytes).ok()?;
    Some(manifest.reason)
}

fn derive_profile_tag(canonical_state_root: &Path) -> String {
    let normalized = normalize_path_for_comparison(canonical_state_root);
    #[cfg(windows)]
    let canonical_input = normalized.to_ascii_lowercase();
    #[cfg(not(windows))]
    let canonical_input = normalized;

    let digest = Sha256::digest(canonical_input.as_bytes());
    let mut out = String::with_capacity(12);
    for byte in &digest[..6] {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn normalize_path_for_comparison(path: &Path) -> String {
    let stripped = strip_windows_verbatim_prefix(path);
    let mut raw = stripped.to_string_lossy().into_owned();
    #[cfg(windows)]
    {
        raw = raw.replace('/', "\\");
        while raw.len() > 3 && raw.ends_with('\\') {
            raw.pop();
        }
    }
    #[cfg(not(windows))]
    {
        while raw.len() > 1 && raw.ends_with('/') {
            raw.pop();
        }
    }
    raw
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::liveness::current_owner_metadata;
    use crate::staging::TaskStaging;
    use tempfile::tempdir;

    #[test]
    fn quarantine_backlog_counts_and_reconciles() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let ledger = CleanupLedger::new(&state_root).unwrap();

        let task_id = Uuid::new_v4();
        let staging = TaskStaging::create(&state_root, task_id).unwrap();
        let mut rec = LedgerRecord {
            task_id,
            backend: IsolationBackend::HardenedAppContainer,
            staging_dir: ledger
                .expected_staging_dir(task_id)
                .to_string_lossy()
                .into_owned(),
            appcontainer_profile: Some(ledger.expected_appcontainer_profile(task_id)),
            state: LedgerState::Prepared,
            last_error: None,
            owner: None,
        };
        ledger
            .mark_quarantined(&mut rec, "simulated error".to_owned())
            .unwrap();
        assert_eq!(ledger.count_unfinished_or_quarantined().unwrap(), 1);

        let closed = ledger.reconcile_with(|_| Ok(()));
        assert_eq!(closed, 1);
        assert_eq!(ledger.count_unfinished_or_quarantined().unwrap(), 0);
        assert!(!staging.root_dir().exists());
    }

    #[test]
    fn duplicate_reserve_fails_closed_without_clobbering_running_record() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let ledger = CleanupLedger::new(&state_root).unwrap();
        let task_id = Uuid::new_v4();

        let expected_profile = ledger.expected_appcontainer_profile(task_id);
        let running = LedgerRecord {
            task_id,
            backend: IsolationBackend::HardenedAppContainer,
            staging_dir: ledger
                .expected_staging_dir(task_id)
                .to_string_lossy()
                .into_owned(),
            appcontainer_profile: Some(expected_profile.clone()),
            state: LedgerState::Running,
            last_error: None,
            owner: None,
        };
        ledger.reserve_record(&running).unwrap();

        let duplicate = LedgerRecord {
            task_id,
            backend: IsolationBackend::MxcProcessContainer,
            staging_dir: "forged".to_owned(),
            appcontainer_profile: None,
            state: LedgerState::Prepared,
            last_error: None,
            owner: None,
        };
        let err = ledger.reserve_record(&duplicate).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);

        let persisted = ledger.read_record(task_id).unwrap();
        assert_eq!(persisted.state, LedgerState::Running);
        assert_eq!(
            persisted.appcontainer_profile.as_deref(),
            Some(expected_profile.as_str())
        );
    }

    #[test]
    fn update_record_requires_prior_reservation() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let ledger = CleanupLedger::new(&state_root).unwrap();
        let unreserved = LedgerRecord {
            task_id: Uuid::new_v4(),
            backend: IsolationBackend::HardenedAppContainer,
            staging_dir: state_root.to_string_lossy().into_owned(),
            appcontainer_profile: None,
            state: LedgerState::Running,
            last_error: None,
            owner: None,
        };
        let err = ledger.update_record(&unreserved).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn expected_appcontainer_profile_fits_win32_64_char_limit() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let ledger = CleanupLedger::new(&state_root).unwrap();
        let moniker = ledger.expected_appcontainer_profile(Uuid::new_v4());
        assert_eq!(moniker.len(), 58);
        assert!(moniker.len() <= 64);
        assert!(moniker.starts_with("owncode.task."));
    }

    #[test]
    fn malformed_truncated_tmp_and_orphan_entries_count_and_quarantine() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let ledger = CleanupLedger::new(&state_root).unwrap();

        let ledger_dir = ledger.state_root().join("ledger");
        fs::write(ledger_dir.join("corrupt1.json"), b"{not valid json").unwrap();
        fs::write(ledger_dir.join("truncated2.json"), b"").unwrap();
        fs::write(ledger_dir.join("leftover3.json.tmp"), b"{}").unwrap();
        fs::write(ledger_dir.join("unexpected.txt"), b"junk").unwrap();
        let tasks_dir = ledger.state_root().join("tasks");
        ensure_private_subdir(&tasks_dir).unwrap();
        let orphan_dir = tasks_dir.join("orphan_dir");
        fs::create_dir(&orphan_dir).unwrap();
        fs::write(orphan_dir.join("residue.txt"), b"residue").unwrap();

        let before = ledger.inspect_backlog().unwrap();
        assert_eq!(before.total_count, 5);
        assert!(
            before
                .findings
                .iter()
                .any(|f| f.kind == BacklogFindingKind::MalformedLedgerEntry)
        );
        assert!(
            before
                .findings
                .iter()
                .any(|f| f.kind == BacklogFindingKind::UnexpectedLedgerEntry)
        );
        assert!(
            before
                .findings
                .iter()
                .any(|f| f.kind == BacklogFindingKind::OrphanTaskDir)
        );

        let report = ledger.reconcile_report_with(|_| Ok(())).unwrap();
        assert_eq!(report.reconciled, 0);
        assert_eq!(report.forensic_quarantined, 5);
        assert!(!orphan_dir.exists());

        let after = ledger.inspect_backlog().unwrap();
        assert_eq!(after.total_count, 5);
        assert!(
            after
                .findings
                .iter()
                .all(|f| f.kind == BacklogFindingKind::ForensicQuarantinedArtifact)
        );
    }

    #[test]
    fn forged_staging_dir_and_unrelated_profile_are_quarantined_without_external_deletion() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let ledger = CleanupLedger::new(&state_root).unwrap();

        let external_victim = tmp.path().join("unrelated_sentinel_outside_state_root");
        fs::create_dir_all(&external_victim).unwrap();
        let sentinel_file = external_victim.join("keep.txt");
        fs::write(&sentinel_file, b"important").unwrap();

        let task_id = Uuid::new_v4();
        let forged = LedgerRecord {
            task_id,
            backend: IsolationBackend::HardenedAppContainer,
            staging_dir: external_victim.to_string_lossy().into_owned(),
            appcontainer_profile: Some("Microsoft.Windows.UnrelatedProfile".to_owned()),
            state: LedgerState::Quarantined,
            last_error: Some("forged".to_owned()),
            owner: None,
        };
        ledger.reserve_record(&forged).unwrap();

        let mut deleted_profiles = Vec::new();
        let report = ledger
            .reconcile_report_with(|name| {
                deleted_profiles.push(name.to_owned());
                Ok(())
            })
            .unwrap();

        assert_eq!(report.reconciled, 0);
        assert_eq!(report.forensic_quarantined, 1);
        assert_eq!(deleted_profiles, Vec::<String>::new());
        assert!(sentinel_file.exists());
        assert_eq!(ledger.count_unfinished_or_quarantined().unwrap(), 1);
    }

    #[test]
    fn live_running_task_under_owner_or_task_lock_is_untouched_and_pid_reuse_reconciles() {
        let tmp = tempdir().unwrap();
        let state_root = tmp.path().join("state");
        let ledger = CleanupLedger::new(&state_root).unwrap();

        let owner_meta = current_owner_metadata(Uuid::new_v4());
        let owner_lock =
            ExclusiveFileLock::acquire(&ledger.owner_lock_path(), &owner_meta).unwrap();

        let live_task = Uuid::new_v4();
        let live_staging = TaskStaging::create(&state_root, live_task).unwrap();
        let live_work = live_staging.scratch_dir().join("live_work.txt");
        fs::write(&live_work, b"active").unwrap();
        let live_record = LedgerRecord {
            task_id: live_task,
            backend: IsolationBackend::HardenedAppContainer,
            staging_dir: ledger
                .expected_staging_dir(live_task)
                .to_string_lossy()
                .into_owned(),
            appcontainer_profile: Some(ledger.expected_appcontainer_profile(live_task)),
            state: LedgerState::Running,
            last_error: None,
            owner: Some(owner_meta.clone()),
        };
        ledger.reserve_record(&live_record).unwrap();
        let live_task_lock = ledger.acquire_task_lock(live_task, &owner_meta).unwrap();

        // A crashed task from an earlier owner generation with mismatched birth time (PID reuse
        // simulation) and no held lock must still be reconciled cleanly.
        let stale_task = Uuid::new_v4();
        let stale_staging = TaskStaging::create(&state_root, stale_task).unwrap();
        let mut reused_owner = current_owner_metadata(Uuid::new_v4());
        reused_owner.process_birth_time_100ns =
            reused_owner.process_birth_time_100ns.saturating_add(1);
        let stale_record = LedgerRecord {
            task_id: stale_task,
            backend: IsolationBackend::HardenedAppContainer,
            staging_dir: ledger
                .expected_staging_dir(stale_task)
                .to_string_lossy()
                .into_owned(),
            appcontainer_profile: Some(ledger.expected_appcontainer_profile(stale_task)),
            state: LedgerState::Running,
            last_error: None,
            owner: Some(reused_owner),
        };
        ledger.reserve_record(&stale_record).unwrap();

        let mut deleted_profiles = Vec::new();
        let report = ledger
            .reconcile_report_with(|name| {
                deleted_profiles.push(name.to_owned());
                Ok(())
            })
            .unwrap();

        assert_eq!(report.skipped_live, 1);
        assert_eq!(report.reconciled, 1);
        assert!(live_work.exists());
        assert!(!stale_staging.root_dir().exists());
        assert_eq!(
            deleted_profiles,
            vec![ledger.expected_appcontainer_profile(stale_task)]
        );

        drop(live_task_lock);
        drop(owner_lock);
    }
}
