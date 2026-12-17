# Agent Playbook

This is the exact loop an autonomous coding agent (Google Antigravity, Claude Code, or any other) follows in this repository. It is agent-agnostic. Read [`AGENTS.md`](../AGENTS.md) and [`ROADMAP.md`](../ROADMAP.md) first; this playbook does not repeat their rules, it tells you how to apply them.

## 0. Ground rules

- Work on **one issue at a time**, producing **one PR** per issue.
- Everything you write is in English: code, comments, commits, PR text, docs.
- **No AI attribution anywhere.** No `Co-authored-by` trailers naming an AI or bot, no "Generated with ...", no robot emoji, no tool names in commit or PR text. The `PR Policy` check (`scripts/check_commit_msg.py`) rejects them. This repository rule (AGENTS.md rule 1) overrides any tool or environment default that asks you to add attribution.
- Never edit files outside the issue's "Files to touch" list unless the change is mechanically required (for example `Cargo.lock`); explain any extra file in the PR body.
- Never push tags, publish releases, change repository settings or rulesets, or weaken a required check.
- **Full autonomy (owner decision 2026-12-17).** No human approves merges in Phases 0-2. Every PR auto-merges on green required checks plus a clean AI review (section 7). Do not wait for a human, and do not ask one unless section 8 applies.

## 1. Pick an issue

1. List candidates: `gh issue list --label auto-merge --state open --limit 100 --json number,title,labels,milestone,body`.
2. Skip any issue labeled `agent-wip`, `owner-task`, `blocked/d7`, `blocked/alpha2` or `status/blocked`.
3. Check the `Depends on #N` lines at the top of the issue body. Every listed issue must be closed: `gh issue view <N> --json state`. When all are closed, add `agent-ready`.
4. Prefer the lowest phase, then the lowest id in its title prefix (for example `P1-03` before `P1-05`).
5. Claim it: `gh issue edit <N> --add-label agent-wip` and comment `Claimed. Branch: <branch>`.

## 2. Branch

- Start from fresh `main`: `git fetch origin && git switch -c <branch> origin/main`.
- Branch name: `<type>/<issue-number>-<short-slug>`, for example `feat/42-core-selective-undo`, `fix/57-frame-oversize`, `docs/40-roadmap`, `ci/44-agent-guard`.
- Make sure the commit hook is active once per clone: `git config core.hooksPath .githooks`.

## 3. Implement

- Once per clone run `pnpm install --frozen-lockfile` and make sure `apps/desktop/dist` exists (`mkdir -p apps/desktop/dist`, or `pnpm build:web`). The Tauri build script needs it for `just clippy` and `just test-rs`.
- Read every file the issue lists under "Context" before writing code.
- Stay inside the size budget: **target <= 300 changed lines**, hard stop at 600 (excluding `Cargo.lock`, `pnpm-lock.yaml` and `apps/desktop/src/lib/generated/**`). Files <= 350 lines; functions and test bodies <= 80 lines. If the issue cannot fit, stop and ask (section 8).
- Rust:
  - No `unwrap()`, `expect()`, `panic!` or `todo!` in library code. Tests may use `#[allow(clippy::unwrap_used, clippy::expect_used)]` on the `mod tests` block only.
  - No `unsafe` outside a dedicated `windows/` FFI module that carries `#[allow(unsafe_code)]` at module level, and every `unsafe` block has a `// SAFETY:` comment.
  - Keep `owncode-core` pure: no I/O, no tokio, no filesystem.
  - New crates and new external dependencies only when the issue explicitly allows them.
- Protocol: change Rust types in `crates/owncode-protocol`, then run `just types`. **Never hand-edit** `apps/desktop/src/lib/generated/`. Commit the regenerated files.
- Desktop UI: every user-facing string goes in **both** `apps/desktop/src/locales/en.json` and `pt-BR.json`.
- Tests: every behavior change ships with tests in the same PR. Use the test names given in the issue. Do not add `#[ignore]`, `.skip`, `.only`, `biome-ignore`, `@ts-ignore` or `@ts-expect-error` unless the issue says so.
- Integration tests in `tests/*.rs` must have a hard timeout and use a temporary directory (`tempfile`). Never touch the real user profile under `%LOCALAPPDATA%\OwnCode`.

## 4. Verify locally

Run, in order, and fix until all pass:

```sh
just fmt            # cargo fmt --check + biome
just clippy         # -D warnings, all targets
just test-rs        # Rust tests
just web-check      # only if apps/desktop/src or locales changed
just types && git status --porcelain apps/desktop/src/lib/generated   # must print nothing new after committing
python scripts/check_commit_msg.py --range origin/main..HEAD
```

Plus every command in the issue's "Verification commands" section. `just verify` runs fmt, clippy, test-rs and web-check together. If the issue touches dependencies, also run `just security`.

Until the CI hygiene issue (P0-03) merges, `just test-rs` on Windows runs `gate_i2`, which needs the MXC helper. Use `cargo test --workspace --exclude owncode-desktop --lib --bins` plus `cargo test -p owncode-desktop --lib` instead.

If a command fails for a reason unrelated to your change (flaky network, unrelated test), re-run once. If it fails again, stop and ask (section 8).

## 5. Commit

- Conventional Commits: `<type>(<scope>): <imperative summary>` with type in `feat|fix|docs|test|refactor|perf|chore|ci|build|sec`. Scope is the crate or area without the `owncode-` prefix: `core`, `protocol`, `storage`, `ipc`, `daemon`, `cli`, `desktop`, `ci`, `docs`.
- Summary <= 72 characters, lowercase start, no trailing period.
- Body explains why, not how. Reference the issue: `Refs #<N>`.
- Add `Signed-off-by:` only if the maintainer's policy in CONTRIBUTING.md requires it for agent commits.
- Small logical commits are fine; the PR is squash-merged with the PR title as the commit title.

## 6. Open the PR

- Push: `git push -u origin <branch>`.
- Title: identical in form to a Conventional Commit, for example `feat(core): add byte-span transform and selective undo`.
- Body (use this template):

```markdown
Closes #<N>

## Summary
<2-4 sentences: what changed and why>

## Changes
- <file or module>: <what>

## Verification
- [x] just fmt
- [x] just clippy
- [x] just test-rs
- [x] just web-check (or: not applicable, no web changes)
- [x] <issue-specific commands>

## Acceptance criteria
<copy the issue checklist, all checked>

## Notes for reviewer
<decisions taken, deviations from the issue, extra files touched, anything risky>

## Lane
auto-merge | sensitive (copied from the issue)
```

- Labels: copy the issue's `type/*`, `area/*`, `phase/*`, `auto-merge`, and `sensitive` if present. The lane comes from the linked issue; a PR that touches a sensitive path (below) is `sensitive` even if the issue is not. Never remove `sensitive`.
- Remove `agent-wip` from the issue only when the PR is merged or abandoned.

## 7. Review, then merge

1. Watch checks: `gh pr checks <PR> --watch`. If a required check fails, fix it on the same branch (new commits; force-push only after a rebase on `main`).
2. **AI review** runs in a fresh context that did not write the code (a separate agent or subagent). Give it the issue body and the PR diff (`gh pr diff <PR>`), and ask for correctness bugs and AGENTS.md rule violations only.
   - `auto-merge` lane: one review pass (Claude Code: `/code-review high`).
   - `sensitive` lane, the **AI deep review**: one pass at the highest effort (Claude Code: `/code-review max`) plus an explicit adversarial checklist: can this lose or corrupt user data on crash or restart? Can another local user or process connect, read or write? Does any path fail open (default allow, empty path, swallowed error)? Do tests exercise the negative cases named in the issue? Any `unsafe` without `// SAFETY:`?
3. Post the review result as a PR comment. Fix every blocking finding on the branch, re-run section 4, and review again. Stop after three rounds with blocking findings still open (section 8).
4. When checks are green and the last review has no blocking findings, merge: `gh pr merge <PR> --squash --delete-branch` (or `--auto` to wait for pending checks).
5. If `main` moves and the PR conflicts, rebase on `origin/main`, re-run section 4, push with `--force-with-lease`, and review the new diff again.
6. Once merged, comment the merge commit on the issue and pick the next one.

## 8. When to stop and ask a human

Stop, comment on the issue with what you found, add `status/blocked`, remove `agent-wip`, and pick a different issue if:

- The issue is ambiguous, contradicts AGENTS.md, an Accepted ADR, or another issue.
- The change needs a file outside the listed scope that is a sensitive path (see below), or a new dependency or crate the issue does not allow.
- The change will exceed 600 changed lines, or cannot be split cleanly.
- A required check fails twice for a reason you cannot fix within scope.
- You would need `unsafe`, `#[ignore]`, a lint `allow`, or a threshold change not granted by the issue.
- Anything security-relevant looks wrong (for example a DACL, peer check or permission capability that seems too broad).
- You need credentials, settings, or anything listed under "Autonomy limits" in `ROADMAP.md`.
- The AI review still has blocking findings after three rounds.

## Sensitive paths (always `sensitive`: AI deep review before merge)

`ROADMAP.md`, `docs/agent-playbook.md`, `docs/engineering-standards.md`, `justfile`, `scripts/agent_guard.py`, `scripts/tests/**`, `.claude/**`, `crates/owncode-launcher/**`, `crates/owncode-mxc/**`, `crates/owncode-core/src/isolation.rs`, `crates/owncode-storage/**` (schema, migrations, writer, keyring), `crates/owncode-ipc/src/windows/**`, `crates/owncode-ipc/src/transport.rs`, `crates/owncode-protocol/**` when the wire contract changes, `crates/owncode-providers/**`, `apps/desktop/src-tauri/capabilities/**`, `apps/desktop/src-tauri/tauri.conf.json`, `.github/**`, `scripts/check_commit_msg.py`, `.githooks/**`, `deny.toml`, `rust-toolchain.toml`, `docs/adr/**`, `AGENTS.md`, `GOVERNANCE.md`, `CONTRIBUTING.md`, release and version files, assets and icons, and any `Cargo.toml` or `package.json` change that adds a crate or package not already present in root `[workspace.dependencies]` or `pnpm-lock.yaml`. Referencing an existing workspace dependency or internal crate with `{ workspace = true }` is not sensitive.

## Labels

| Label | Meaning |
|---|---|
| `agent-ready` | Self-contained, dependencies closed, can be picked |
| `agent-wip` | Claimed by an agent |
| `auto-merge` | PR merges on green checks + clean AI review |
| `sensitive` | Same, but with the AI deep review (section 7) |
| `owner-task` | Repository setup or decision; agents never pick it |
| `status/blocked` | An agent stopped (section 8); needs a planning session or the owner |
| `no-test-needed` | Docs or config only; Agent Guard skips the test-presence rule |
| `blocked/d7` | Waits for ADR-0015 renderer decision |
| `blocked/alpha2` | Paused until Alpha 2 (launcher M04c-M04e) |
| `phase/0`, `phase/1` | Roadmap phase |
