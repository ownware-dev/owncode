//! Pure isolation contracts, launch grants, denial codes, and receipts.
//!
//! All types in this module are pure data and validation rules with zero I/O.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Current schema version for [`LaunchGrant`].
pub const GRANT_SCHEMA_VERSION: u32 = 1;

/// Minimum allowed job memory ceiling (16 MiB) to avoid unusable container starts.
pub const MIN_MEMORY_LIMIT_BYTES: u64 = 16 * 1024 * 1024;

/// Qualified OS containment backend selected for a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IsolationBackend {
    /// Microsoft Execution Containers (`ProcessContainer` / native PSEC) wrapped in a Win32 Nested Job Object.
    MxcProcessContainer,
    /// Hardened Windows AppContainer (`JOB_OBJECT_UILIMIT_*` + optional Win32k disable) wrapped in a Job Object.
    HardenedAppContainer,
    /// No qualified OS isolation backend is available for the requested workload.
    Unsupported,
}

/// Purpose classification for an isolated launch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchPurpose {
    /// Bounded version or readiness probe of a verified executable.
    VersionProbe,
    /// Disposable fixed helper operating on immutable selected inputs.
    FixedHelper,
    /// No-tools, non-shell execution of a qualified official CLI.
    OfficialCliTask,
    /// Scoped vendor OAuth login attempt requiring host loopback callback.
    OfficialCliOAuthLogin,
}

/// UI and Win32k restriction posture for the contained process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiIsolationMode {
    /// Strict default (`ui.disable: true` / `DisallowWin32kSystemCalls`).
    #[default]
    Disabled,
    /// Allows Win32k DLL initialization while denying clipboard access and input injection.
    NoClipboardOrInjection,
}

/// Network boundary policy for the contained process.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum NetworkIsolationPolicy {
    /// Default-deny all inbound and outbound network access.
    #[default]
    DenyAll,
    /// Route outbound traffic exclusively through a verified localhost proxy endpoint.
    LoopbackProxy { proxy_url: String },
    /// Permit host-to-container loopback exclusively during [`LaunchPurpose::OfficialCliOAuthLogin`].
    ScopedOAuthLoopback { allow_egress: bool },
}

/// Resource and stream bounds enforced by the launcher and outer Job Object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ResourceLimits {
    /// Hard job memory commit ceiling in bytes.
    pub max_memory_bytes: u64,
    /// Maximum active processes inside the contained workload.
    pub max_contained_processes: u32,
    /// Monotonic wall-clock execution deadline in milliseconds.
    pub timeout_ms: u64,
    /// Maximum retained stdout bytes.
    pub max_stdout_bytes: usize,
    /// Maximum retained stderr bytes.
    pub max_stderr_bytes: usize,
}

impl ResourceLimits {
    /// Conservative bounds for a short native `--version` or status probe.
    pub const fn version_probe_defaults() -> Self {
        Self {
            max_memory_bytes: 64 * 1024 * 1024,
            max_contained_processes: 1,
            timeout_ms: 2_000,
            max_stdout_bytes: 8 * 1024,
            max_stderr_bytes: 8 * 1024,
        }
    }

    /// Default bounds for a disposable fixed helper operating on selected bytes.
    pub const fn fixed_helper_defaults() -> Self {
        Self {
            max_memory_bytes: 128 * 1024 * 1024,
            max_contained_processes: 1,
            timeout_ms: 10_000,
            max_stdout_bytes: 64 * 1024,
            max_stderr_bytes: 16 * 1024,
        }
    }
}

/// Immutable input file materialized into the task's private input directory.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SelectedInput {
    /// Single-segment destination filename inside the task input directory.
    pub logical_name: String,
    /// Trusted host source path to copy from (never hard-linked or followed across reparse points).
    pub source_path: String,
    /// Expected lowercase/uppercase 64-char hex SHA-256 digest of the approved bytes.
    pub expected_sha256: String,
    /// Expected exact byte length of the approved bytes.
    pub expected_bytes: u64,
}

/// Daemon-issued grant authorizing one isolated external execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchGrant {
    pub grant_version: u32,
    pub task_id: Uuid,
    pub purpose: LaunchPurpose,
    pub executable_path: String,
    pub executable_sha256: Option<String>,
    pub args: Vec<String>,
    pub working_directory: Option<String>,
    pub env_overrides: Vec<(String, String)>,
    pub preserve_host_localappdata: bool,
    pub inputs: Vec<SelectedInput>,
    pub readonly_paths: Vec<String>,
    pub readwrite_paths: Vec<String>,
    pub denied_paths: Vec<String>,
    pub ui: UiIsolationMode,
    pub network: NetworkIsolationPolicy,
    pub limits: ResourceLimits,
    pub preferred_backend: Option<IsolationBackend>,
}

/// Structured fail-closed denial codes returned when a launch cannot be safely isolated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DenialCode {
    NoQualifiedBackend,
    InvalidGrant,
    LoopbackOAuthRequiresPsec,
    ProxyRequiresMxc,
    UntrustedInput,
    CleanupBacklogExceeded,
    TokenVerificationFailed,
    JobVerificationFailed,
    MxcHelperUnavailable,
    MxcTelemetryNotDisabled,
    SpawnFailed,
}

/// Reason an isolated execution was denied or aborted during setup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IsolationDenial {
    pub code: DenialCode,
    pub reason: String,
}

impl IsolationDenial {
    /// Creates a new [`IsolationDenial`].
    pub fn new(code: DenialCode, reason: impl Into<String>) -> Self {
        Self {
            code,
            reason: reason.into(),
        }
    }
}

/// Final termination classification of an isolated process tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum TerminationStatus {
    Exited { code: i32 },
    TimedOut,
    LimitExceeded { reason: String },
    Cancelled,
    SetupFailed(IsolationDenial),
}

/// Post-execution cleanup and profile disposal status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum CleanupState {
    Verified,
    Quarantined { reason: String },
}

/// Durable receipt produced for every isolated execution attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionReceipt {
    pub task_id: Uuid,
    pub grant_version: u32,
    pub backend: IsolationBackend,
    pub termination: TerminationStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub stdout_truncated: bool,
    pub stderr_truncated: bool,
    pub cleanup: CleanupState,
    pub duration_ms: u64,
    pub warnings: Vec<String>,
}

/// Host capability report returned by the isolated MXC helper (`--probe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct MxcProbeReport {
    pub is_supported: bool,
    pub available_methods: Vec<String>,
    pub tier: Option<String>,
    pub needs_dacl_augmentation: Option<bool>,
    pub base_container_api_present: bool,
    pub supports_deny_paths: bool,
    pub supports_ingress_host_loopback_allow: bool,
    pub supports_identityless_loopback_proxy: bool,
    pub isolation_session_available: bool,
    pub hyperlight_available: bool,
    pub is_utc_routed: bool,
    pub required_collection_eligible: bool,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}

/// Combined host isolation capability snapshot exposed to runtime and CLI diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostIsolationCapabilities {
    pub os: String,
    pub arch: String,
    pub hardened_appcontainer_available: bool,
    pub mxc_helper_path: Option<String>,
    pub mxc_probe: Option<MxcProbeReport>,
    pub mxc_psec_qualified: bool,
}

/// Serialized request passed from `owncode-launcher` to `owncode-mxc-helper`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MxcHelperRequest {
    pub task_id: Uuid,
    pub executable_path: String,
    pub args: Vec<String>,
    pub working_directory: Option<String>,
    pub env_overrides: Vec<(String, String)>,
    pub preserve_host_localappdata: bool,
    pub readonly_paths: Vec<String>,
    pub readwrite_paths: Vec<String>,
    pub denied_paths: Vec<String>,
    pub ui: UiIsolationMode,
    pub network: NetworkIsolationPolicy,
    pub timeout_ms: u64,
    pub max_stdout_bytes: usize,
    pub max_stderr_bytes: usize,
}

/// Execution outcome reported by `owncode-mxc-helper`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum MxcHelperOutcome {
    Exited { code: i32 },
    TimedOut,
    SetupFailed(IsolationDenial),
}

/// Serialized response emitted by `owncode-mxc-helper`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MxcHelperResponse {
    pub outcome: MxcHelperOutcome,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub stdout_truncated: bool,
    pub stderr_truncated: bool,
    pub warnings: Vec<String>,
    pub duration_ms: u64,
}

impl LaunchGrant {
    /// Performs pure fail-closed validation on all grant fields before any OS resource is touched.
    pub fn validate(&self) -> Result<(), IsolationDenial> {
        if self.grant_version != GRANT_SCHEMA_VERSION {
            return Err(IsolationDenial::new(
                DenialCode::InvalidGrant,
                format!(
                    "unsupported grant_version {} (expected {GRANT_SCHEMA_VERSION})",
                    self.grant_version
                ),
            ));
        }

        if self.executable_path.trim().is_empty() || self.executable_path.contains('\0') {
            return Err(IsolationDenial::new(
                DenialCode::InvalidGrant,
                "executable_path must be non-empty and contain no NUL bytes",
            ));
        }

        if let Some(sha) = &self.executable_sha256
            && !is_valid_sha256_hex(sha)
        {
            return Err(IsolationDenial::new(
                DenialCode::InvalidGrant,
                "executable_sha256 must be 64 ASCII hexadecimal characters",
            ));
        }

        self.validate_environment_and_paths()?;
        self.validate_limits()?;
        self.validate_network_policy()?;
        self.validate_inputs()?;

        Ok(())
    }

    fn validate_environment_and_paths(&self) -> Result<(), IsolationDenial> {
        for (index, arg) in self.args.iter().enumerate() {
            if arg.contains('\0') {
                return Err(IsolationDenial::new(
                    DenialCode::InvalidGrant,
                    format!("args[{index}] must not contain NUL bytes"),
                ));
            }
        }

        if let Some(dir) = &self.working_directory
            && (dir.trim().is_empty() || dir.contains('\0'))
        {
            return Err(IsolationDenial::new(
                DenialCode::InvalidGrant,
                "working_directory must be non-empty and contain no NUL bytes",
            ));
        }

        for (index, (key, value)) in self.env_overrides.iter().enumerate() {
            if key.is_empty() || key.contains(['=', '\0']) {
                return Err(IsolationDenial::new(
                    DenialCode::InvalidGrant,
                    format!(
                        "env_overrides[{index}] key must be non-empty and contain no '=' or NUL bytes"
                    ),
                ));
            }
            if value.contains('\0') {
                return Err(IsolationDenial::new(
                    DenialCode::InvalidGrant,
                    format!("env_overrides[{index}] value must not contain NUL bytes"),
                ));
            }
        }

        for (field, paths) in [
            ("readonly_paths", &self.readonly_paths),
            ("readwrite_paths", &self.readwrite_paths),
            ("denied_paths", &self.denied_paths),
        ] {
            for (index, path) in paths.iter().enumerate() {
                if path.trim().is_empty() || path.contains('\0') {
                    return Err(IsolationDenial::new(
                        DenialCode::InvalidGrant,
                        format!("{field}[{index}] must be non-empty and contain no NUL bytes"),
                    ));
                }
            }
        }

        Ok(())
    }

    fn validate_limits(&self) -> Result<(), IsolationDenial> {
        if self.limits.max_contained_processes < 1 {
            return Err(IsolationDenial::new(
                DenialCode::InvalidGrant,
                "max_contained_processes must be at least 1",
            ));
        }

        if self.limits.timeout_ms == 0 {
            return Err(IsolationDenial::new(
                DenialCode::InvalidGrant,
                "timeout_ms must be greater than zero",
            ));
        }

        if self.limits.max_memory_bytes < MIN_MEMORY_LIMIT_BYTES {
            return Err(IsolationDenial::new(
                DenialCode::InvalidGrant,
                format!(
                    "max_memory_bytes ({}) is below minimum {MIN_MEMORY_LIMIT_BYTES}",
                    self.limits.max_memory_bytes
                ),
            ));
        }

        Ok(())
    }

    fn validate_network_policy(&self) -> Result<(), IsolationDenial> {
        match (&self.purpose, &self.network) {
            (LaunchPurpose::VersionProbe | LaunchPurpose::FixedHelper, policy)
                if *policy != NetworkIsolationPolicy::DenyAll =>
            {
                Err(IsolationDenial::new(
                    DenialCode::InvalidGrant,
                    "version probes and fixed helpers must use NetworkIsolationPolicy::DenyAll",
                ))
            }
            (purpose, NetworkIsolationPolicy::ScopedOAuthLoopback { .. })
                if *purpose != LaunchPurpose::OfficialCliOAuthLogin =>
            {
                Err(IsolationDenial::new(
                    DenialCode::InvalidGrant,
                    "ScopedOAuthLoopback is permitted only for OfficialCliOAuthLogin",
                ))
            }
            (_, NetworkIsolationPolicy::LoopbackProxy { proxy_url }) => {
                validate_loopback_proxy_url(proxy_url)
            }
            _ => Ok(()),
        }
    }

    fn validate_inputs(&self) -> Result<(), IsolationDenial> {
        let mut seen_logical_names = HashSet::with_capacity(self.inputs.len());
        for (index, input) in self.inputs.iter().enumerate() {
            validate_logical_name(&input.logical_name).map_err(|reason| {
                IsolationDenial::new(
                    DenialCode::InvalidGrant,
                    format!("inputs[{index}].logical_name invalid: {reason}"),
                )
            })?;
            if !seen_logical_names.insert(input.logical_name.to_lowercase()) {
                return Err(IsolationDenial::new(
                    DenialCode::InvalidGrant,
                    format!(
                        "inputs[{index}].logical_name '{}' duplicates another input case-insensitively",
                        input.logical_name
                    ),
                ));
            }
            if input.source_path.trim().is_empty() || input.source_path.contains('\0') {
                return Err(IsolationDenial::new(
                    DenialCode::InvalidGrant,
                    format!("inputs[{index}].source_path must be non-empty and NUL-free"),
                ));
            }
            if !is_valid_sha256_hex(&input.expected_sha256) {
                return Err(IsolationDenial::new(
                    DenialCode::InvalidGrant,
                    format!(
                        "inputs[{index}].expected_sha256 must be 64 ASCII hexadecimal characters"
                    ),
                ));
            }
        }

        Ok(())
    }
}

fn is_valid_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn validate_logical_name(name: &str) -> Result<(), &'static str> {
    if name.is_empty() {
        return Err("cannot be empty");
    }
    if name == "." || name == ".." {
        return Err("cannot be '.' or '..'");
    }
    if name.contains(['/', '\\', ':', '\0']) || name.bytes().any(|b| b < 0x20) {
        return Err("must be a single safe filename without separators or control characters");
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Err("cannot end with '.' or space");
    }
    let stem = name.split('.').next().unwrap_or(name);
    if matches!(
        stem.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    ) {
        return Err("cannot be a Windows reserved device name");
    }
    Ok(())
}

fn validate_loopback_proxy_url(proxy_url: &str) -> Result<(), IsolationDenial> {
    if proxy_url.bytes().any(|b| b.is_ascii_whitespace() || b == 0) || proxy_url.contains('@') {
        return Err(IsolationDenial::new(
            DenialCode::InvalidGrant,
            "proxy_url must not contain whitespace, credentials, or NUL bytes",
        ));
    }

    let port_str = proxy_url
        .strip_prefix("http://127.0.0.1:")
        .or_else(|| proxy_url.strip_prefix("http://[::1]:"))
        .ok_or_else(|| {
            IsolationDenial::new(
                DenialCode::InvalidGrant,
                "proxy_url must use http://127.0.0.1:<port> or http://[::1]:<port>",
            )
        })?;

    let port: u16 = port_str.parse().map_err(|_| {
        IsolationDenial::new(
            DenialCode::InvalidGrant,
            "proxy_url port must be a valid TCP port without path or query",
        )
    })?;

    if port == 0 {
        return Err(IsolationDenial::new(
            DenialCode::InvalidGrant,
            "proxy_url port must be non-zero",
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_grant() -> LaunchGrant {
        LaunchGrant {
            grant_version: GRANT_SCHEMA_VERSION,
            task_id: Uuid::new_v4(),
            purpose: LaunchPurpose::FixedHelper,
            executable_path: "C:\\Program Files\\OwnCode\\helper.exe".to_owned(),
            executable_sha256: Some("a".repeat(64)),
            args: vec!["sort".to_owned()],
            working_directory: None,
            env_overrides: Vec::new(),
            preserve_host_localappdata: false,
            inputs: vec![SelectedInput {
                logical_name: "input.txt".to_owned(),
                source_path: "C:\\repo\\input.txt".to_owned(),
                expected_sha256: "0123456789abcdef".repeat(4),
                expected_bytes: 12,
            }],
            readonly_paths: Vec::new(),
            readwrite_paths: Vec::new(),
            denied_paths: Vec::new(),
            ui: UiIsolationMode::Disabled,
            network: NetworkIsolationPolicy::DenyAll,
            limits: ResourceLimits::fixed_helper_defaults(),
            preferred_backend: None,
        }
    }

    #[test]
    fn valid_fixed_helper_grant_passes() {
        assert!(sample_grant().validate().is_ok());
    }

    #[test]
    fn rejects_unsupported_grant_version() {
        let mut grant = sample_grant();
        grant.grant_version = 99;
        let err = grant.validate().err();
        assert_eq!(err.map(|d| d.code), Some(DenialCode::InvalidGrant));
    }

    #[test]
    fn rejects_empty_or_nul_executable_path() {
        let mut grant = sample_grant();
        grant.executable_path = "   ".to_owned();
        assert_eq!(
            grant.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );

        let mut grant = sample_grant();
        grant.executable_path = "helper.exe\0bad".to_owned();
        assert_eq!(
            grant.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );
    }

    #[test]
    fn rejects_invalid_executable_sha256() {
        let mut grant = sample_grant();
        grant.executable_sha256 = Some("not-hex".to_owned());
        assert_eq!(
            grant.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );
    }

    #[test]
    fn rejects_invalid_resource_limits() {
        let mut grant = sample_grant();
        grant.limits.max_contained_processes = 0;
        assert_eq!(
            grant.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );

        let mut grant = sample_grant();
        grant.limits.timeout_ms = 0;
        assert_eq!(
            grant.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );

        let mut grant = sample_grant();
        grant.limits.max_memory_bytes = MIN_MEMORY_LIMIT_BYTES - 1;
        assert_eq!(
            grant.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );
    }

    #[test]
    fn rejects_network_on_probe_or_fixed_helper() {
        let mut grant = sample_grant();
        grant.purpose = LaunchPurpose::VersionProbe;
        grant.network = NetworkIsolationPolicy::LoopbackProxy {
            proxy_url: "http://127.0.0.1:8080".to_owned(),
        };
        assert_eq!(
            grant.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );
    }

    #[test]
    fn rejects_scoped_oauth_for_non_login_purpose() {
        let mut grant = sample_grant();
        grant.purpose = LaunchPurpose::OfficialCliTask;
        grant.network = NetworkIsolationPolicy::ScopedOAuthLoopback { allow_egress: true };
        assert_eq!(
            grant.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );

        grant.purpose = LaunchPurpose::OfficialCliOAuthLogin;
        assert!(grant.validate().is_ok());
    }

    #[test]
    fn validates_loopback_proxy_url_strictly() {
        let mut grant = sample_grant();
        grant.purpose = LaunchPurpose::OfficialCliTask;

        for bad in [
            "https://127.0.0.1:8080",
            "http://example.com:8080",
            "http://127.0.0.1:0",
            "http://127.0.0.1:8080/path",
            "http://user@127.0.0.1:8080",
            "http://127.0.0.1:8080 ",
        ] {
            grant.network = NetworkIsolationPolicy::LoopbackProxy {
                proxy_url: bad.to_owned(),
            };
            assert_eq!(
                grant.validate().err().map(|d| d.code),
                Some(DenialCode::InvalidGrant),
                "expected rejection for {bad}"
            );
        }

        for good in ["http://127.0.0.1:8080", "http://[::1]:9443"] {
            grant.network = NetworkIsolationPolicy::LoopbackProxy {
                proxy_url: good.to_owned(),
            };
            assert!(grant.validate().is_ok(), "expected pass for {good}");
        }
    }

    #[test]
    fn rejects_unsafe_input_logical_names_and_digests() {
        for bad_name in ["", ".", "..", "a/b.txt", "a\\b.txt", "C:file.txt", "..\\x"] {
            let mut grant = sample_grant();
            grant.inputs[0].logical_name = bad_name.to_owned();
            assert_eq!(
                grant.validate().err().map(|d| d.code),
                Some(DenialCode::InvalidGrant),
                "expected rejection for logical_name={bad_name:?}"
            );
        }

        let mut grant = sample_grant();
        grant.inputs[0].expected_sha256 = "abcd".to_owned();
        assert_eq!(
            grant.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );
    }

    #[test]
    fn rejects_nul_bytes_and_empty_paths_while_allowing_empty_args_and_env_values() {
        let mut grant = sample_grant();
        grant.args.push(String::new());
        grant
            .env_overrides
            .push(("EMPTY_VAL".to_owned(), String::new()));
        assert!(grant.validate().is_ok());

        let mut bad = sample_grant();
        bad.args.push("bad\0arg".to_owned());
        assert_eq!(
            bad.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );

        let mut bad = sample_grant();
        bad.working_directory = Some("C:\\work\0dir".to_owned());
        assert_eq!(
            bad.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );

        let mut bad = sample_grant();
        bad.working_directory = Some("   ".to_owned());
        assert_eq!(
            bad.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );

        for field_idx in 0..3 {
            let mut bad = sample_grant();
            let list = match field_idx {
                0 => &mut bad.readonly_paths,
                1 => &mut bad.readwrite_paths,
                _ => &mut bad.denied_paths,
            };
            list.push("C:\\path\0bad".to_owned());
            assert_eq!(
                bad.validate().err().map(|d| d.code),
                Some(DenialCode::InvalidGrant)
            );

            let mut blank = sample_grant();
            let list = match field_idx {
                0 => &mut blank.readonly_paths,
                1 => &mut blank.readwrite_paths,
                _ => &mut blank.denied_paths,
            };
            list.push("  ".to_owned());
            assert_eq!(
                blank.validate().err().map(|d| d.code),
                Some(DenialCode::InvalidGrant)
            );
        }

        for (k, v) in [
            ("", "VAL"),
            ("BAD=KEY", "VAL"),
            ("BAD\0KEY", "VAL"),
            ("GOOD_KEY", "BAD\0VAL"),
        ] {
            let mut bad = sample_grant();
            bad.env_overrides.push((k.to_owned(), v.to_owned()));
            assert_eq!(
                bad.validate().err().map(|d| d.code),
                Some(DenialCode::InvalidGrant),
                "expected rejection for env ({k:?}, {v:?})"
            );
        }
    }

    #[test]
    fn validates_logical_names_for_reserved_devices_dots_and_case_duplicates() {
        let mut ok_dots = sample_grant();
        ok_dots.inputs[0].logical_name = "foo..bar.txt".to_owned();
        assert!(ok_dots.validate().is_ok());

        for bad_name in [
            "CON",
            "con.txt",
            "NUL",
            "nul.json",
            "PRN",
            "AUX",
            "COM1",
            "com9.log",
            "LPT1",
            "LPT9",
            "foo.",
            "foo ",
            "bad\x07name.txt",
        ] {
            let mut bad = sample_grant();
            bad.inputs[0].logical_name = bad_name.to_owned();
            assert_eq!(
                bad.validate().err().map(|d| d.code),
                Some(DenialCode::InvalidGrant),
                "expected rejection for logical_name={bad_name:?}"
            );
        }

        let mut dup = sample_grant();
        dup.inputs[0].logical_name = "dup.txt".to_owned();
        dup.inputs.push(SelectedInput {
            logical_name: "DUP.TXT".to_owned(),
            source_path: "C:\\repo\\dup.txt".to_owned(),
            expected_sha256: "0123456789abcdef".repeat(4),
            expected_bytes: 12,
        });
        assert_eq!(
            dup.validate().err().map(|d| d.code),
            Some(DenialCode::InvalidGrant)
        );
    }
}
