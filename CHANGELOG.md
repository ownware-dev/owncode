# Changelog

All notable changes to **OwnCode** are documented in this file.

The format follows [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) under [`docs/versioning-and-releases.md`](docs/versioning-and-releases.md).

## [Unreleased]

### Added

* Bundled a disposable, bilingual booking example with diff review, draft editing and reset. Manual edits block automatic replacement.
* Rust 2024 workspace foundation (`owncode-core`, `owncode-protocol`, `owncode-providers`, `owncode-storage`, `owncode-git`, `owncode-voice`, `owncode-runtime`, `owncode-daemon`, `owncode-cli`, and `apps/desktop` Tauri v2 shell).
* `ts-rs` IPC binding generation pipeline (`Handshake`, `HealthStatus`, `RpcRequest`, `RpcResponse`).
* Initial CLI commands: `owncode doctor` and `owncode providers list` (reporting `ConnectorStatus::Planned` connectors).
* Monolith Editorial experimental design tokens (`en` and `pt-BR` locales, OS `prefers-color-scheme` pre-paint initialization, `prefers-reduced-motion`, WCAG AA/AAA token contrast tests, and Vitest shell assertions).
* Architecture Decision Records `ADR-0001` through `ADR-0005`, product plan (`docs/owncode-master-plan.md`), design system (`docs/design-system.md`), and open-source governance suite (`GOVERNANCE.md`, `CONTRIBUTING.md`, `SUPPORT.md`, `NOTICE`).

### Changed
* Phased `v0.1` certification to target **Windows x64** first while keeping Linux and macOS architecture-ready ([ADR-0004](docs/adr/0004-os-native-ui-parity.md)).
* Reordered Tauri plugin initialization so `tauri-plugin-single-instance` registers first, lowered desktop `minWidth` to `500`, and restricted desktop capabilities to `core:default`.

### Fixed
* Eliminated transient theme-switch contrast drops, enabled text selection in main content, exposed keyboard-accessible sidebar navigation with auto-collapse below `760px`, and synced visible locale labels with `aria-label` (WCAG Label-in-Name).
* Removed hardcoded version strings from translation catalogs and separated unverified/custom `OpenAI-Compatible` providers from official automation-eligible APIs.

### Security
* Enforced `cargo deny` license/advisory checks, SHA-pinned GitHub Actions with `persist-credentials: false`, and strict no-OAuth-scraping boundaries ([ADR-0002](docs/adr/0002-acp-and-provider-tos-boundary.md)).
