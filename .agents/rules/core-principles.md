---
trigger: always_on
---

# OwnCode Core Principles

* Follow `AGENTS.md` at the repository root.
* Write all repository files, code, comments, commits (Conventional Commits), and docs in concise technical English.
* On Windows, prefer `fastsh` MCP (`run` / `run_batch`) over spawning raw PowerShell commands, and keep edits small, modular, and verified with the relevant checks (`cargo check`, `cargo clippy`, `cargo test`, `pnpm lint`, `pnpm typecheck`).
* Never commit secrets, API keys, `.env` files, or private signing keys.
* Never introduce macOS-only visual assumptions (such as Liquid Glass) into Windows or Linux UI layers.
* Never scrape, extract, or spoof consumer OAuth credentials from third-party CLIs.
