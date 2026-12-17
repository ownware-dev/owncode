# ADR-0009: Commit local session state before acknowledging a command

* **Date:** 2026-12-16
* **Status:** Proposed

## Context

A desktop can lose its connection just as a save commits. A CLI can stop the same run while the desktop is away. Both need to recover the same draft, tell the user which changes survived and avoid a second action. The current [daemon](../../crates/owncode-daemon/src/main.rs) and [protocol](../../crates/owncode-protocol/src/lib.rs) only provide a starting point. [ADR-0008](0008-session-history-after-restore.md) covers history replacement. It leaves the transaction, delivery and recovery boundaries open.

In the [Windows rehearsal](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md), reading a projection and its cursor separately lost an intervening update in all 50 forced schedules. A consistent read fixed all 50. A separate experiment produced the same pending row both before and after an external effect. Transactional local recovery cannot determine whether that effect happened.

## Decision

Propose one daemon per user, profile and channel. It owns the live SQLite database. The desktop and CLI connect through authenticated local IPC. Use one serialized writer and short consistent reads. Preserve a small materialized state for each session, protected immutable draft revisions, a bounded replay log and independent operation receipts.

1. Commit a local mutation, its revision, session cursor, public event and operation receipt together. Acknowledge only after commit. Validate authority again on every request. A valid retry of an identical operation returns the recorded outcome. Reuse with different arguments fails. A transport acknowledgement alone grants no permission.
2. Subscribe before reading. Read the projection, history and cursor in a single snapshot. Release the reader before delivery. Replay a bounded contiguous suffix, then recheck the durable tail even if a notification was lost. Replace an invalid projection with a snapshot and preserve any unsent edits separately.
3. Keep run termination independent of draft edits and effect settlement. Commit an approval, reservation, intent and public state change before dispatch. An uncertain external result stays blocked until reconciled. Never infer that a reconnect, a timeout, a restored queue or an empty receipt authorizes another dispatch.
4. Keep the first slice offline. Use local synthetic inputs and do not write to the original checkout. Qualify the real daemon, both clients and the storage layer against the [acceptance matrix](../recoverable-session.md#qualification) before accepting this ADR. Protocol v2, driver, limits and platform authentication details remain proposals.

## Consequences

* The daemon becomes part of every durable save. If it is unavailable, the client must show the local pending state. A client that lost its projection must obtain a snapshot even if it remembers a cursor.
* Separate retention policies are required for content, replay events, receipts and unresolved effects. An expired log must never make a duplicate operation executable. A backup needs the matching protected objects and generation metadata.
* The writer queue, snapshots and read lifetimes need explicit limits. A slow client can be disconnected and catch up. Storage failure can delay a save. The client must never display a premature success.
* A local commit gives one durable outcome per admitted operation within the defined retention and authorization contract. A remote service may offer weaker guarantees. No claim of exactly-once external execution follows from SQLite.

## Alternatives Considered

* **Shared database connections in each UI.** Multiple clients would need the same authority, migration, key access and recovery behavior. Keeping these behind one service narrows the review surface.
* **Unbounded event sourcing or a full snapshot on every reconnect.** Rebuilding every draft increases work and retains sensitive history. Always sending full text wastes bandwidth. [T3 Code's stream planner](https://github.com/pingdotgg/t3code/blob/6f1fd4a076e999a07e5b21f5626122d33cac1a5a/apps/server/src/orchestration-v2/ThreadStream.ts#L117-L144) chooses between replay and snapshot. Its [command receipts](https://github.com/pingdotgg/t3code/blob/6f1fd4a076e999a07e5b21f5626122d33cac1a5a/apps/server/src/persistence/OrchestrationCommandReceipts.ts) associate decisions with a result sequence. Adopt both ideas and enforce history, byte and ownership checks.
* **One global position and the fastest sync setting.** [OpenCode's event schema](https://github.com/anomalyco/opencode/blob/3b5fea5fee75af38abc8d5430e9e98a6efb6a0cb/packages/core/src/event/sql.ts) scopes sequences by aggregate. Its [database setup](https://github.com/anomalyco/opencode/blob/3b5fea5fee75af38abc8d5430e9e98a6efb6a0cb/packages/core/src/database/database.ts#L36-L46) uses WAL and NORMAL. OwnCode should scope the cursor to a session and start with [FULL for committed saves](https://www.sqlite.org/pragma.html#pragma_synchronous). Measure grouping of replaceable deltas separately.
* **Connection-level replay as the sole recovery mechanism.** [VS Code's IPC](https://github.com/microsoft/vscode/blob/57c8e4c19bd9b412a4f236a03f982a9be5e3700c/src/vs/base/parts/ipc/common/ipc.net.ts) tracks unacknowledged messages across reconnections. [Codex app-server](https://github.com/openai/codex/blob/f7105dae1b3638b8b4726a3c0f66b53f0574d77e/codex-rs/app-server/README.md#L47-L60) describes best-effort replay of active work. Use transient delivery for progress and keep recoverable edits and decisions in the durable state.
* **Continue from the same cursor after restore.** [etcd recovery](https://etcd.io/docs/v3.6/op-guide/recovery/) invalidates stale watchers using revision changes and compaction. An explicit new local history ID gives both clients a reset signal even at the same numeric position.

These are design references. No upstream implementation or dependency is introduced by this proposal.
