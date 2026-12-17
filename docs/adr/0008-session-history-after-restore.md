# ADR-0008: Bind session resumption to a history generation

* **Date:** 2026-12-16
* **Status:** Proposed

## Context

[The session protocol](../owncode-master-plan.md#p05) proposes a session cursor and a sequence per run. A restore can replace the database with an earlier snapshot. A cached client can then present a cursor that exists again but identifies a different past. A check for gaps or a value larger than the current tail misses this case. The [health fixture](../../crates/owncode-protocol/src/lib.rs) does not yet expose session resumption. This is a design defect found before implementation.

In a [seven-case SQLite rehearsal](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/d4/history-restore.csv), the original branch contained `left-3` and `left-4`. Restoring a snapshot at cursor 2 and writing `right-3` and `right-4` produced the same tail of 4. A client with the original 4 received no events. After `right-5`, a cursor-only client received a valid-looking suffix on the wrong history. All databases passed integrity checks. A stale token at the common prefix of 2 is also invalid under the proposed conservative restore policy, even though the first two events still match.

[SQLite stores its sequence in the database](https://www.sqlite.org/autoinc.html). An [online backup](https://www.sqlite.org/backup.html) includes that state. The [etcd recovery guide](https://etcd.io/docs/v3.6/op-guide/recovery/) addresses stale watchers after a restore through revision changes and invalidation. OwnCode can invalidate the affected local profile explicitly.

## Decision

Propose a persistent opaque `history_id` per active profile database. Generate a fresh random identifier when creating a profile or activating a restore, import, or destructive history rebuild. Keep it unchanged across an ordinary process restart, checkpoint or compatible migration. An instance secret still rotates on each daemon launch. A backup ID names an archive. A history ID names a continuous event history. Neither supplies authority.

1. Authenticate and check profile, channel, session ownership and negotiated protocol before exposing state. Include `history_id` in the snapshot, event envelope, acknowledgement, resume token and mutating preconditions. Scope cursors by profile, history and session. Use decimal strings for 64-bit sequence values in JSON.
2. A matching history with contiguous retained events permits replay after the acknowledged position. A mismatched history, cursor beyond the tail, expired prefix or gap requires a fresh snapshot. A client without history support cannot issue mutations under this contract.
3. On reset, discard derived list positions, pending UI approvals and cached grants. Keep unsent user text in a detached recovery view under the applicable privacy policy. Never auto-merge or auto-send it. Replace projections from a consistent snapshot and watermark, then consume strictly newer events. Bind the snapshot and subscriptions to the same history. Restart synchronization if it changes mid-read.
4. Activate a validated restore offline under the profile lock. Invalidate the old connection and assign the new history in the staged database before exposing the replacement. Record the activation phase outside the replaceable database. A crash must reopen the old complete generation or finish activating the new one. An ambiguous activation remains read-only pending recovery.
5. Reject stale approvals and queued commands even if a revision number, operation ID and arguments match the restored state. Preserve the original identity of real external effects when reconciling. A new history cannot legitimize a repeat request, release a reservation or reset accumulated spending. Keep uncertain effects blocked under [D4](../owncode-master-plan.md#d4).

## Consequences

* Add the identifier before freezing the first session protocol. Negotiate this requirement with both clients. Keep the existing health fixture unchanged until implementation. The database schema, IPC contract and app version evolve separately.
* A restore invalidates even clients at an unchanged prefix. An extra snapshot is preferable to presenting a draft assembled from two histories.
* Validate two clients racing to approve, stale queued requests after restore, event retention, cancelled runs, failed snapshot transfer, and a crash on both sides of activation. Also test repeated restores of the **same** archive. Every activation must receive a different identifier.
* An out-of-band replacement of all profile state, including the activation record, can also rewind the identifier. Scope this design to managed restores. Never promise detection of arbitrary disk rollback. Reconcile external effects from independent evidence where supported.

## Alternatives Considered

* **Cursor and gap checks alone.** The equal and advanced tail fixtures demonstrate silent divergence.
* **Use the backup identifier.** Repeated restores of the same backup would reuse it.
* **Use daemon instance identity.** Every ordinary restart would discard otherwise valid incremental replay.
* **Only retain the last event digest.** A common prefix can still match after activation. A digest is useful for integrity but does not establish whether old approvals remain valid.
