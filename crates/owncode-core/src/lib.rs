//! Pure domain model for OwnCode.
//!
//! This crate intentionally contains no network, filesystem, database, or
//! subprocess I/O so that all domain contracts remain fast and deterministic to test.

pub mod isolation;

pub use isolation::{
    CleanupState, DenialCode, ExecutionReceipt, GRANT_SCHEMA_VERSION, HostIsolationCapabilities,
    IsolationBackend, IsolationDenial, LaunchGrant, LaunchPurpose, MIN_MEMORY_LIMIT_BYTES,
    MxcHelperOutcome, MxcHelperRequest, MxcHelperResponse, MxcProbeReport, NetworkIsolationPolicy,
    ResourceLimits, SelectedInput, TerminationStatus, UiIsolationMode,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Stable application identifier used for OS keyring services and app directories.
pub const APP_IDENTIFIER: &str = "dev.ownware.owncode";

/// Unique identifier for an execution run within a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RunId(pub Uuid);

impl RunId {
    /// Generates a new random `RunId`.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for RunId {
    fn default() -> Self {
        Self::new()
    }
}

/// Supported model/agent providers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderId {
    Anthropic,
    Google,
    /// Covers OpenAI, xAI/Grok, OpenRouter, DeepSeek, Groq, Ollama, and custom endpoints.
    OpenAiCompatible,
    /// Generic Agent Client Protocol (ACP) adapter.
    Acp,
}

/// Execution mode enforcing the boundary between direct APIs and official CLIs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    /// Direct HTTP/SSE request authenticated with a user-supplied official API key.
    ApiDirect,
    /// Transparent thin-client bridge to an unmodified official CLI binary.
    OfficialCli,
}

/// Permission boundary for actions inside a session workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionPolicy {
    /// Default fail-safe mode for every new session.
    #[default]
    ReadOnly,
    /// Requests interactive user approval before mutating files or running commands.
    AskOnWrite,
    /// Allows file edits within the active workspace without per-edit prompts.
    AutoEdit,
}

/// Output stream identifier for raw diagnostic logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogStream {
    Stdout,
    Stderr,
}

/// Reason a run terminated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    Completed,
    Cancelled,
    TurnLimitReached,
    BudgetLimitReached,
    Failed,
}

/// Unified event stream emitted by all providers (API and CLI alike).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AgentEvent {
    RunStarted {
        run_id: RunId,
        provider: ProviderId,
        mode: ExecutionMode,
        model: String,
    },
    TextDelta {
        delta: String,
    },
    ThinkingDelta {
        delta: String,
    },
    ToolCallStarted {
        call_id: String,
        name: String,
        input_summary: String,
    },
    ToolCallOutput {
        call_id: String,
        output: String,
        is_error: bool,
    },
    ToolCallFinished {
        call_id: String,
        success: bool,
    },
    PermissionRequested {
        request_id: String,
        tool_name: String,
        detail: String,
    },
    UsageUpdated {
        input_tokens: u64,
        output_tokens: u64,
        cached_input_tokens: u64,
        estimated_cost_usd: Option<f64>,
    },
    RawLog {
        stream: LogStream,
        line: String,
    },
    Error {
        code: String,
        message: String,
        recoverable: bool,
    },
    RunFinished {
        stop_reason: StopReason,
    },
}

/// Core domain errors.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("operation requires direct API mode to comply with provider terms of service")]
    DirectApiRequired,
    #[error("workspace is not trusted for elevated action: {action}")]
    UntrustedWorkspace { action: String },
    #[error("invalid policy transition: {reason}")]
    InvalidPolicy { reason: String },
}

/// Validates that an automated or unattended operation uses `ExecutionMode::ApiDirect`.
pub fn ensure_automation_allowed(mode: ExecutionMode) -> Result<(), CoreError> {
    match mode {
        ExecutionMode::ApiDirect => Ok(()),
        ExecutionMode::OfficialCli => Err(CoreError::DirectApiRequired),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_permission_policy_is_read_only() {
        assert_eq!(PermissionPolicy::default(), PermissionPolicy::ReadOnly);
    }

    #[test]
    fn automation_requires_direct_api_mode() {
        assert!(ensure_automation_allowed(ExecutionMode::ApiDirect).is_ok());
        assert!(matches!(
            ensure_automation_allowed(ExecutionMode::OfficialCli),
            Err(CoreError::DirectApiRequired)
        ));
    }
}
