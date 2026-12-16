# OwnCode

> **Own your code, your models, and your machine.**
> Built by **Ownware** — *software you actually own.*

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Status: Early Alpha](https://img.shields.io/badge/status-early%20alpha-orange.svg)](#roadmap)
[![CI](https://github.com/ownware-dev/owncode/actions/workflows/ci.yml/badge.svg)](https://github.com/ownware-dev/owncode/actions/workflows/ci.yml)

**OwnCode** is an open-source, lightweight, multi-provider desktop and CLI control plane for AI coding agents — powered by a **Rust daemon** and a **Tauri v2** interface.

Most modern AI coding apps are built **macOS-first** on Electron: heavy on RAM, clunky on Windows, missing or broken on Linux, and forced into mismatched macOS visual styles. OwnCode is built for **everyone, on every machine** — including modest 16 GB RAM PCs.

> **Early Development Notice:** OwnCode is currently at the `M0` foundation milestone. The workspace, protocol, CLI skeleton, and desktop shell compile and pass CI; end-to-end provider adapters, voice, and GitHub workflows are tracked in the [roadmap](#roadmap).

---

## Why OwnCode?

1. **Windows, Linux, and macOS as equal first-class citizens:** Native window chrome and visual conventions per OS (Fluent 2 / Snap Layouts on Windows 10/11, Adwaita CSD or native SSD on Linux, Overlay traffic lights on macOS) — never forcing macOS Liquid Glass onto Windows or Linux.
2. **Ultra-lightweight on real hardware:** Native Rust daemon + Tauri v2 (~60–90 MB idle RAM target, 4x–6x lower than Electron). Local speech-to-text runs in an optional sidecar that unloads from RAM when idle; the embedded terminal loads strictly on demand.
3. **Zero hidden system prompts:** Transparent by default. Official CLI agents run as clean, unmodified thin clients; direct API sessions let you inspect and toggle every system block sent to the model.
4. **Dual-engine architecture (API + Official CLIs via ACP):** Native **Anthropic**, **Google Gemini**, and **OpenAI-compatible** (OpenAI, xAI/Grok, OpenRouter, DeepSeek, Groq, Ollama, custom) adapters with prompt caching and an in-process Rust tool engine — alongside official CLIs (**ACP** for Gemini CLI / Antigravity `agy acp`, plus Claude Code and Codex CLI).
5. **Strict ToS & account safety:** OwnCode **never** extracts, proxies, or spoofs internal consumer OAuth tokens from third-party CLIs. Autonomous loops, background schedules, and automated cross-model replay run strictly on direct official API keys.
6. **Universal voice input (opt-in local + any cloud API):** Use Groq, OpenAI, ElevenLabs, Deepgram, Gemini, any OpenAI-compatible endpoint, or a custom HTTP/JSONPath connector — plus direct audio passthrough and optional downloadable local Whisper/Parakeet models with CPU feature checks (safe on non-AVX2 CPUs).
7. **Complete shipping loop:** On-demand Git worktrees, automatic invisible checkpoints (1-click undo without polluting `git stash`), inline diff comments, GitHub PR/Issue/CI checks, a built-in Draft Release Manager, and Ed25519-signed auto-updates.

---

## Architecture

```text
Desktop UI (Tauri v2 + React/TS/Tailwind) ──┐
                                            ├──► Local IPC (Named Pipe / Unix Socket + Token)
Public CLI (`owncode`) ─────────────────────┘                    │
                                                                 ▼
                                                  owncode-daemon (100% Rust / Tokio)
                                            ┌────────┬────────┬────────┬────────┬───────┐
                                            │  core  │storage │  git   │ voice  │runtime│
                                            └────────┴────────┴────────┴────────┴───────┘
                                              │  │                        │ (opt-in)
                                    Direct APIs  ACP / Official CLIs   stt-local sidecar
```

| Crate / App | Responsibility |
| :--- | :--- |
| `crates/owncode-core` | Pure domain model, `AgentEvent`, policies, and error types (zero I/O, zero `unsafe`). |
| `crates/owncode-protocol` | Versioned IPC contract (`PROTOCOL_VERSION`) with generated TypeScript bindings (`ts-rs`). |
| `crates/owncode-providers` | Direct HTTP/SSE adapters (`api/`) and official CLI/ACP thin-client adapters (`cli/`). |
| `crates/owncode-storage` | Local persistence (SQLite WAL), OS keyring secrets, settings hierarchy, and backups. |
| `crates/owncode-git` | Git status, diffs, worktrees, invisible checkpoints, and GitHub integration. |
| `crates/owncode-voice` | Audio capture, DSP preprocessing, universal cloud STT, and opt-in local sidecar bridge. |
| `crates/owncode-runtime` | Tokio session orchestrator, process-tree cleanup, scheduler, hooks, PTY, and MCP. |
| `crates/owncode-daemon` | Background daemon binary (`owncode-daemon`). |
| `crates/owncode-cli` | First-class public CLI (`owncode`). |
| `apps/desktop` | Tauri v2 desktop application (React, TypeScript, Tailwind CSS, Biome, i18n `en` / `pt-BR`). |

---

## Prerequisites & Quickstart

* **Rust** (stable, `>= 1.88`) — automatically configured via `rust-toolchain.toml`
* **Node.js** (`>= 22`) and **pnpm** (`12.x`)
* **Platform dependencies for Tauri v2:**
  * Windows: MSVC Build Tools + WebView2 (preinstalled on Windows 11)
  * macOS: Xcode Command Line Tools
  * Linux: `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `build-essential`
* Optional: [`just`](https://github.com/casey/just), `cargo-deny`, `cargo-audit`, `sccache`

```bash
git clone https://github.com/ownware-dev/owncode.git
cd owncode

pnpm install
cargo run -p owncode-cli -- doctor
just verify
```

---

## Roadmap

* **`v0.1.0`** — Core daemon (IPC), SQLite WAL + OS keyring, Anthropic/Gemini/OpenAI-compatible APIs (with minimal agent loop), ACP + Claude Code/Codex CLI thin clients, Git worktrees & checkpoints, CLI, and initial Tauri v2 desktop shell (OS-native chrome, diffs, themes, i18n `en` + `pt-BR`, mid-thread model handoff).
* **`v0.2.0`** — Universal voice input (batch Push-to-Talk/Toggle, cloud presets, custom HTTP/JSONPath, fallback chain, Send as Audio, opt-in local STT sidecar with auto-unload and AVX2 detection).
* **`v0.3.0`** — GitHub integration (Issues, Commit/Push/PR, CI checks, inline diff comments), Draft Release Manager, and Ed25519-signed auto-updates (`stable` / `beta`).
* **`v0.4.0`** — Scheduled automations (with quadruple safety guards), hooks/test gating, MCP & Skills panel, `@model` routing & subagents, and on-demand embedded terminal.
* **`v1.0.0`** — Frozen IPC/CLI/config compatibility, budget tracking, full benchmark regression suite, and security audit.

---

## Contributing & Security

* Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.
* All code, commits, issues, and documentation are written in **technical English** (the desktop UI supports i18n starting with `en` and `pt-BR`).
* Please report security issues responsibly as described in [SECURITY.md](SECURITY.md).
* Participation is governed by our [Code of Conduct](CODE_OF_CONDUCT.md).

## License

Dual-licensed under either of:

* **MIT License** ([LICENSE-MIT](LICENSE-MIT))
* **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
