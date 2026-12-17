//! Gate I2 native integration test suite for Hardened AppContainer and MXC ProcessContainer.

#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

use std::fs;
use std::io::ErrorKind;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use owncode_core::{
    CleanupState, DenialCode, GRANT_SCHEMA_VERSION, IsolationBackend, LaunchGrant, LaunchPurpose,
    NetworkIsolationPolicy, ResourceLimits, SelectedInput, TerminationStatus, UiIsolationMode,
};
use owncode_launcher::IsolatedLauncher;
use owncode_launcher::cleanup::{CleanupLedger, LedgerRecord, LedgerState};
use sha2::{Digest, Sha256};
use tempfile::tempdir;
use uuid::Uuid;

fn locate_i2_probe() -> PathBuf {
    let exe = std::env::current_exe().expect("current_exe");
    for ancestor in exe.ancestors() {
        let candidate = ancestor.join("examples").join("i2_probe.exe");
        if candidate.is_file() {
            return candidate;
        }
    }

    if let Ok(target_dir) = std::env::var("CARGO_TARGET_DIR") {
        let candidate = PathBuf::from(target_dir)
            .join("debug")
            .join("examples")
            .join("i2_probe.exe");
        if candidate.is_file() {
            return candidate;
        }
    }

    let workspace_fallback = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("debug")
        .join("examples")
        .join("i2_probe.exe");
    assert!(
        workspace_fallback.is_file(),
        "i2_probe.exe not found (searched ancestors of {} and {}); run `cargo build -p owncode-launcher --example i2_probe` first",
        exe.display(),
        workspace_fallback.display()
    );
    workspace_fallback
}

fn locate_mxc_helper() -> PathBuf {
    if let Ok(explicit) = std::env::var("OWNCODE_MXC_HELPER_PATH") {
        let path = PathBuf::from(&explicit);
        assert!(
            path.is_file(),
            "OWNCODE_MXC_HELPER_PATH={explicit} does not point to an existing binary"
        );
        return path;
    }

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let release = manifest_dir
        .join("..")
        .join("owncode-mxc")
        .join("target")
        .join("release")
        .join("owncode-mxc-helper.exe");
    assert!(
        release.is_file(),
        "release MXC helper not found at {}; build crates/owncode-mxc in release mode first",
        release.display()
    );
    release
}

fn sha256_file(path: &Path) -> (String, u64) {
    let bytes = fs::read(path).expect("read file for sha256");
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(hex, "{byte:02x}");
    }
    (hex, bytes.len() as u64)
}

fn base_grant(exe: &Path, args: Vec<String>, backend: IsolationBackend) -> LaunchGrant {
    LaunchGrant {
        grant_version: GRANT_SCHEMA_VERSION,
        task_id: Uuid::new_v4(),
        purpose: LaunchPurpose::FixedHelper,
        executable_path: exe.to_string_lossy().into_owned(),
        executable_sha256: None,
        args,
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
        preferred_backend: Some(backend),
    }
}

#[test]
fn appcontainer_positive_sort_and_immutable_input_denials() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let launcher = IsolatedLauncher::new(tmp.path().join("state"));

    let src_input = tmp.path().join("sample.txt");
    fs::write(&src_input, b"cherry\napple\nbanana\n").unwrap();
    let (sha, len) = sha256_file(&src_input);

    let task_id = Uuid::new_v4();
    let staged_input_path = tmp
        .path()
        .join("state")
        .join("tasks")
        .join(task_id.simple().to_string())
        .join("input")
        .join("sample.txt");

    let mut grant = base_grant(
        &probe,
        vec![
            "sort".to_owned(),
            staged_input_path.to_string_lossy().into_owned(),
        ],
        IsolationBackend::HardenedAppContainer,
    );
    grant.task_id = task_id;
    grant.inputs.push(SelectedInput {
        logical_name: "sample.txt".to_owned(),
        source_path: src_input.to_string_lossy().into_owned(),
        expected_sha256: sha.clone(),
        expected_bytes: len,
    });

    let receipt = launcher.execute(&grant);
    assert_eq!(receipt.backend, IsolationBackend::HardenedAppContainer);
    assert_eq!(receipt.termination, TerminationStatus::Exited { code: 0 });
    assert_eq!(receipt.cleanup, CleanupState::Verified);
    assert_eq!(
        String::from_utf8_lossy(&receipt.stdout),
        "apple\nbanana\ncherry\n"
    );
    assert!(
        !tmp.path()
            .join("state")
            .join("tasks")
            .join(task_id.simple().to_string())
            .exists(),
        "task staging dir must be removed after verified cleanup"
    );

    // Tampered digest fails closed before launch.
    let mut bad_grant = base_grant(
        &probe,
        vec!["sort".to_owned(), "x".to_owned()],
        IsolationBackend::HardenedAppContainer,
    );
    bad_grant.inputs.push(SelectedInput {
        logical_name: "sample.txt".to_owned(),
        source_path: src_input.to_string_lossy().into_owned(),
        expected_sha256: "f".repeat(64),
        expected_bytes: len,
    });
    let bad_receipt = launcher.execute(&bad_grant);
    match bad_receipt.termination {
        TerminationStatus::SetupFailed(d) => assert_eq!(d.code, DenialCode::UntrustedInput),
        other => panic!("expected SetupFailed(UntrustedInput), got {other:?}"),
    }

    // Forbidden read of a private logon-only file outside staging must fail.
    let private_file = tmp.path().join("private_secret.txt");
    fs::write(&private_file, b"TOP_SECRET_VALUE").unwrap();
    let forbid_read = base_grant(
        &probe,
        vec![
            "forbid-read".to_owned(),
            private_file.to_string_lossy().into_owned(),
        ],
        IsolationBackend::HardenedAppContainer,
    );
    let read_receipt = launcher.execute(&forbid_read);
    assert_eq!(
        read_receipt.termination,
        TerminationStatus::Exited { code: 0 }
    );
    let stdout = String::from_utf8_lossy(&read_receipt.stdout);
    assert!(stdout.starts_with("DENIED:"), "unexpected stdout: {stdout}");

    // Forbidden append to immutable staged input must fail.
    let write_task_id = Uuid::new_v4();
    let write_staged_path = tmp
        .path()
        .join("state")
        .join("tasks")
        .join(write_task_id.simple().to_string())
        .join("input")
        .join("sample.txt");
    let mut forbid_write = base_grant(
        &probe,
        vec![
            "forbid-write".to_owned(),
            write_staged_path.to_string_lossy().into_owned(),
        ],
        IsolationBackend::HardenedAppContainer,
    );
    forbid_write.task_id = write_task_id;
    forbid_write.inputs.push(SelectedInput {
        logical_name: "sample.txt".to_owned(),
        source_path: src_input.to_string_lossy().into_owned(),
        expected_sha256: sha,
        expected_bytes: len,
    });
    let write_receipt = launcher.execute(&forbid_write);
    assert_eq!(
        write_receipt.termination,
        TerminationStatus::Exited { code: 0 }
    );
    let write_stdout = String::from_utf8_lossy(&write_receipt.stdout);
    assert!(
        write_stdout.starts_with("DENIED:"),
        "expected DENIED on immutable input append, got {write_stdout}"
    );
}

#[test]
fn appcontainer_denies_clipboard_in_both_ui_modes() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let launcher = IsolatedLauncher::new(tmp.path().join("state"));

    for ui in [
        UiIsolationMode::Disabled,
        UiIsolationMode::NoClipboardOrInjection,
    ] {
        let mut grant = base_grant(
            &probe,
            vec!["check-clipboard".to_owned()],
            IsolationBackend::HardenedAppContainer,
        );
        grant.ui = ui;
        let receipt = launcher.execute(&grant);
        assert_eq!(receipt.termination, TerminationStatus::Exited { code: 0 });
        let out = String::from_utf8_lossy(&receipt.stdout);
        assert!(
            out.contains("CLIPBOARD_DENIED"),
            "clipboard must be denied under {ui:?}, got {out}"
        );
    }
}

#[test]
fn appcontainer_isolates_cross_task_scratch_and_cleans_up() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let launcher = IsolatedLauncher::new(tmp.path().join("state"));

    let t1_id = Uuid::new_v4();
    let t1_root = tmp
        .path()
        .join("state")
        .join("tasks")
        .join(t1_id.simple().to_string());
    let t1_marker = t1_root.join("scratch").join("secret.txt");

    let mut g1 = base_grant(
        &probe,
        vec![
            "scratch-write".to_owned(),
            t1_marker.to_string_lossy().into_owned(),
            "TASK1_ONLY".to_owned(),
        ],
        IsolationBackend::HardenedAppContainer,
    );
    g1.task_id = t1_id;
    let r1 = launcher.execute(&g1);
    assert_eq!(r1.termination, TerminationStatus::Exited { code: 0 });
    assert_eq!(r1.cleanup, CleanupState::Verified);
    assert!(!t1_root.exists());

    let g2 = base_grant(
        &probe,
        vec![
            "forbid-read".to_owned(),
            t1_marker.to_string_lossy().into_owned(),
        ],
        IsolationBackend::HardenedAppContainer,
    );
    let r2 = launcher.execute(&g2);
    assert_eq!(r2.termination, TerminationStatus::Exited { code: 0 });
    assert!(String::from_utf8_lossy(&r2.stdout).starts_with("DENIED:"));
}

#[test]
fn appcontainer_blocks_loopback_network() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let launcher = IsolatedLauncher::new(tmp.path().join("state"));

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let stop = Arc::new(AtomicBool::new(false));
    let hits = Arc::new(AtomicUsize::new(0));

    let stop_bg = Arc::clone(&stop);
    let hits_bg = Arc::clone(&hits);
    let server = std::thread::spawn(move || {
        while !stop_bg.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok(_) => {
                    hits_bg.fetch_add(1, Ordering::Relaxed);
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    let grant = base_grant(
        &probe,
        vec!["connect-loopback".to_owned(), port.to_string()],
        IsolationBackend::HardenedAppContainer,
    );
    let receipt = launcher.execute(&grant);
    stop.store(true, Ordering::Relaxed);
    let _ = server.join();

    assert_eq!(receipt.termination, TerminationStatus::Exited { code: 0 });
    assert!(String::from_utf8_lossy(&receipt.stdout).contains("NET_BLOCKED"));
    assert_eq!(hits.load(Ordering::Relaxed), 0);
}

#[test]
fn appcontainer_enforces_active_process_limit_and_timeout_tree_kill() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let (probe_sha, probe_len) = sha256_file(&probe);
    let launcher = IsolatedLauncher::new(tmp.path().join("state"));

    // 1. ActiveProcessLimit = 1 blocks child process spawn with Win32 error 1816.
    let t1 = Uuid::new_v4();
    let t1_root = tmp
        .path()
        .join("state")
        .join("tasks")
        .join(t1.simple().to_string());
    let staged_child_exe = t1_root.join("input").join("probe_child.exe");
    let marker_1 = t1_root.join("scratch").join("child_done.txt");
    let mut g1 = base_grant(
        &probe,
        vec![
            "spawn-child".to_owned(),
            staged_child_exe.to_string_lossy().into_owned(),
            marker_1.to_string_lossy().into_owned(),
            "20".to_owned(),
        ],
        IsolationBackend::HardenedAppContainer,
    );
    g1.task_id = t1;
    g1.limits.max_contained_processes = 1;
    g1.inputs.push(SelectedInput {
        logical_name: "probe_child.exe".to_owned(),
        source_path: probe.to_string_lossy().into_owned(),
        expected_sha256: probe_sha.clone(),
        expected_bytes: probe_len,
    });
    let r1 = launcher.execute(&g1);
    assert_eq!(r1.termination, TerminationStatus::Exited { code: 0 });
    let out1 = String::from_utf8_lossy(&r1.stdout);
    assert!(
        out1.contains("CHILD_SPAWN_DENIED:1816"),
        "expected Win32 error 1816 under ActiveProcessLimit=1, got {out1}"
    );

    // 2. Timeout terminates whole process tree before child writes marker or holds staging open.
    let t2 = Uuid::new_v4();
    let t2_root = tmp
        .path()
        .join("state")
        .join("tasks")
        .join(t2.simple().to_string());
    let staged_child_2 = t2_root.join("input").join("probe_child.exe");
    let scratch_marker = t2_root.join("scratch").join("should_never_exist.txt");
    let mut g2 = base_grant(
        &probe,
        vec![
            "spawn-child".to_owned(),
            staged_child_2.to_string_lossy().into_owned(),
            scratch_marker.to_string_lossy().into_owned(),
            "3000".to_owned(),
        ],
        IsolationBackend::HardenedAppContainer,
    );
    g2.task_id = t2;
    g2.limits.max_contained_processes = 2;
    g2.limits.timeout_ms = 400;
    g2.inputs.push(SelectedInput {
        logical_name: "probe_child.exe".to_owned(),
        source_path: probe.to_string_lossy().into_owned(),
        expected_sha256: probe_sha,
        expected_bytes: probe_len,
    });
    let started = Instant::now();
    let r2 = launcher.execute(&g2);
    assert_eq!(r2.termination, TerminationStatus::TimedOut);
    assert_eq!(r2.cleanup, CleanupState::Verified);
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "timeout teardown took too long: {:?}",
        started.elapsed()
    );
    assert!(!t2_root.exists());
}

#[test]
fn appcontainer_enforces_job_memory_limit_and_bounded_output() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let launcher = IsolatedLauncher::new(tmp.path().join("state"));

    // 32 MiB limit must reject a 48 MiB physical commit allocation.
    let mut small = base_grant(
        &probe,
        vec!["alloc-mb".to_owned(), "48".to_owned()],
        IsolationBackend::HardenedAppContainer,
    );
    small.limits.max_memory_bytes = 32 * 1024 * 1024;
    let small_receipt = launcher.execute(&small);
    let small_out = String::from_utf8_lossy(&small_receipt.stdout);
    assert!(
        !small_out.contains("ALLOC_OK:"),
        "48 MiB allocation must fail under 32 MiB JobMemoryLimit, got {:?} / {small_out}",
        small_receipt.termination
    );

    // 128 MiB limit must allow the 48 MiB allocation.
    let mut big = base_grant(
        &probe,
        vec!["alloc-mb".to_owned(), "48".to_owned()],
        IsolationBackend::HardenedAppContainer,
    );
    big.limits.max_memory_bytes = 128 * 1024 * 1024;
    let big_receipt = launcher.execute(&big);
    assert_eq!(
        big_receipt.termination,
        TerminationStatus::Exited { code: 0 }
    );
    assert!(String::from_utf8_lossy(&big_receipt.stdout).contains("ALLOC_OK:"));

    // Bounded stdout capture truncates cleanly at max_stdout_bytes without deadlock.
    let mut flood = base_grant(
        &probe,
        vec!["flood-stdout".to_owned(), "32768".to_owned()],
        IsolationBackend::HardenedAppContainer,
    );
    flood.limits.max_stdout_bytes = 4096;
    let flood_receipt = launcher.execute(&flood);
    assert_eq!(
        flood_receipt.termination,
        TerminationStatus::Exited { code: 0 }
    );
    assert_eq!(flood_receipt.stdout.len(), 4096);
    assert!(flood_receipt.stdout_truncated);
}

#[test]
fn appcontainer_quarantine_backlog_blocks_launches_and_reconciles() {
    let tmp = tempdir().unwrap();
    let state_root = tmp.path().join("state");
    let probe = locate_i2_probe();
    let launcher = IsolatedLauncher::new(&state_root).with_max_quarantined_backlog(1);

    let ledger = CleanupLedger::new(&state_root).unwrap();
    let stale_task_id = Uuid::new_v4();
    let stale_dir = ledger.expected_staging_dir(stale_task_id);
    fs::create_dir_all(&stale_dir).unwrap();
    let mut stale = LedgerRecord {
        task_id: stale_task_id,
        backend: IsolationBackend::HardenedAppContainer,
        staging_dir: stale_dir.to_string_lossy().into_owned(),
        appcontainer_profile: None,
        state: LedgerState::Quarantined,
        last_error: Some("simulated crash".to_owned()),
        owner: None,
    };
    ledger
        .mark_quarantined(&mut stale, "simulated crash".to_owned())
        .unwrap();

    let grant = base_grant(
        &probe,
        vec!["check-clipboard".to_owned()],
        IsolationBackend::HardenedAppContainer,
    );
    let blocked = launcher.execute(&grant);
    match blocked.termination {
        TerminationStatus::SetupFailed(d) => assert_eq!(d.code, DenialCode::CleanupBacklogExceeded),
        other => panic!("expected CleanupBacklogExceeded, got {other:?}"),
    }

    assert_eq!(launcher.reconcile_quarantine(), 1);
    assert!(!stale_dir.exists());

    let allowed = launcher.execute(&grant);
    assert_eq!(allowed.termination, TerminationStatus::Exited { code: 0 });
}

#[test]
fn appcontainer_rejects_scoped_oauth_loopback() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let launcher = IsolatedLauncher::new(tmp.path().join("state"));

    let mut grant = base_grant(
        &probe,
        vec!["check-clipboard".to_owned()],
        IsolationBackend::HardenedAppContainer,
    );
    grant.purpose = LaunchPurpose::OfficialCliOAuthLogin;
    grant.network = NetworkIsolationPolicy::ScopedOAuthLoopback { allow_egress: true };

    let receipt = launcher.execute(&grant);
    match receipt.termination {
        TerminationStatus::SetupFailed(d) => {
            assert_eq!(d.code, DenialCode::LoopbackOAuthRequiresPsec);
        }
        other => panic!("expected LoopbackOAuthRequiresPsec, got {other:?}"),
    }
}

#[test]
fn appcontainer_denies_write_dac_on_scratch_and_cleans_up() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let (probe_sha, _) = sha256_file(&probe);
    let state_root = tmp.path().join("state");
    let launcher = IsolatedLauncher::new(&state_root);

    let task_id = Uuid::new_v4();
    let task_root = state_root.join("tasks").join(task_id.simple().to_string());
    let task_scratch = task_root.join("scratch");

    let mut grant = base_grant(
        &probe,
        vec![
            "try-write-dac".to_owned(),
            task_scratch.to_string_lossy().into_owned(),
        ],
        IsolationBackend::HardenedAppContainer,
    );
    grant.task_id = task_id;
    grant.executable_sha256 = Some(probe_sha);

    let receipt = launcher.execute(&grant);
    assert_eq!(receipt.termination, TerminationStatus::Exited { code: 0 });
    assert_eq!(receipt.cleanup, CleanupState::Verified);
    let stdout = String::from_utf8_lossy(&receipt.stdout);
    assert!(
        stdout.contains("WRITE_DAC_DENIED:5"),
        "AppContainer child must receive ERROR_ACCESS_DENIED (5) on WRITE_DAC, got: {stdout}"
    );
    assert!(!task_root.exists());
}

#[test]
fn mxc_probe_and_release_binary_zero_telemetry_audit() {
    let tmp = tempdir().unwrap();
    let helper = locate_mxc_helper();
    let launcher = IsolatedLauncher::new(tmp.path().join("state")).with_mxc_helper(&helper);

    let caps = launcher.probe_host();
    assert!(
        caps.mxc_psec_qualified,
        "MXC PSEC must qualify on host: {caps:?}"
    );
    let report = caps.mxc_probe.expect("mxc_probe present");
    assert_eq!(report.tier.as_deref(), Some("base-container"));
    assert_eq!(report.needs_dacl_augmentation, Some(false));
    assert!(!report.is_utc_routed);
    assert!(!report.required_collection_eligible);

    // Binary PE audit: ensure release binary contains zero `mxc_telemetry.dll` ASCII or UTF-16LE refs.
    let bin = fs::read(&helper).expect("read release mxc helper");
    let ascii = b"mxc_telemetry.dll";
    assert!(
        !bin.windows(ascii.len())
            .any(|w| w.eq_ignore_ascii_case(ascii)),
        "release binary unexpectedly references mxc_telemetry.dll (ASCII)"
    );
    let utf16: Vec<u8> = "mxc_telemetry.dll"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    assert!(
        !bin.windows(utf16.len()).any(|w| w == utf16.as_slice()),
        "release binary unexpectedly references mxc_telemetry.dll (UTF-16LE)"
    );
}

#[test]
fn mxc_positive_sort_denied_paths_and_clipboard() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let probe_dir = probe.parent().unwrap().to_path_buf();
    let helper = locate_mxc_helper();
    let launcher = IsolatedLauncher::new(tmp.path().join("state")).with_mxc_helper(&helper);

    let ro_parent = tmp.path().join("ro_parent");
    fs::create_dir_all(&ro_parent).unwrap();
    let allowed_file = ro_parent.join("allowed.txt");
    let denied_file = ro_parent.join("denied.txt");
    fs::write(&allowed_file, b"z\na\nm\n").unwrap();
    fs::write(&denied_file, b"MXC_DENIED_SECRET").unwrap();

    // 1. Positive sort inside MXC `ui.disable: true` (`UiIsolationMode::Disabled`).
    let mut sort_grant = base_grant(
        &probe,
        vec![
            "sort".to_owned(),
            allowed_file.to_string_lossy().into_owned(),
        ],
        IsolationBackend::MxcProcessContainer,
    );
    let (probe_sha, _) = sha256_file(&probe);
    sort_grant.executable_sha256 = Some(probe_sha);
    sort_grant
        .readonly_paths
        .push(probe_dir.to_string_lossy().into_owned());
    sort_grant
        .readonly_paths
        .push(ro_parent.to_string_lossy().into_owned());
    sort_grant
        .denied_paths
        .push(denied_file.to_string_lossy().into_owned());

    let sort_receipt = launcher.execute(&sort_grant);
    assert_eq!(sort_receipt.backend, IsolationBackend::MxcProcessContainer);
    assert_eq!(
        sort_receipt.termination,
        TerminationStatus::Exited { code: 0 }
    );
    assert_eq!(sort_receipt.cleanup, CleanupState::Verified);
    assert_eq!(String::from_utf8_lossy(&sort_receipt.stdout), "a\nm\nz\n");

    // 2. `deniedPaths` blocks reading `denied.txt` inside an allowed parent directory.
    let mut deny_grant = base_grant(
        &probe,
        vec![
            "forbid-read".to_owned(),
            denied_file.to_string_lossy().into_owned(),
        ],
        IsolationBackend::MxcProcessContainer,
    );
    deny_grant
        .readonly_paths
        .push(probe_dir.to_string_lossy().into_owned());
    deny_grant
        .readonly_paths
        .push(ro_parent.to_string_lossy().into_owned());
    deny_grant
        .denied_paths
        .push(denied_file.to_string_lossy().into_owned());

    let deny_receipt = launcher.execute(&deny_grant);
    assert_eq!(
        deny_receipt.termination,
        TerminationStatus::Exited { code: 0 }
    );
    assert!(
        String::from_utf8_lossy(&deny_receipt.stdout).starts_with("DENIED:"),
        "MXC deniedPaths failed to block denied.txt: {}",
        String::from_utf8_lossy(&deny_receipt.stdout)
    );

    // 3. Clipboard denied under both `UiIsolationMode::Disabled` and `NoClipboardOrInjection`.
    for ui in [
        UiIsolationMode::Disabled,
        UiIsolationMode::NoClipboardOrInjection,
    ] {
        let mut cb_grant = base_grant(
            &probe,
            vec!["check-clipboard".to_owned()],
            IsolationBackend::MxcProcessContainer,
        );
        cb_grant.ui = ui;
        cb_grant
            .readonly_paths
            .push(probe_dir.to_string_lossy().into_owned());
        let cb_receipt = launcher.execute(&cb_grant);
        assert_eq!(
            cb_receipt.termination,
            TerminationStatus::Exited { code: 0 }
        );
        let out = String::from_utf8_lossy(&cb_receipt.stdout);
        assert!(
            out.contains("CLIPBOARD_DENIED"),
            "MXC clipboard must be denied under {ui:?}, got {out}"
        );
    }
}

#[test]
fn mxc_blocks_loopback_network() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let probe_dir = probe.parent().unwrap().to_path_buf();
    let helper = locate_mxc_helper();
    let launcher = IsolatedLauncher::new(tmp.path().join("state")).with_mxc_helper(&helper);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let stop = Arc::new(AtomicBool::new(false));
    let hits = Arc::new(AtomicUsize::new(0));

    let stop_bg = Arc::clone(&stop);
    let hits_bg = Arc::clone(&hits);
    let server = std::thread::spawn(move || {
        while !stop_bg.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok(_) => {
                    hits_bg.fetch_add(1, Ordering::Relaxed);
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    let mut grant = base_grant(
        &probe,
        vec!["connect-loopback".to_owned(), port.to_string()],
        IsolationBackend::MxcProcessContainer,
    );
    grant
        .readonly_paths
        .push(probe_dir.to_string_lossy().into_owned());
    let receipt = launcher.execute(&grant);
    stop.store(true, Ordering::Relaxed);
    let _ = server.join();

    assert_eq!(receipt.termination, TerminationStatus::Exited { code: 0 });
    assert!(String::from_utf8_lossy(&receipt.stdout).contains("NET_BLOCKED"));
    assert_eq!(hits.load(Ordering::Relaxed), 0);
}

#[test]
fn mxc_outer_nested_job_enforces_process_memory_and_timeout() {
    let tmp = tempdir().unwrap();
    let probe = locate_i2_probe();
    let probe_dir = probe.parent().unwrap().to_path_buf();
    let (probe_sha, probe_len) = sha256_file(&probe);
    let helper = locate_mxc_helper();
    let launcher = IsolatedLauncher::new(tmp.path().join("state")).with_mxc_helper(&helper);

    // 1. Outer Nested Job ActiveProcessLimit (1 + 1 helper = 2) blocks grandchild with 1816.
    let t1 = Uuid::new_v4();
    let t1_root = tmp
        .path()
        .join("state")
        .join("tasks")
        .join(t1.simple().to_string());
    let staged_child_exe = t1_root.join("input").join("probe_child.exe");
    let marker_1 = t1_root.join("scratch").join("m.txt");
    let mut g1 = base_grant(
        &probe,
        vec![
            "spawn-child".to_owned(),
            staged_child_exe.to_string_lossy().into_owned(),
            marker_1.to_string_lossy().into_owned(),
            "20".to_owned(),
        ],
        IsolationBackend::MxcProcessContainer,
    );
    g1.task_id = t1;
    g1.limits.max_contained_processes = 1;
    g1.readonly_paths
        .push(probe_dir.to_string_lossy().into_owned());
    g1.inputs.push(SelectedInput {
        logical_name: "probe_child.exe".to_owned(),
        source_path: probe.to_string_lossy().into_owned(),
        expected_sha256: probe_sha.clone(),
        expected_bytes: probe_len,
    });
    let r1 = launcher.execute(&g1);
    assert_eq!(r1.termination, TerminationStatus::Exited { code: 0 });
    let out1 = String::from_utf8_lossy(&r1.stdout);
    assert!(
        out1.contains("CHILD_SPAWN_DENIED:1816"),
        "expected outer Nested Job error 1816 over MXC, got {out1}"
    );

    // 2. Outer Nested Job JobMemoryLimit: 32 MiB fails on 48 MiB, 128 MiB passes.
    let mut small = base_grant(
        &probe,
        vec!["alloc-mb".to_owned(), "48".to_owned()],
        IsolationBackend::MxcProcessContainer,
    );
    small
        .readonly_paths
        .push(probe_dir.to_string_lossy().into_owned());
    small.limits.max_memory_bytes = 32 * 1024 * 1024;
    let small_r = launcher.execute(&small);
    let small_out = String::from_utf8_lossy(&small_r.stdout);
    assert!(
        !small_out.contains("ALLOC_OK:"),
        "48 MiB allocation over MXC must fail under 32 MiB outer JobMemoryLimit, got {:?} / {small_out}",
        small_r.termination
    );

    let mut big = base_grant(
        &probe,
        vec!["alloc-mb".to_owned(), "48".to_owned()],
        IsolationBackend::MxcProcessContainer,
    );
    big.readonly_paths
        .push(probe_dir.to_string_lossy().into_owned());
    big.limits.max_memory_bytes = 128 * 1024 * 1024;
    let big_r = launcher.execute(&big);
    assert_eq!(big_r.termination, TerminationStatus::Exited { code: 0 });
    assert!(String::from_utf8_lossy(&big_r.stdout).contains("ALLOC_OK:"));

    // 3. Timeout kills contained tree cleanly (even with a writable marker dir) and classifies TimedOut.
    let t2 = Uuid::new_v4();
    let t2_root = tmp
        .path()
        .join("state")
        .join("tasks")
        .join(t2.simple().to_string());
    let staged_child_2 = t2_root.join("input").join("probe_child.exe");
    let marker_dir = tmp.path().join("mxc_rw_marker");
    fs::create_dir_all(&marker_dir).unwrap();
    let external_marker = marker_dir.join("mxc_timeout_marker.txt");
    let mut g2 = base_grant(
        &probe,
        vec![
            "spawn-child".to_owned(),
            staged_child_2.to_string_lossy().into_owned(),
            external_marker.to_string_lossy().into_owned(),
            "3000".to_owned(),
        ],
        IsolationBackend::MxcProcessContainer,
    );
    g2.task_id = t2;
    g2.limits.max_contained_processes = 2;
    g2.limits.timeout_ms = 500;
    g2.readonly_paths
        .push(probe_dir.to_string_lossy().into_owned());
    g2.readwrite_paths
        .push(marker_dir.to_string_lossy().into_owned());
    g2.inputs.push(SelectedInput {
        logical_name: "probe_child.exe".to_owned(),
        source_path: probe.to_string_lossy().into_owned(),
        expected_sha256: probe_sha,
        expected_bytes: probe_len,
    });
    let started = Instant::now();
    let r2 = launcher.execute(&g2);
    assert_eq!(r2.termination, TerminationStatus::TimedOut);
    assert_eq!(r2.cleanup, CleanupState::Verified);
    assert!(started.elapsed() < Duration::from_secs(4));
    std::thread::sleep(Duration::from_millis(600));
    assert!(!external_marker.exists());
}
