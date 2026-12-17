# AGENTS.md — OwnCode (Ownware)

Engineering guide and single source of truth for contributors and automated tools working in this repository.

## Mission & Identity
* **Organization:** Ownware (`https://github.com/ownware-dev`)
* **Product / CLI / App ID:** OwnCode / `owncode` / `dev.ownware.owncode`
* **License:** Dual `MIT OR Apache-2.0`
* **Core Promise:** A fast, lightweight, transparent control plane for coding agents where **Windows, Linux, and macOS are equal first-class citizens** (phased rollout: Windows x64 is the first certified target in `v0.1` per [ADR-0004](docs/adr/0004-os-native-ui-parity.md); Linux and macOS stay architecture-ready until verified on physical hardware). Native OS visual language everywhere — **never** force macOS Liquid Glass onto Windows or Linux.
* **Target Hardware Baseline:** Must feel snappy and build cleanly on modest hardware (4C/8T CPU without AVX2, 16 GB RAM). Target idle desktop RAM: `< 90 MB`.

## Repository Map
* `crates/owncode-core` — Pure domain types, `AgentEvent`, policies, errors (zero I/O, zero `unsafe`).
* `crates/owncode-protocol` — Versioned IPC contract + `ts-rs` bindings exported to `apps/desktop/src/lib/generated/`.
* `crates/owncode-providers` — Direct HTTP/SSE adapters (`api/`) and official CLI/ACP thin-client adapters (`cli/`).
* `crates/owncode-storage` — SQLite WAL, OS keyring (`dev.ownware.owncode`), settings, and backup export/import.
* `crates/owncode-git` — Git CLI wrapper (no `libgit2`), worktrees, invisible checkpoints (`refs/owncode/checkpoints/*`), GitHub API.
* `crates/owncode-voice` — Audio capture, DSP, universal cloud STT (presets + custom HTTP/JSONPath), opt-in local STT sidecar bridge (with AVX2 detection).
* `crates/owncode-launcher` — OS-isolated process launcher (`HardenedAppContainer` + Win32 Nested Job Objects, MXC bridge, ledger & quarantine).
* `crates/owncode-mxc` — Standalone Windows MXC helper crate (`owncode-mxc-helper.exe`, built separately with `MXC_TELEMETRY_COMPONENT_PATH=""`).
* `crates/owncode-runtime` — Tokio orchestrator, Win32 Job Objects / Unix process groups, scheduler, hooks, PTY, MCP.
* `crates/owncode-daemon` — Local background daemon binary (`owncode-daemon`).
* `crates/owncode-cli` — Public CLI binary (`owncode`).
* `apps/desktop` — Tauri v2 shell (`src-tauri/`) + React 19 / TypeScript / Tailwind CSS v4 / Biome / i18n (`src/`).
* `docs/adr/` — Architecture Decision Records.
* `scripts/` — Local background build runner, commit-message policy check, and hidden-desktop UI capture harness.

## Common Commands
* `just check` — Fast `cargo check` for core workspace crates.
* `just check-all` — Full `cargo check --workspace` including Tauri desktop shell.
* `just clippy` — Strict Clippy (`-D warnings`).
* `just test-rs` — Run Rust workspace unit tests.
* `just bg-test` — Run tests via `cargo-nextest` at `BELOW_NORMAL` priority (`jobs=4`).
* `just types` — Regenerate TypeScript IPC types from `owncode-protocol`.
* `just web-check` — Biome lint/format check, `tsc --noEmit`, and Vite production build.
* `just security` — `cargo deny check` and `cargo audit`.
* `just verify` — Full local verification suite.
* Planning: see `ROADMAP.md` and `docs/agent-playbook.md`.

## Non-Negotiable Rules
1. **100% English in the repo:** All code, identifiers, comments, commits (Conventional Commits), PRs, issues, ADRs, and docs must be in crisp technical English. Zero AI attribution trailers or generation credits in commits or PRs.
2. **Rust safety:** Never add `unwrap()` or `expect()` in library crates. Never add `unsafe` outside dedicated OS FFI modules with a `// SAFETY:` comment. Keep `owncode-core` pure.
3. **No heavy C/C++ deps in the main build:** Prefer `rustls` over OpenSSL and the system `git` binary over `libgit2`. Keep local STT inference isolated in an optional sidecar crate.
4. **No OAuth scraping or ToS bypass:** Never read `~/.claude/.credentials.json` or any other CLI's internal OAuth tokens. Official CLIs are transparent thin clients; automated loops and automatic cross-model replay are strictly for direct official API keys.
5. **No hidden prompts or telemetry:** Never silently inject hidden system prompts into official CLIs or send telemetry.
6. **Pin GitHub Actions by 40-char commit SHA** and declare minimal `permissions`.
7. **Update i18n & generated types:** Never hardcode user-facing UI strings (use `en.json` + `pt-BR.json`). Never hand-edit `apps/desktop/src/lib/generated/`.

## Explicit Non-Goals
* Not a full IDE (no LSP, debugger, or inline tab autocomplete).
* Not a hosted SaaS or token reseller.
* No mobile app before `v1.0.0`.
* No complex JS/Wasm plugin runtime before the core is stable (prefer declarative JSON/TOML/Markdown extensions and MCP).
* No real-time multiplayer / CRDT editing.
