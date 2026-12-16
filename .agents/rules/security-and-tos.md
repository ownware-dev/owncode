---
trigger: model_decision
description: Apply when working on authentication, API keys, CLI adapters, ACP, IPC, automations, GitHub integration, auto-updates, or GitHub Actions workflows.
---

# Security & Provider ToS Guidelines

* Store API keys and GitHub tokens strictly in the OS keyring (`service = "dev.ownware.owncode"`). Never persist secrets in SQLite, JSON/TOML, or logs.
* Redact credential patterns (`sk-`, `AIza`, `ghp_`, `gho_`, `AKIA`, `Bearer `, `PRIVATE KEY`) in tracing output and crash dumps.
* Enforce pre-flight secret scanning before attaching repository files/diffs to cloud LLM requests.
* Official CLI adapters (Claude Code, Codex, `gemini --acp`, `agy acp`) must act as transparent thin clients without hidden system-prompt injection or OAuth token extraction.
* Autonomous scheduled loops and automatic cross-model replay are permitted exclusively on direct official API keys and must run with quadruple guards (isolated git worktree, turn/cost caps, API-only, no push to `main` or force-push).
* Authenticate the local daemon IPC channel with a per-boot random token restricted to the current user (`0600` on Unix / user-only ACL on Windows).
* Pin all third-party GitHub Actions to full 40-character commit SHAs, set top-level `permissions: contents: read`, and use `persist-credentials: false` on checkout.
* Verify Ed25519 signatures against the pinned public key before applying any auto-update artifact.
