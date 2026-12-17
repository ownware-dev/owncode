# ADR-0005: Formal Versioning, Isolated Release Channels, and Provenance Governance

* **Date:** 2026-12-16
* **Status:** Accepted

## Context
Professional developer tools and AI coding environments (such as Claude Code, OpenAI Codex, Google Antigravity, VS Code, and Zed) balance rapid iteration with strict predictability, auditability, and upgrade safety. Shipping pre-release builds under ambiguous tags, sharing local databases across unstable and stable tracks, or passing alphanumeric SemVer prerelease suffixes directly to Windows MSI/PE installers causes database corruption, silent downgrade bugs, and Windows installer build failures.

## Decision
Adopt the formal release governance model specified in [OwnCode Versioning, Channels, and Release Governance](../versioning-and-releases.md):

1. **Strict SemVer 2.0 with Single Source of Truth:** `[workspace.package].version` in `Cargo.toml` is the sole product version source, synced and verified by CI across `apps/desktop/package.json` and `apps/desktop/src-tauri/tauri.conf.json`. Git tags (`v<version>`) are strictly immutable.
2. **Four Side-by-Side Isolated Channels (`dev`, `alpha`, `beta`/`rc`, `stable`):** Each channel uses a distinct `APP_IDENTIFIER` (`dev.ownware.owncode.dev`, `.alpha`, `.beta`, and `dev.ownware.owncode`), isolated data directory, OS keyring namespace, Named Pipe/socket, and single-instance mutex. Production data never opens on prerelease channels, and `stable` promotion requires a mandatory `>= 7-day` soak on `beta`/`rc` with zero critical regressions.
3. **Deterministic OS Numeric Mapping:** Map SemVer prereleases deterministically to Windows 4-part PE `BUILDREV` stage bands (`dev: 1..=999`, `alpha: 1000+N`, `beta: 2000+N`, `rc: 3000+N`, `stable: 4000`) and keep per-channel MSI `UpgradeCode` isolation so native OS ordering matches SemVer 2.0 precedence.
4. **Immutable Build Metadata & Offline Changelog:** Embed 40-char `git_commit` (dirty trees forbidden in release CI), `channel`, `build_number`, UTC timestamp, IPC/DB versions, and OS/WebView runtime versions in every binary, paired with an offline changelog (`owncode changelog [--print]` + desktop viewer).
5. **Independent Contract Versioning & Anti-Rollback:** Version product triad, IPC `PROTOCOL_VERSION`, CLI JSON `schema_version`, SQLite migrations, signed catalog/pricing `catalog_seq`, and export `format_version` independently, storing anti-rollback `release_seq` and trust state outside restorable profile snapshots.

## Consequences
* **Positive:** Side-by-side testing of `Alpha`/`Beta` alongside `Stable` is completely safe; Windows PE/NSIS/MSI upgrades never collide or fail on prerelease strings; every user bug report maps unambiguously to exact source commit and runtime versions.
* **Negative:** Requires explicit CI version validation, per-channel branding/bundle IDs, and maintaining strict forward-only migration hygiene across every release.

## Alternatives Considered
* **Pure Calendar Versioning (CalVer, e.g., `2026.12.16`):** Rejected because OwnCode exposes CLI JSON schemas, IPC protocols, and library boundaries where SemVer communicates compatibility promises clearly.
* **Single Rolling Channel Without Beta Soak:** Rejected because shipping unsoaked features directly to everyday users risks regression and database breakage (avoided by Claude Code's `latest` vs. `stable` lag and VS Code's `Insiders` vs. `Stable` split).
* **Shared Data Directory Across Channels:** Rejected because running an `alpha` SQLite migration against a `stable` profile irreversibly prevents rolling back to `stable`.
