# OwnCode

> **Own your code, your models, and your machine.**
> Built by **Ownware** — *software you actually own.*

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Status: Early Alpha](https://img.shields.io/badge/status-early%20alpha-orange.svg)](#roadmap)
[![CI](https://github.com/ownware-dev/owncode/actions/workflows/ci.yml/badge.svg)](https://github.com/ownware-dev/owncode/actions/workflows/ci.yml)

**OwnCode** is an open-source, lightweight, multi-provider desktop and CLI control plane for AI coding agents — powered by a **Rust daemon** and a **Tauri v2** interface.

Most modern AI coding apps are built **macOS-first** on Electron: heavy on RAM, clunky on Windows, missing or broken on Linux, and forced into mismatched macOS visual styles. OwnCode is built for **everyone, on every machine** — including modest 16 GB RAM PCs.

> **Early development.** The M0 shell includes a disposable offline example. Providers, project access, durable drafts and updates are planned. See the [Master Plan](docs/owncode-master-plan.md) and [Design System](docs/design-system.md) for current architecture and release gates.

---

## Why OwnCode?

1. **OS-native experience, starting Windows-first in v0.1:** Windows x64 (Windows 10/11) is our first officially certified target in `v0.1` ([ADR-0004](docs/adr/0004-os-native-ui-parity.md)), while Linux and macOS stay cleanly engineered cross-platform so they can be promoted to equal certified status once verified on physical hardware — never forcing macOS Liquid Glass onto Windows or Linux. See the [Design System](docs/design-system.md).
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

### Try a sample

Run `pnpm dev:web`, open the local URL printed by Vite and choose **Try a sample**.
For a desktop window, run `cargo run -p owncode-desktop` in a second terminal while Vite is running.
Review the recorded response, collapse the diff, use or remove the suggestion, edit the draft and reset it.
The example never contacts a model or opens a repository. Closing it discards the draft.

Experimental renderer trials and verification datasets live in the separate `ownware-dev/owncode-labs` repository so their tooling and native dependencies stay outside normal product builds. See the [Master Plan](docs/owncode-master-plan.md#next-study) for the proposed offline draft and recovery workflow.

---

## Roadmap

* **`v0.1.0`** — Windows x64 first: core daemon (authenticated IPC), SQLite WAL + OS keyring, initial Codex CLI + OpenAI direct API path with offline sample, private draft review/undo and safe apply-with-backup or export, CLI, and Tauri v2 desktop shell (WCAG contrast, `en` + `pt-BR`, single-instance, `Monolith Editorial` experimental tokens).
* **`v0.2.0`** — Additional direct APIs (Anthropic, Gemini, OpenAI-compatible), ACP (`gemini --acp`, `agy acp`), Claude Code, Ollama, portable task handoffs, and opt-in update checks.
* **`v0.3.0`** — Git worktrees, invisible checkpoints (`refs/owncode/checkpoints/*`), GitHub integration (Issues, Commit/Push/PR, CI checks, inline diff comments), and Draft Release Manager.
* **`v0.4.0`** — Universal voice input (Push-to-Talk/Toggle, cloud presets, custom HTTP/JSONPath, opt-in local STT sidecar with AVX2 detection) and lazy-loaded embedded terminal.
* **`v0.5.0–v0.8.0`** — Multi-provider comparison & cost tracking, supervised automations (quadruple safety guards), declarative workflows/MCP, and large-repo scaling.
* **`v1.0.0`** — Frozen IPC/CLI/config compatibility, multi-OS certification (Windows, Linux, macOS), full security audit, and benchmark regression suite.

---

## Contributing, Governance & Security

* Read [CONTRIBUTING.md](CONTRIBUTING.md) and [GOVERNANCE.md](GOVERNANCE.md) before opening a pull request (commits require a DCO `Signed-off-by` trailer).
* For questions, bug reports, or support channels, see [SUPPORT.md](SUPPORT.md).
* Release versioning, isolated channels, and changelog history are defined in [docs/versioning-and-releases.md](docs/versioning-and-releases.md) and [CHANGELOG.md](CHANGELOG.md).
* All code, commits, issues, and documentation are written in **technical English** (the desktop UI supports i18n starting with `en` and `pt-BR`).
* Please report security issues privately as described in [SECURITY.md](SECURITY.md).
* Participation is governed by our [Code of Conduct](CODE_OF_CONDUCT.md).

## License

Dual-licensed under either of:

* **MIT License** ([LICENSE-MIT](LICENSE-MIT))
* **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))

at your option (see [NOTICE](NOTICE)).
