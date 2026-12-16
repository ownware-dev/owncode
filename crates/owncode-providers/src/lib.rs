//! Direct HTTP/SSE API adapters (`api`) and official CLI/ACP thin-client adapters (`cli`).

pub mod api;
pub mod cli;

use owncode_core::{ExecutionMode, ProviderId};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Static metadata describing what a provider adapter supports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct ProviderCapabilities {
    pub id: ProviderId,
    pub display_name: &'static str,
    pub mode: ExecutionMode,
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
            display_name: "Anthropic (API)",
            mode: ExecutionMode::ApiDirect,
            supports_streaming: true,
            supports_prompt_caching: true,
            supports_native_audio: false,
            supports_automation: true,
        },
        ProviderCapabilities {
            id: ProviderId::Google,
            display_name: "Google Gemini (API)",
            mode: ExecutionMode::ApiDirect,
            supports_streaming: true,
            supports_prompt_caching: true,
            supports_native_audio: true,
            supports_automation: true,
        },
        ProviderCapabilities {
            id: ProviderId::OpenAiCompatible,
            display_name: "OpenAI-Compatible (OpenAI, Grok, OpenRouter, Ollama, Custom)",
            mode: ExecutionMode::ApiDirect,
            supports_streaming: true,
            supports_prompt_caching: true,
            supports_native_audio: false,
            supports_automation: true,
        },
        ProviderCapabilities {
            id: ProviderId::Acp,
            display_name: "Official CLI / ACP (Thin Client)",
            mode: ExecutionMode::OfficialCli,
            supports_streaming: true,
            supports_prompt_caching: false,
            supports_native_audio: false,
            supports_automation: false,
        },
    ]
}
