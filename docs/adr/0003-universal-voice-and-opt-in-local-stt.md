# ADR-0003: Universal Voice Pipeline and Opt-In Local STT Sidecar

* **Date:** 2026-12-15
* **Status:** Accepted

## Context
Voice dictation speeds up prompting significantly, especially for non-English/bilingual developers, yet competing tools either lack native cloud STT configuration or lock users into a few presets. Bundling local speech-to-text runtimes (`whisper.cpp`, ONNX Runtime) directly into the main binary inflates build times, adds C++ toolchains, bloats installer size, consumes 500 MB–3 GB of RAM, and crashes on older CPUs lacking AVX2 instructions.

## Decision
1. Decouple audio capture (`cpal`) and lightweight DSP (16 kHz mono resample, silence trim) from transcription backends via a unified `VoiceEngine` interface.
2. Support three transcription paths:
   * **Any Cloud STT API:** built-in presets (Groq, OpenAI, ElevenLabs, Deepgram, Gemini), generic OpenAI-compatible (`/v1/audio/transcriptions`), and a user-defined **custom HTTP connector** (headers referencing keyring secrets, body encoding, JSONPath response extraction) with ordered failover chains.
   * **Send as Audio:** compressed audio passthrough (optional 1.25x speedup) for multimodal models supporting native audio.
   * **Opt-in Local STT Sidecar:** zero bytes in the base installer; downloaded only when requested, verified via SHA-256, checked against `is_x86_feature_detected!("avx2")` before selecting binaries, isolated in a separate process, and automatically unloaded from RAM after inactivity.
3. Ship batch mode (Push-to-Talk / Toggle with draft review before sending) first; defer live WebSocket streaming and TTS output to a later release.

## Consequences
* **Positive:** Main binary stays tiny and compiles quickly without C++/ONNX; works with literally any STT provider; safe on non-AVX2 CPUs; zero idle RAM penalty when voice is unused.
* **Negative:** Requires managing sidecar download/versioning and OS microphone permissions.

## Alternatives Considered
* **Linking `whisper-rs` directly into `owncode-daemon`:** Rejected due to heavy C++ compilation, binary bloat, and risk of AVX2 crashes or retained RAM.
