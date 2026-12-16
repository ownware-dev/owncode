# Contributing to OwnCode

Thank you for considering contributing to **OwnCode**! We welcome code, bug reports, benchmarks, documentation, themes, translations, and ideas.

## Ground Rules

* **Language:** Keep all code, comments, commit messages, pull requests, issues, and documentation in clear, concise **English**. (UI translations live under `apps/desktop/src/locales/`.)
* **Ideas & questions first:** Open a **GitHub Discussion** for broad ideas or questions. Use **Issues** for reproducible bugs, concrete feature requests, or provider requests.
* **Non-goals:** Before proposing large features, check whether they stay aligned with OwnCode's core mission (a lightweight, OS-native control plane — not a full IDE/LSP, hosted SaaS, or token reseller).
* **OS parity:** UI changes must respect Windows, Linux, and macOS equally. Do not introduce macOS-only styling or assumptions that degrade Windows or Linux.
* **Respect third-party ToS:** Pull requests that scrape, extract, proxy, or spoof internal consumer OAuth tokens from third-party CLIs will be rejected.

## Development Workflow

We use **trunk-based development** against `main` with **squash merges**.

1. Fork the repository and create a short-lived branch from `main` (e.g., `feat/acp-handshake`, `fix/windows-crlf`, `perf/stream-batching`, `docs/setup`).
2. Follow **Conventional Commits** for your commit messages and PR title:
   * `feat(scope): ...`
   * `fix(scope): ...`
   * `perf(scope): ...`
   * `refactor(scope): ...`
   * `docs(scope): ...`
   * `test(scope): ...`
   * `chore(scope): ...`
3. Keep PRs focused and small. Significant architectural changes require an ADR under `docs/adr/`.

## Engineering Standards

### Rust
* `unsafe_code` is denied globally (only permitted in isolated OS FFI modules with a safety comment explaining the invariant).
* `clippy::unwrap_used` and `clippy::expect_used` are denied in library crates (allowed in tests).
* `owncode-core` must remain pure: no network calls, no subprocesses, no SQLite, no filesystem I/O.
* Use `thiserror` in libraries and `anyhow` only in binaries (`owncode-cli`, `owncode-daemon`).
* If you modify `owncode-protocol`, regenerate TypeScript bindings with `just types`.

### Frontend (React / TypeScript / Tailwind)
* Strict TypeScript (`strict`, `noUncheckedIndexedAccess`).
* Formatted and linted with **Biome** (no ESLint/Prettier).
* Never hardcode user-facing strings; add canonical keys to `apps/desktop/src/locales/en.json` and update `pt-BR.json`.
* Use semantic CSS tokens from `apps/desktop/src/styles/tokens.css` so all themes and OS surfaces stay consistent.

### Verification Before Opening a PR

```bash
just verify
```

Or individually:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --exclude owncode-desktop
cargo deny check
pnpm lint
pnpm typecheck
pnpm build:web
```

## AI-Assisted Contributions

AI coding tools are welcome — OwnCode is literally built for them! However, **you are responsible for every line you submit**. Please disclose AI assistance honestly in the PR template and confirm you have reviewed and tested the changes yourself.

## Recognition

Every merged contributor is credited automatically in the release notes and changelog. We also value and credit non-code contributions (bug reports, benchmarks, docs, design, and translations).

## Licensing

By contributing to OwnCode, you agree that your contributions will be dual-licensed under **MIT OR Apache-2.0**, matching the rest of the repository.
