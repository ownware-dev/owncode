## Summary
<!-- Briefly describe what this PR changes and why. -->

Fixes #

## Type of Change
- [ ] `feat` — New feature
- [ ] `fix` — Bug fix
- [ ] `perf` — Performance or memory improvement
- [ ] `refactor` — Code restructure with no behavior change
- [ ] `docs` — Documentation or ADR
- [ ] `chore` — Tooling, CI, or dependencies

## Verification
- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace --exclude owncode-desktop && cargo test -p owncode-desktop --lib`
- [ ] `cargo deny check`
- [ ] `pnpm lint && pnpm typecheck && pnpm test:web && pnpm build:web`
- [ ] Regenerated TypeScript bindings (`just types`) if `owncode-protocol` changed
- [ ] Updated `CHANGELOG.md` (`[Unreleased]`) if user-visible behavior changed
- [ ] Verified manually on target OS (specify OS and build, e.g. Windows 11 x64 26300)

## Measurements / Screenshots (if applicable)
<!-- Required for UI changes, WCAG checks, or startup/RAM/latency claims. -->

## Contributor Checklist
- [ ] All commits include a valid DCO sign-off (`git commit -s` / `Signed-off-by`) under `GOVERNANCE.md`.
- [ ] I personally reviewed, understand, and locally verified every changed line in this PR.
