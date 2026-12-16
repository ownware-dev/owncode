//! Versioned IPC protocol shared between `owncode-daemon`, `owncode-cli`, and `owncode-desktop`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Increment on any backwards-incompatible IPC change.
pub const PROTOCOL_VERSION: u32 = 1;

/// Initial handshake sent by a client immediately after connecting to the daemon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/desktop/src/lib/generated/")]
pub struct Handshake {
    pub protocol_version: u32,
    pub client_name: String,
    pub client_version: String,
}

/// Health snapshot returned by the daemon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/desktop/src/lib/generated/")]
pub struct HealthStatus {
    pub version: String,
    pub protocol_version: u32,
    pub active_runs: u32,
}

/// Top-level IPC request envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "method", content = "params", rename_all = "snake_case")]
#[ts(export, export_to = "../../../apps/desktop/src/lib/generated/")]
pub enum RpcRequest {
    Handshake(Handshake),
    Health,
}

/// Top-level IPC response envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
#[ts(export, export_to = "../../../apps/desktop/src/lib/generated/")]
pub enum RpcResponse {
    Ok(HealthStatus),
    Error { code: String, message: String },
}
