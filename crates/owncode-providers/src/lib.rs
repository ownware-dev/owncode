//! Direct HTTP/SSE API adapters (`api`) and official CLI/ACP thin-client adapters (`cli`).

pub mod api;
pub mod cli;

use owncode_core::{ExecutionMode, ProviderId};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Implementation readiness of a connector in the built-in catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectorStatus {
    Implemented,
    Planned,
}

/// Static metadata describing what a provider adapter supports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct ProviderCapabilities {
    pub id: ProviderId,
    pub display_name: &'static str,
    pub mode: ExecutionMode,
    pub status: ConnectorStatus,
    pub supports_streaming: bool,
    pub supports_prompt_caching: bool,
    pub supports_native_audio: bool,
    pub supports_automation: bool,
}

/// Errors produced by provider adapters.
#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("provider is not yet implemented: {name}")]
    NotImplemented { name: String },
    #[error("provider authentication is missing for {provider}")]
    MissingCredentials { provider: String },
}

/// Returns the catalog of planned built-in provider connectors.
pub fn builtin_catalog() -> Vec<ProviderCapabilities> {
    vec![
        ProviderCapabilities {
            id: ProviderId::Anthropic,
            display_name: "Anthropic (Official API)",
            mode: ExecutionMode::ApiDirect,
            status: ConnectorStatus::Planned,
            supports_streaming: true,
            supports_prompt_caching: true,
            supports_native_audio: false,
            supports_automation: true,
        },
        ProviderCapabilities {
            id: ProviderId::Google,
            display_name: "Google Gemini (Official API)",
            mode: ExecutionMode::ApiDirect,
            status: ConnectorStatus::Planned,
            supports_streaming: true,
            supports_prompt_caching: true,
            supports_native_audio: true,
            supports_automation: true,
        },
        ProviderCapabilities {
            id: ProviderId::OpenAiCompatible,
            display_name: "OpenAI (Official API)",
            mode: ExecutionMode::ApiDirect,
            status: ConnectorStatus::Planned,
            supports_streaming: true,
            supports_prompt_caching: true,
            supports_native_audio: false,
            supports_automation: true,
        },
        ProviderCapabilities {
            id: ProviderId::OpenAiCompatible,
            display_name: "OpenAI-Compatible (OpenRouter, Grok, Ollama, Custom)",
            mode: ExecutionMode::ApiDirect,
            status: ConnectorStatus::Planned,
            supports_streaming: true,
            supports_prompt_caching: false,
            supports_native_audio: false,
            supports_automation: false,
        },
        ProviderCapabilities {
            id: ProviderId::Acp,
            display_name: "Official CLI / ACP (Thin Client)",
            mode: ExecutionMode::OfficialCli,
            status: ConnectorStatus::Planned,
            supports_streaming: true,
            supports_prompt_caching: false,
            supports_native_audio: false,
            supports_automation: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_cli_connectors_never_allow_automation() {
        for cap in builtin_catalog() {
            if cap.mode == ExecutionMode::OfficialCli {
                assert!(!cap.supports_automation);
            }
        }
    }

    #[test]
    fn generic_custom_and_ollama_connectors_disallow_automation() {
        for cap in builtin_catalog() {
            if cap.display_name.contains("Ollama") || cap.display_name.contains("Custom") {
                assert!(!cap.supports_automation);
            }
        }
    }

    #[test]
    fn m0_catalog_entries_report_planned_status() {
        for cap in builtin_catalog() {
            assert_eq!(cap.status, ConnectorStatus::Planned);
        }
    }
}
