//! Universal speech-to-text (STT) pipeline and opt-in local sidecar contracts.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Supported transcription execution backends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SttBackend {
    /// Built-in cloud preset (Groq, OpenAI, ElevenLabs, Deepgram, Gemini).
    CloudPreset { preset: String, model: String },
    /// Any OpenAI-compatible `/v1/audio/transcriptions` endpoint.
    OpenAiCompatible { base_url: String, model: String },
    /// Arbitrary REST API configured with headers, encoding, and JSONPath extraction.
    CustomHttp { url: String, json_path: String },
    /// Bypass transcription and send compressed audio directly to a multimodal LLM.
    SendAsAudio { speed_x100: u16 },
    /// Opt-in downloadable local model running in an isolated sidecar process.
    LocalSidecar {
        model_id: String,
        idle_unload_secs: u64,
    },
}

/// Voice pipeline errors.
#[derive(Debug, Error)]
pub enum VoiceError {
    #[error("local STT sidecar is not installed")]
    SidecarNotInstalled,
    #[error("voice capture failed: {reason}")]
    CaptureFailed { reason: String },
}

/// Returns whether the current CPU supports AVX2 instructions.
///
/// Used before downloading prebuilt local STT sidecar binaries so older CPUs
/// (such as Intel Ivy Bridge) receive compatible builds instead of crashing
/// with `STATUS_ILLEGAL_INSTRUCTION`.
pub fn cpu_supports_avx2() -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        std::arch::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        false
    }
}
