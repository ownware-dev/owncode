# OwnCode Roadmap

This file and the GitHub issues it links to are the **source of truth** for what gets built next.
[`docs/owncode-master-plan.md`](docs/owncode-master-plan.md) is **frozen as reference**: use it for background, thresholds and long-term scope, but do not plan from it directly. If the two disagree, this file wins.

Agents and contributors follow [`docs/agent-playbook.md`](docs/agent-playbook.md).

## Where we are (2026-12)

- M0 is done: workspace, governance, ADRs 0001-0014, CI, the Tauri shell with an offline sample view, and the launcher foundation (M04a-M04b).
- The daemon only prints health. Protocol has handshake and health only. Storage has no database. The CLI cannot talk to a daemon.
- Evidence, D7 trials and verification datasets (`docs/evidence/**`, `tools/d7/**`, `docs/d7-*.md`) live in the private [`ownware-dev/owncode-labs`](https://github.com/ownware-dev/owncode-labs) repository; docs link there. Agents read them with `gh api` or a local clone and never copy datasets into this repository. The Phase 1 oracle below is restated here so issues do not depend on the labs repository.

## Phases

| Phase | Name | Milestone | Status | Exit criteria (summary) |
|---|---|---|---|---|
| 0 | Housekeeping + D7 decision | v0.1.0 | **Active** | Roadmap adopted, autonomous lane live, CI runs all tests, D7 decided in ADR-0015 |
| 1 | Offline loop (Alpha 1: A01-A03) | v0.1.0 | **Active** (S0-S7 can start now; desktop slice waits for ADR-0015) | Booking acceptance trace passes on CLI and desktop with identical digests, across restart and crash cuts |
| 2 | Alpha 2 connections | v0.1.0 | Outline only | Launcher M04c-M04e and gates I1/I2 pass; Codex CLI connects through the isolated launcher |
| 3 | Alpha 3 real work | v0.1.0 | Outline only | Real user text protected at rest; Git trust; first direct-API provider |
| 4 | Beta, RC and 0.1.0 Stable | v0.1.0 | Outline only | Performance budgets, signed Windows x64 release |
| - | 0.2 .. 1.0 | v0.2.0 .. v1.0.0 | Not planned | See master plan section 11 |

### Phase 0: Housekeeping + D7 decision

Goal: make the repository safe for autonomous agents and close the renderer question so UI work is not wasted.

- Adopt this roadmap and the agent playbook; freeze the master plan; point evidence links at `owncode-labs`.
- Autonomous lane: CONTRIBUTING / PR template / GOVERNANCE amendments, labels, CODEOWNERS limited to sensitive paths.
- CI hygiene: run integration tests (`--all-targets`), align `just test-rs` with CI, Dependabot grouping and triage.
- Agent Guard: a required read-only check for PR size, forbidden escape hatches, sensitive paths and linked issues.
- Accept ADR-0008/0009/0010 for the offline first cut, with explicit deferrals (no TLS, no encryption at rest, no effects).
- D7 re-spike: a measurement harness, tuned WebView2 candidate, and ADR-0015 with the decision. The default if results are inconclusive is **keep Tauri v2 + WebView2 for v0.1**. Reuse the existing harness and Rune/native results in `owncode-labs` (`tools/d7/**`, `docs/evidence/d7/**`, `docs/d7-*.md`) instead of rebuilding them; only re-measure what changed (tuned WebView2 on the current shell). ADR-0015 decides the renderer **for v0.1** and names a v0.2 re-evaluation trigger. Memory runs need the i7-3770 baseline machine.

**Exit criteria**
- [ ] `ROADMAP.md` and `docs/agent-playbook.md` are on `main`.
- [ ] One `auto-merge` PR and one `sensitive` PR have gone through the autonomous lane end to end.
- [ ] CI executes `tests/*.rs` integration tests.
- [ ] ADR-0015 is Accepted and the `blocked/d7` label is removed from Phase 1 issues.

### Phase 1: Offline loop (Alpha 1, A01-A03)

Goal: "Resume one private draft safely" with no provider and no network. A synthetic booking draft is edited, a run is stopped, the daemon restarts or crashes, and a proposal is selectively undone without losing the user's rename.

Slices, in dependency order:

1. S0 core draft span math and selective undo
2. S1 protocol frame codec, then protocol v2 contract
3. S2 storage: open/schema, writer with save/lookup, stop/race/prune, snapshot/suffix read and undo commit
4. S3 single-owner election and discovery (new `owncode-ipc` crate)
5. S4 Windows named-pipe transport, then OS peer verification
6. S5 daemon session service
7. S6 client library and CLI commands
8. S7 restart and crash cuts end to end
9. S8 desktop bridge (Rust) and desktop UI (waits for ADR-0015)
10. S9 history reset and acceptance close-out

S3 and S4 can run in parallel with S2. Only S8 depends on D7.

**Booking oracle** (cross-check with `docs/evidence/session/acceptance-trace.csv` in `owncode-labs`) (SHA-256 of UTF-8, no BOM, no trailing newline; 0-based half-open byte offsets):

| pos | rev | Text / state | SHA-256 |
|---|---|---|---|
| 0 | 0 | `const canBook = seats > 1;` run R active | `22bf2411cdf5f08d30038e58a5d6fe618e2c6648ac4a8d33f8a81b7bb74ff3ed` |
| 1 | 1 | proposal replaces [24,25) `1` -> `0` | `54372f0c7fb1127d811676a23b902d8810ed345b6f4b8998b5518d6a0eb4a80c` |
| 2 | 2 | user replaces [6,13) `canBook` -> `canReserve` | `2f7a2d4e88cf7d12c01278eaad4cf2b0265ac8363511adbacabaeeb480e7be6a` |
| 3 | 2 | Stop R (cancelled once) | unchanged |
| 4 | 3 | `undo_proposal(target_rev=1)`; span moves to [27,28); `0` -> `1` | `225f6c0dedb69f089e904d4a697ff884ba26e7b483576f438c71600fb2837515` |

Overlap branch: from pos 1 the user replaces [24,25) with `2` (`a87238a57b62552bd17a79442d38c3ca79b521b2745848b8f592185d377c589c`); undo must refuse with `UndoBlocked{Overlap}` and write nothing.

**Deferred from the first cut** (recorded in the ADR amendments): mTLS/rcgen/DPAPI, custom client access masks, multi-pipe pools, encryption at rest and `MissingKey`, backup/managed restore, effects/approvals/revocation, admission budgets and performance gates, retention/grouping, Git-backed drafts.

**Exit criteria**
- [ ] `booking_acceptance_trace_end_to_end` passes on Windows CI.
- [ ] Crash cuts `before_commit` and `after_commit_before_reply` pass.
- [ ] Desktop and CLI reach identical digests for positions 0-4.
- [ ] Overlap branch refuses without mutation.

### Phase 2: Alpha 2 connections (outline)

Issues are filed only when Phase 1 exits.

- Resume launcher hardening M04c-M04e (paused until now) and pass gates I1/I2; un-ignore `gate_i2`.
- Connect Codex CLI as a transparent thin client through the isolated launcher (ADR-0002 ToS boundary; no OAuth scraping).
- Run lifecycle events from a real process into the session log (`RunStateChanged` from launcher exits).
- Permission prompts and the first approval flow (effects deferred in Phase 1).
- Revisit IPC trust: decide on TLS vs OS-only trust (ADR-0010 follow-up).

### Phase 3: Alpha 3 real work (outline)

- Encryption at rest for revisions and OS vault keys (closes the Phase 1 plaintext deferral) **before any real user text**.
- Git trust and disposable-repo staged changes (master plan section 07, A08-A09).
- First direct-API provider (official API key, rustls).
- Backup and managed restore activation (ADR-0008).

### Phase 4: Beta, RC and 0.1.0 Stable (outline)

- Performance budgets: idle desktop < 90 MB, idle daemon < 15 MiB, frame p95 <= 16.6 ms (re-check the D7 memory gate at B02).
- Accessibility and IME qualification on physical hardware.
- Signed Windows x64 release, tag ruleset, release environment reviewers.

### 0.2 .. 1.0

- 0.2 .. 1.0: see [master plan section 11](docs/owncode-master-plan.md). Not planned until 0.1.0 ships. A native renderer client (if D7 says so) attaches to the unchanged daemon IPC in v0.2+.

## Paused

- Launcher M04c-M04e and gates I1/I2 (label `blocked/alpha2`). Do not touch `crates/owncode-launcher/**`, `crates/owncode-mxc/**` or `crates/owncode-core/src/isolation.rs` except for read-only reuse.
- Renderer-specific desktop feature work until ADR-0015 is Accepted (label `blocked/d7`).

## How issues flow

1. A planning agent files issues from this roadmap with milestone, `phase/*`, `area/*`, `type/*`, the `auto-merge` label, and `sensitive` when the change touches a sensitive path (see the playbook).
2. An issue whose dependencies (`Depends on #N` lines) are all closed is workable; the executor adds `agent-ready` when it picks it.
3. An agent claims it (`agent-wip`), follows `docs/agent-playbook.md`, opens one PR that says `Closes #N`.
4. **Full autonomy (owner decision 2026-12-17).** Every PR auto-merges when required checks pass and the AI review reports no blocking findings. `sensitive` PRs get the deeper AI review described in the playbook instead of human approval.
5. When a phase's exit criteria are all checked, the executor updates the Status column here and a planning session files the next phase's issues.

## Autonomy limits

Full autonomy applies to Phases 0-2, which only touch synthetic data and never publish binaries. A human decision is required again:

- before any real user text is stored or sent (start of Phase 3: encryption at rest first);
- before the first signed release, tag, or update-feed activation (Phase 4);
- whenever an agent reports `status/blocked` because an issue contradicts AGENTS.md or an Accepted ADR.
