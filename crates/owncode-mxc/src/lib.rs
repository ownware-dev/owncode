//! Isolated MXC `ProcessContainer` (native PSEC) adapter crate.
//!
//! Kept outside the root Cargo workspace so `mxc-sdk` (`166` crates) does not affect core
//! incremental build times or idle daemon RAM. Enforces `MXC_TELEMETRY_COMPONENT_PATH=""`
//! at compile time to guarantee zero Microsoft UTC/Required telemetry routing.

use std::io::Read;
use std::thread;
use std::time::Instant;

use owncode_core::{
    DenialCode, IsolationDenial, MxcHelperOutcome, MxcHelperRequest, MxcHelperResponse,
    MxcProbeReport, NetworkIsolationPolicy, UiIsolationMode,
};
use thiserror::Error;

#[cfg(windows)]
const _: () = assert!(
    !mxc_sdk::mxc_telemetry::IS_UTC_ROUTED,
    "MXC telemetry must not be UTC-routed; set MXC_TELEMETRY_COMPONENT_PATH=\"\""
);

#[cfg(windows)]
const _: () = assert!(
    !mxc_sdk::mxc_telemetry::REQUIRED_COLLECTION_ELIGIBLE,
    "MXC required telemetry collection must be disabled; set MXC_TELEMETRY_COMPONENT_PATH=\"\""
);

/// Errors returned by the MXC adapter when constructing or running requests.
#[derive(Debug, Error)]
pub enum MxcAdapterError {
    #[error("MXC ProcessContainer backend is unavailable: {0}")]
    Unavailable(String),
    #[error("invalid MXC request: {0}")]
    InvalidRequest(String),
    #[error("MXC telemetry routing was not disabled at build time")]
    TelemetryEnabled,
}

/// Probes host MXC `ProcessContainer` support without launching a container.
pub fn probe_host() -> MxcProbeReport {
    #[cfg(windows)]
    {
        let support = mxc_sdk::v1::platform_support();
        let probe_res = mxc_sdk::v1::probe(None);
        match probe_res {
            Ok(probe) => MxcProbeReport {
                is_supported: support.is_supported,
                available_methods: support.available_methods,
                tier: probe.tier.map(str::to_owned),
                needs_dacl_augmentation: probe.needs_dacl_augmentation,
                base_container_api_present: probe.probes.base_container_api_present,
                supports_deny_paths: probe.probes.base_container_supports_deny_paths,
                supports_ingress_host_loopback_allow: probe
                    .probes
                    .base_container_supports_ingress_host_loopback_allow,
                supports_identityless_loopback_proxy: probe
                    .probes
                    .base_container_supports_identityless_loopback_proxy,
                isolation_session_available: probe.probes.isolation_session_available,
                hyperlight_available: probe.probes.hyperlight_available,
                is_utc_routed: mxc_sdk::mxc_telemetry::IS_UTC_ROUTED,
                required_collection_eligible: mxc_sdk::mxc_telemetry::REQUIRED_COLLECTION_ELIGIBLE,
                warnings: probe.warnings,
                error: probe.error.or(support.reason),
            },
            Err(err) => MxcProbeReport {
                is_supported: support.is_supported,
                available_methods: support.available_methods,
                tier: None,
                needs_dacl_augmentation: None,
                base_container_api_present: false,
                supports_deny_paths: false,
                supports_ingress_host_loopback_allow: false,
                supports_identityless_loopback_proxy: false,
                isolation_session_available: false,
                hyperlight_available: false,
                is_utc_routed: mxc_sdk::mxc_telemetry::IS_UTC_ROUTED,
                required_collection_eligible: mxc_sdk::mxc_telemetry::REQUIRED_COLLECTION_ELIGIBLE,
                warnings: Vec::new(),
                error: Some(err.to_string()),
            },
        }
    }

    #[cfg(not(windows))]
    {
        MxcProbeReport {
            is_supported: false,
            available_methods: Vec::new(),
            tier: None,
            needs_dacl_augmentation: None,
            base_container_api_present: false,
            supports_deny_paths: false,
            supports_ingress_host_loopback_allow: false,
            supports_identityless_loopback_proxy: false,
            isolation_session_available: false,
            hyperlight_available: false,
            is_utc_routed: false,
            required_collection_eligible: false,
            warnings: Vec::new(),
            error: Some("MXC ProcessContainer is only available on Windows".to_owned()),
        }
    }
}

/// Quotes one Windows argument according to `CommandLineToArgvW` rules.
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

/// Joins an executable path and argument vector into a properly quoted Windows command line.
pub fn format_command_line(executable: &str, args: &[String]) -> String {
    let mut line = quote_windows_arg(executable);
    for arg in args {
        line.push(' ');
        line.push_str(&quote_windows_arg(arg));
    }
    line
}

/// Translates [`MxcHelperRequest`] into an `mxc-sdk` [`ContainerRequest`] strictly targeting
/// native `ProcessContainer` (`base-container`, never elevated host prep).
#[cfg(windows)]
pub fn build_container_request(
    req: &MxcHelperRequest,
) -> Result<mxc_sdk::v1::ContainerRequest, MxcAdapterError> {
    use mxc_sdk::v1::configs::ProcessContainerConfig;
    use mxc_sdk::v1::{
        ClipboardPolicy, ContainerRequest, Containment, FilesystemPolicy, NetworkAction,
        NetworkEgressPolicy, NetworkIngressPolicy, NetworkPolicy, NetworkRuntimeConfig, UiPolicy,
    };

    if req.executable_path.trim().is_empty() {
        return Err(MxcAdapterError::InvalidRequest(
            "executable_path cannot be empty".to_owned(),
        ));
    }

    let timeout_ms = u32::try_from(req.timeout_ms)
        .map_err(|_| MxcAdapterError::InvalidRequest("timeout_ms exceeds u32::MAX".to_owned()))?;
    if timeout_ms == 0 {
        return Err(MxcAdapterError::InvalidRequest(
            "timeout_ms must be greater than zero".to_owned(),
        ));
    }

    let command = format_command_line(&req.executable_path, &req.args);
    let ui = match req.ui {
        UiIsolationMode::Disabled => UiPolicy {
            disable: true,
            clipboard: ClipboardPolicy::None,
            allow_input_injection: false,
        },
        UiIsolationMode::NoClipboardOrInjection => UiPolicy {
            disable: false,
            clipboard: ClipboardPolicy::None,
            allow_input_injection: false,
        },
    };

    let network = match &req.network {
        NetworkIsolationPolicy::DenyAll => NetworkPolicy {
            egress: Some(NetworkEgressPolicy {
                default: Some(NetworkAction::Deny),
                ..Default::default()
            }),
            ingress: Some(NetworkIngressPolicy {
                default: Some(NetworkAction::Deny),
                host_loopback: Some(NetworkAction::Deny),
            }),
            runtime_config: None,
        },
        NetworkIsolationPolicy::LoopbackProxy { proxy_url } => NetworkPolicy {
            egress: Some(NetworkEgressPolicy {
                default: Some(NetworkAction::Deny),
                ..Default::default()
            }),
            ingress: Some(NetworkIngressPolicy {
                default: Some(NetworkAction::Allow),
                host_loopback: Some(NetworkAction::Allow),
            }),
            runtime_config: Some(NetworkRuntimeConfig {
                network_proxy: Some(proxy_url.clone()),
            }),
        },
        NetworkIsolationPolicy::ScopedOAuthLoopback { allow_egress } => {
            let egress_action = if *allow_egress {
                NetworkAction::Allow
            } else {
                NetworkAction::Deny
            };
            NetworkPolicy {
                egress: Some(NetworkEgressPolicy {
                    default: Some(egress_action),
                    ..Default::default()
                }),
                ingress: Some(NetworkIngressPolicy {
                    default: Some(NetworkAction::Allow),
                    host_loopback: Some(NetworkAction::Allow),
                }),
                runtime_config: None,
            }
        }
    };

    let filesystem = FilesystemPolicy {
        readwrite_paths: req.readwrite_paths.clone(),
        readonly_paths: req.readonly_paths.clone(),
        denied_paths: req.denied_paths.clone(),
        clear_policy_on_exit: Some(true),
    };

    Ok(ContainerRequest {
        command,
        filesystem: Some(filesystem),
        network: Some(network),
        ui: Some(ui),
        timeout_ms: Some(timeout_ms),
        containment: Containment::ProcessContainer(ProcessContainerConfig::default()),
        container_name: Some(format!("owncode-{}", req.task_id.simple())),
        working_directory: req.working_directory.clone(),
        environment: Some(req.env_overrides.clone()),
        inherit_default_environment: Some(true),
    })
}

/// Runs a bounded one-shot request inside MXC `ProcessContainer` and captures bounded stdio.
#[cfg(windows)]
pub fn run_request(req: &MxcHelperRequest) -> MxcHelperResponse {
    use mxc_sdk::v1::{SpawnOptions, TelemetryConfig, WaitResult};

    let started = Instant::now();
    let probe = probe_host();
    if probe.is_utc_routed || probe.required_collection_eligible {
        return setup_failed_response(
            DenialCode::MxcTelemetryNotDisabled,
            "MXC helper detected active UTC telemetry routing",
            started,
        );
    }
    if !probe.is_supported
        || probe.tier.as_deref() != Some("base-container")
        || probe.needs_dacl_augmentation != Some(false)
        || !probe.base_container_api_present
    {
        return setup_failed_response(
            DenialCode::NoQualifiedBackend,
            probe
                .error
                .unwrap_or_else(|| "host lacks native PSEC base-container support".to_owned()),
            started,
        );
    }

    let container_req = match build_container_request(req) {
        Ok(r) => r,
        Err(err) => {
            return setup_failed_response(DenialCode::InvalidGrant, err.to_string(), started);
        }
    };

    let mut proc = match mxc_sdk::v1::spawn(
        container_req,
        SpawnOptions {
            telemetry: Some(TelemetryConfig {
                enabled: Some(false),
            }),
        },
    ) {
        Ok(proc) => proc,
        Err(err) => {
            return setup_failed_response(
                DenialCode::SpawnFailed,
                format!("mxc_sdk::v1::spawn failed: {err}"),
                started,
            );
        }
    };

    // Close child stdin immediately for one-shot tasks.
    drop(proc.take_stdin());

    let stdout_closer = proc.stdout_closer();
    let stderr_closer = proc.stderr_closer();
    let stdout_handle = spawn_bounded_reader(proc.take_stdout(), req.max_stdout_bytes);
    let stderr_handle = spawn_bounded_reader(proc.take_stderr(), req.max_stderr_bytes);

    let wait_res = proc.wait_detailed();
    let warnings = proc.warnings();

    if !matches!(wait_res, Ok(WaitResult::Exited(_))) {
        if let Some(closer) = stdout_closer {
            closer.close();
        }
        if let Some(closer) = stderr_closer {
            closer.close();
        }
    }

    drop(proc);

    let (stdout, stdout_truncated) = join_bounded_reader(stdout_handle);
    let (stderr, stderr_truncated) = join_bounded_reader(stderr_handle);

    let outcome = match wait_res {
        Ok(WaitResult::Exited(code)) => MxcHelperOutcome::Exited { code },
        Ok(WaitResult::TimedOut) => MxcHelperOutcome::TimedOut,
        Err(err) => MxcHelperOutcome::SetupFailed(IsolationDenial::new(
            DenialCode::SpawnFailed,
            format!("MXC wait_detailed failed: {err}"),
        )),
    };

    MxcHelperResponse {
        outcome,
        stdout,
        stderr,
        stdout_truncated,
        stderr_truncated,
        warnings,
        duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    }
}

/// Runs a streaming interactive/ACP request with inherited stdio inside MXC `ProcessContainer`.
#[cfg(windows)]
pub fn exec_streaming_request(req: &MxcHelperRequest) -> Result<i32, MxcAdapterError> {
    use mxc_sdk::v1::{SpawnExtendedOptions, SpawnStdio, TelemetryConfig, WaitResult};

    let probe = probe_host();
    if probe.is_utc_routed || probe.required_collection_eligible {
        return Err(MxcAdapterError::TelemetryEnabled);
    }
    if !probe.is_supported
        || probe.tier.as_deref() != Some("base-container")
        || probe.needs_dacl_augmentation != Some(false)
    {
        return Err(MxcAdapterError::Unavailable(probe.error.unwrap_or_else(
            || "host lacks native PSEC base-container support".to_owned(),
        )));
    }

    let container_req = build_container_request(req)?;
    let mut options = SpawnExtendedOptions::default();
    options.telemetry = Some(TelemetryConfig {
        enabled: Some(false),
    });
    options.stdio = SpawnStdio::Inherit;

    let mut proc = mxc_sdk::v1::spawn_with_extended_options(container_req, options)
        .map_err(|err| MxcAdapterError::Unavailable(err.to_string()))?;

    match proc.wait_detailed() {
        Ok(WaitResult::Exited(code)) => Ok(code),
        Ok(WaitResult::TimedOut) => Ok(124),
        Err(err) => Err(MxcAdapterError::Unavailable(err.to_string())),
    }
}

/// Non-Windows fallback implementation returning a fail-closed setup error.
#[cfg(not(windows))]
pub fn run_request(_req: &MxcHelperRequest) -> MxcHelperResponse {
    setup_failed_response(
        DenialCode::NoQualifiedBackend,
        "MXC ProcessContainer is only supported on Windows",
        Instant::now(),
    )
}

/// Non-Windows fallback returning unavailable.
#[cfg(not(windows))]
pub fn exec_streaming_request(_req: &MxcHelperRequest) -> Result<i32, MxcAdapterError> {
    Err(MxcAdapterError::Unavailable(
        "MXC ProcessContainer is only supported on Windows".to_owned(),
    ))
}

#[allow(dead_code)]
fn spawn_bounded_reader(
    reader: Option<Box<dyn Read + Send>>,
    max_bytes: usize,
) -> thread::JoinHandle<(Vec<u8>, bool)> {
    thread::spawn(move || {
        let Some(mut stream) = reader else {
            return (Vec::new(), false);
        };
        let mut retained = Vec::new();
        let mut truncated = false;
        let mut buf = [0u8; 8192];

        loop {
            match stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    let remaining = max_bytes.saturating_sub(retained.len());
                    if remaining > 0 {
                        let to_copy = n.min(remaining);
                        retained.extend_from_slice(&buf[..to_copy]);
                        if to_copy < n {
                            truncated = true;
                        }
                    } else {
                        truncated = true;
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }

        (retained, truncated)
    })
}

#[allow(dead_code)]
fn join_bounded_reader(handle: thread::JoinHandle<(Vec<u8>, bool)>) -> (Vec<u8>, bool) {
    handle.join().unwrap_or_else(|_| (Vec::new(), false))
}

fn setup_failed_response(
    code: DenialCode,
    reason: impl Into<String>,
    started: Instant,
) -> MxcHelperResponse {
    MxcHelperResponse {
        outcome: MxcHelperOutcome::SetupFailed(IsolationDenial::new(code, reason)),
        stdout: Vec::new(),
        stderr: Vec::new(),
        stdout_truncated: false,
        stderr_truncated: false,
        warnings: Vec::new(),
        duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn quotes_windows_arguments_safely() {
        assert_eq!(quote_windows_arg("simple"), "simple");
        assert_eq!(quote_windows_arg("two words"), "\"two words\"");
        assert_eq!(quote_windows_arg("a\"b"), "\"a\\\"b\"");
        assert_eq!(
            quote_windows_arg("C:\\dir with space\\"),
            "\"C:\\dir with space\\\\\""
        );
    }

    #[test]
    fn probe_reports_telemetry_disabled_at_compile_time() {
        let report = probe_host();
        assert!(!report.is_utc_routed);
        assert!(!report.required_collection_eligible);
    }

    #[cfg(windows)]
    #[test]
    fn builds_process_container_request_with_ui_and_network_policies() {
        let req = MxcHelperRequest {
            task_id: owncode_core::RunId::new().0,
            executable_path: "C:\\Tools\\probe.exe".to_owned(),
            args: vec!["--flag".to_owned(), "hello world".to_owned()],
            working_directory: Some("C:\\Scratch".to_owned()),
            env_overrides: vec![("HOME".to_owned(), "C:\\Home".to_owned())],
            preserve_host_localappdata: true,
            readonly_paths: vec!["C:\\Input".to_owned()],
            readwrite_paths: vec!["C:\\Scratch".to_owned()],
            denied_paths: vec!["C:\\Secret".to_owned()],
            ui: UiIsolationMode::Disabled,
            network: NetworkIsolationPolicy::LoopbackProxy {
                proxy_url: "http://127.0.0.1:18080".to_owned(),
            },
            timeout_ms: 2_500,
            max_stdout_bytes: 4096,
            max_stderr_bytes: 4096,
        };

        let built = build_container_request(&req).unwrap();
        assert_eq!(built.command, "C:\\Tools\\probe.exe --flag \"hello world\"");
        assert_eq!(built.timeout_ms, Some(2_500));
        assert_eq!(built.inherit_default_environment, Some(true));
        let fs = built.filesystem.unwrap();
        assert_eq!(fs.denied_paths, vec!["C:\\Secret"]);
        assert_eq!(fs.clear_policy_on_exit, Some(true));
        assert!(built.ui.unwrap().disable);
        let net = built.network.unwrap();
        assert_eq!(
            net.runtime_config.unwrap().network_proxy.as_deref(),
            Some("http://127.0.0.1:18080")
        );
    }
}
