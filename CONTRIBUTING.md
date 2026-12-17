# Contributing to OwnCode

Thank you for contributing to OwnCode. This document covers contribution workflow, legal requirements, engineering invariants, and verification standards.

---

## Before You Start

* **Project Scope:** OwnCode is a lightweight, OS-native desktop and CLI control plane for AI coding agents. It is **not** a full IDE/LSP, hosted SaaS, or token proxy/reseller. Proposals conflicting with these explicit non-goals will be closed.
* **Discussion First:** Open a [GitHub Discussion](https://github.com/ownware-dev/owncode/discussions) before investing significant effort in large features or new architectural subsystems. Use [structured Issues](.github/ISSUE_TEMPLATE/config.yml) for reproducible bugs, focused enhancements, and provider integrations.
* **English Only:** Keep all source code, identifiers, comments, commits, pull requests, issues, ADRs, and documentation in concise technical English. User-facing UI copy belongs strictly in `apps/desktop/src/locales/`.
* **Platform Policy:** `v0.1` certifies **Windows x64** first ([ADR-0004](docs/adr/0004-os-native-ui-parity.md)). Keep `owncode-core`, `owncode-protocol`, `owncode-storage`, and UI OS hooks cleanly cross-platform so Linux and macOS remain ready for hardware verification. Never force macOS translucency conventions onto Windows or Linux.
* **Provider ToS Boundary:** Never scrape, extract, proxy, or spoof internal consumer OAuth credentials from third-party CLIs, and never inject hidden system prompts into official CLI adapters ([ADR-0002](docs/adr/0002-acp-and-provider-tos-boundary.md)).

---

## Development Workflow

OwnCode uses trunk-based development against `main` with squash merges:

1. Fork the repository and branch from `main` using descriptive names (`feat/ipc-handshake`, `fix/win32-crlf`, `perf/stream-batching`, `docs/threat-model`).
2. Keep pull requests focused and small. Significant architectural changes or new major dependencies require an Architecture Decision Record under [`docs/adr/`](docs/adr/).
3. Format commit messages and PR titles using [Conventional Commits](https://www.conventionalcommits.org/):
   * `feat(scope): ...`
   * `fix(scope): ...`
   * `perf(scope): ...`
   * `refactor(scope): ...`
   * `docs(scope): ...`
   * `test(scope): ...`
   * `chore(scope): ...`
4. **Sign every commit (DCO 1.1):** Include a `Signed-off-by` trailer via `git commit -s`, certifying under [`GOVERNANCE.md`](GOVERNANCE.md) that you have the right to submit the contribution under the project's `MIT OR Apache-2.0` dual license.
5. **Update docs and changelog:** Public behavior changes require an entry under `[Unreleased]` in [`CHANGELOG.md`](CHANGELOG.md).

---

## Engineering Standards

### Rust Backend & CLI
* Workspace lints deny `unsafe_code`, `clippy::unwrap_used`, and `clippy::expect_used` in library crates. Unsafe code is permitted strictly inside isolated OS FFI modules with an explicit `// SAFETY:` comment explaining the invariant.
* Keep `owncode-core` pure: zero network, filesystem, SQLite, or subprocess I/O.
* Use `thiserror` for structured errors in library crates and `anyhow` only in binaries (`owncode-cli`, `owncode-daemon`).
* Avoid heavy C/C++ build dependencies in the main build (use `rustls` rather than OpenSSL, invoke the system `git` binary rather than `libgit2`, and isolate local STT inference in an optional sidecar).
* Guard any SIMD-specific code paths with runtime checks (`is_x86_feature_detected!("avx2")`) so builds remain compatible with non-AVX2 CPUs.
* Windows child processes must avoid flashing console windows (`CREATE_NO_WINDOW`) and bind to Job Objects (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`); Unix child processes must run in dedicated process groups.
* File editing logic must preserve existing `CRLF`/`LF` line endings and UTF-8 BOM, and reject binary files or files exceeding configured byte bounds.
* When modifying `owncode-protocol`, bump `PROTOCOL_VERSION` on breaking changes and regenerate TypeScript bindings via `just types` (never hand-edit `apps/desktop/src/lib/generated/`).

### Desktop Frontend (React / TypeScript / Tailwind)
* Use React 19, strict TypeScript (`strict`, `noUncheckedIndexedAccess`), Tailwind CSS v4, and **Biome** (do not introduce ESLint or Prettier).
* Use semantic CSS variables from `apps/desktop/src/styles/tokens.css` rather than hardcoded hex colors inside feature components, respecting `[data-os="windows"|"macos"|"linux"]`.
* Never hardcode user-facing copy; add keys to `apps/desktop/src/locales/en.json` and update `pt-BR.json` in lockstep (excluding version strings, which come from workspace/build metadata).
* Follow [`docs/design-system.md`](docs/design-system.md): enforce WCAG 2.2 AA contrast, `prefers-reduced-motion`, Label-in-Name, and `requestAnimationFrame` delta batching with lazy-loaded optional views (`xterm.js`, full diff viewers).

---

## Local Verification

Run the full verification pipeline before opening a pull request:

```bash
just verify
```

Or run each gate individually:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --exclude owncode-desktop
cargo test -p owncode-desktop --lib
cargo test -p owncode-protocol export_bindings
cargo deny check
pnpm lint
pnpm typecheck
pnpm test:web
pnpm build:web
```

---

## Contributor Accountability

You are directly accountable for every line you submit, regardless of which editor or coding assistant you used:

* **Full comprehension required:** Do not submit changes you cannot explain line-by-line during review.
* **Human PRs stay human-scoped:** If you open a pull request as a human contributor, you have reviewed, scoped, and locally verified it yourself, whatever tools helped you write it. Autonomous PRs go through the autonomous lane below instead.
* **Direct human communication:** Write your own PR summaries and respond to review comments directly rather than pasting unedited LLM output.

---

## Autonomous Lane

Pull requests from an autonomous coding agent are accepted only from the designated agent identity and only when every condition below holds:

* The PR links exactly one issue with `Closes #N`, and that issue carries the `auto-merge` label.
* The PR follows [`docs/agent-playbook.md`](docs/agent-playbook.md): scope, size budget, local verification, Conventional Commit title, and no AI attribution.
* All required status checks pass, including Agent Guard once it is a required check.
* The AI review described in the playbook (section 7) reports no blocking findings.

PRs that touch a sensitive path listed in the playbook, or that link an issue labeled `sensitive`, additionally require the **AI deep review** (playbook section 7). Under the full-autonomy decision recorded in [`ROADMAP.md`](ROADMAP.md), that review replaces human approval for Phases 0-2; the "Autonomy limits" in `ROADMAP.md` still require a maintainer decision.

Agent PRs that do not meet these conditions are closed. The human contributor rules above keep applying to humans.

**DCO:** DCO sign-off is not enforced by CI. Policy for agent commits: TODO(maintainer).

---

## Licensing

By submitting a contribution to OwnCode, you certify compliance with the [Developer Certificate of Origin 1.1](https://developercertificate.org/) (`Signed-off-by`) and agree that your contribution is licensed under the project's dual license: **MIT OR Apache-2.0** (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
