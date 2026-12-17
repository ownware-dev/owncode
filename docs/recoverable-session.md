# Recover one private draft across desktop, CLI and daemon restarts

**Proposed implementation plan · 16 December 2026 · D4 / M04–M05 / A01–A03**

[Master plan](owncode-master-plan.md#next-study) · [History identity](adr/0008-session-history-after-restore.md) · [Local commits and design references](adr/0009-local-session-authority.md) · [Windows experiments](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md) · [Qualification](#qualification) · [Daemon security](daemon-ipc-security.md)

## 1. Product promise and first proof

A user can close a window, stop a run from the CLI and reopen the last acknowledged draft. OwnCode can show which changes the user made, which came from the proposal and which actions remain uncertain. The user can remove the proposal while preserving later compatible edits. The original checkout, staged changes and branch stay untouched. Demonstrate this offline with the existing renderer. The Rune evaluation can use the same trace independently.

The practical benefit to test is whether someone can recover their own work and explain its status without inspecting a database, resetting Git or trusting a resumed agent. [T3 Code, OpenCode, VS Code, Codex and etcd](adr/0009-local-session-authority.md#alternatives-considered) informed the design. Their implementations do not establish product superiority. Test the workflow with people before making a switching claim.

**First trace.** One durable session, one draft, one synthetic run and two clients. No login, provider, original-file write, background charge or automatic continuation. Start with a separate staged change in a disposable repository. Let the proposal replace the threshold in `const canBook = seats > 1;` with 0. Rename the variable manually. Force a lost response and a restart. Stop the run from the other client before asking for the receipt again.

| Durable position | Draft revision | What both clients must eventually show |
| --- | --- | --- |
| 0 | 0 | Initial comparison base. |
| 1 | 1 | Proposal changes only the digit to 0. |
| 2 | 2 | User rename to `canReserve` committed. The response may be lost. |
| 3 | 2 | Run cancelled once. A delayed receipt for position 2 cannot remove this result. |
| 4 | 3 | Explicit user undo yields `const canReserve = seats > 1;`. The run stays cancelled. |

This is a minimal protocol fixture. Its initial state already contains the synthetic run. Further lifecycle events in production also consume cursor positions. Repeat with a manual edit to the **same digit**. Show both versions for review and make no change. In a separate trial restore an older archive and require a fresh view before any mutation.

**[Acceptance trace with exact expected bytes](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/acceptance-trace.csv).** This is a proposed oracle for future client tests. Each row describes the durable state after that step, even if the caller missed the reply. Hash only the synthetic UTF-8 draft field, without BOM or trailing newline. These public fixture hashes are for tests only. Never expose real draft fingerprints in diagnostics. The operation letters stand for stable opaque IDs. The overlap branch starts from main step 8. The restore branch starts after main step 10 using an archive captured at main step 1. Each branch runs in isolation. A, B and C identify distinct histories.

The synthetic run waits locally for user input with no tool or worker. In this trace `active` means the same cancellable local wait survives ordinary restart. A managed restore converts the archived wait into an inert interrupted baseline at the restored tail. A real invocation that lost its process must be marked interrupted or awaiting reconciliation. Never announce it as still running without evidence.

### What exists today

| Boundary | Current evidence | First implementation responsibility |
| --- | --- | --- |
| [Daemon](../crates/owncode-daemon/src/main.rs) and [runtime](../crates/owncode-runtime/src/lib.rs) | Health output, process lifetime and a runtime counter. The offline dependency inspection did not show Tokio's net feature for the daemon. | Acquire the profile, expose the real listener, authenticate both clients and supervise the writer. Verify the required features in each build target. |
| [Protocol](../crates/owncode-protocol/src/lib.rs) and [domain](../crates/owncode-core/src/lib.rs) | v1 handshake and health. Internal events include private reasoning, logs, tool output and floating-point cost estimates. | Define versioned request, receipt, snapshot, public event and error types. Keep core pure. Regenerate TypeScript through the existing export task after approval. |
| [Storage](../crates/owncode-storage/src/lib.rs) | Service identifier and errors. No live SQLite backend. | Make profile creation explicit. Own migrations, writer transactions, protected content, backups and recovery checks. |
| [Desktop example](../apps/desktop/src/app/Sample.tsx) and [CLI](../crates/owncode-cli/src/main.rs) | The sample holds component state. There is no shared recovery path. | Run one fixture through both clients. Keep renderer state replaceable and authentication native. |

The [experiments](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md) exercise proposed mechanisms in isolation. All product gates below remain open.

## 2. Ownership and trust

```mermaid
flowchart LR
    UI[Desktop view] --> Bridge[Native client]
    Bridge --> IPC[Local authenticated IPC]
    CLI[CLI] --> IPC
    IPC --> Gate[Daemon admission and policy]
    Gate --> Writer[Serialized storage worker]
    Writer --> DB[(SQLite WAL)]
    Writer --> Objects[Protected immutable revisions]
    Writer -->|After commit| Hints[Latest position hint]
    Hints --> IPC
    DB --> Reader[Short snapshot or suffix read]
    Reader --> IPC
    Gate -. Later approved operations .-> Effects[Effect supervisor]
    Effects -->|Evidence| Writer
```

Only the daemon opens live storage. A profile lock covers startup, migration, recovery, normal operation and shutdown. Keep the lock outside replaceable generations. Derive the lock and discovery location from stable user, profile and channel identities under private OS-owned paths. Publish fresh endpoint names per instance. Reject aliases or path substitutions that could give a second owner the same physical store. Continue to coordinate shared physical resources across profiles separately as specified in [§05](owncode-master-plan.md#p05).

1. The first caller tries to attach to a verified instance. A launcher may start a daemon when none exists. Competing daemons acquire the same OS lock exclusively. The winner validates the profile and activation phase before announcing readiness. Losers back off with jitter and a finite deadline. They never remove another owner's file or initialize a replacement database.
2. An owner can report starting, recovering, ready, read-only, draining or incompatible. Check the actual listener, storage and negotiated version. A local process reporting its own health cannot certify another instance. Doctor should return bounded, redacted component results even if one check stalls.
3. Authenticate both directions before returning session identity or content. [ADR-0010](adr/0010-local-ipc-trust.md) proposes verified OS peers and mutual TLS 1.3 with a protected native launch record, exact application protocol selection and explicit profile, channel, instance and credential-generation binding. Require a fresh handshake on reconnect. No downgrade or early data. Keep credentials out of JS, command lines, inherited environments, child handles and logs. The implementation and final crypto provider remain open.
4. Bind each connection to its verified principal and capabilities. Recheck session ownership, current policy, revocation, expiry and action scope on every request, replay, page and object read. A UI cannot supply its own principal. Compare the original authorization version inside every durable claim. Recheck queued disclosures before release. Drop streams on revocation. A PID is diagnostic information. The Windows test observed a launcher PID different from the connecting process.
5. Close stops one viewer. Stop targets one run. Quit All lists active work, requests cancellation and reports any pending cleanup. On actual service shutdown, stop new work, bound drains, finish or roll back the current local transaction, close handles and release the owner lock last. A surviving approved durable run stays within its original limits while detached. A daemon restart never implicitly restarts an interrupted tool or provider request.

| Platform | Endpoint and ownership requirements | Evidence still needed |
| --- | --- | --- |
| Windows x64 first | Private profile lock via an exclusive live handle. Local-only byte-mode named pipe, explicit DACL scoped to the correct logon and verified account. Use independently named, single-instance handles and reuse them across connections. The [narrow ACL trial](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/README.md#1-access-control-changes-listener-design) blocked same-name spares. Request only reviewed individual client rights. [Microsoft documents the overlap between generic write and pipe-instance creation](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights). Isolate [overlapped I/O](https://learn.microsoft.com/en-us/windows/win32/ipc/synchronous-and-overlapped-input-and-output) and drain cancelled operations. Review [Tokio server options](https://docs.rs/tokio/latest/tokio/net/windows/named_pipe/struct.ServerOptions.html) and any platform FFI. | Multi-process lock and pipe primitives worked in the lab. Test another user, elevation, another logon of this account, a busy endpoint, sleep and packaged upgrades. A second logon denied access gets profile-busy. It never starts a second writer. |
| Linux | Use a verified private [runtime directory](https://specifications.freedesktop.org/basedir/latest/) owned by the user, mode 0700, a short local socket path and verified [peer credentials](https://docs.rs/tokio/latest/tokio/net/struct.UnixStream.html). Validate owner, type and lock before stale socket cleanup. | Test missing runtime directory, long paths, concurrent graphical sessions and user logout on the target distributions. |
| macOS | Use an OS-provided private per-user location, socket ownership checks, supported peer credentials and verified access to the profile vault. | Exercise signed desktop plus independently launched CLI, sleep, fast user switching, sandbox boundaries and keychain prompts on physical hardware. |

No network fallback. Failure to verify a peer or a private endpoint leaves the profile unavailable for mutations. Local malware with the same user's privileges and arbitrary machine rollback are outside these guarantees. An unrestricted same-account child can independently acquire the native credential. Require [separate child isolation](daemon-ipc-security.md#qualification) for any launched tool.

## 3. IPC proposal

Negotiate a new incompatible session protocol, provisionally v2. Keep app SemVer, CLI JSON schema, IPC version, event payload version and database migrations independent. Leave v1 as a health fixture. Unsupported clients get upgrade guidance and no mutation capability. Do not start a second daemon against the same profile to work around incompatibility.

| Item | Meaning and validation |
| --- | --- |
| Instance, history, session | Rotate instance on launch. Preserve history across ordinary restarts and compatible migrations. Rotate history for every managed replacement, even the same archive restored twice. Validate the full scope before using a cursor. A backup ID identifies an archive. |
| Request ID and operation ID | New request ID per delivery. Stable opaque operation ID across retries. Scope receipts to the authenticated owner, profile, channel, history and session. Store the action, versioned digest and preconditions with the result. Keep a separate original effect identity across restores. |
| Revision, sequence and cursor | A draft revision guards one draft. A run sequence orders that run. A session cursor orders all durable public changes, including draft changes outside a run. Start at zero. Allocate the next position inside the commit. Use canonical nonnegative decimal strings on JSON boundaries, checked numeric ordering and signed 64-bit range for SQLite positions. Reject overflow before mutation. Timestamps are for display. |
| Command | Include the target, expected resource revision, operation ID, typed arguments and applicable expiry. Stop targets the immutable run ID and its lifecycle state. An unrelated draft edit cannot prevent cancellation. Bind decisions to the approval revision and exact action. Compute the digest from one versioned typed representation with stable field rules and exact text bytes. Exclude request IDs, transient credentials and send time. Never normalize source text implicitly. |
| Result | Return committed position, affected resource revision and recorded outcome or a typed refusal. A receipt is evidence for one operation. A client only moves its projection by applying a consistent snapshot or contiguous events. |
| Public event | Carry history, session, position, schema, kind, bounded safe fields and relevant revision references. Require run ID and sequence for run events. Use UTC for display. Keep raw provider output, private reasoning, credentials and source bytes outside the public log. A filtered reader must get a continuous authorized view or a reset. |

**Trial bounds.** One four-byte unsigned big-endian length followed by exactly that many UTF-8 JSON bytes. Apply [separate limits to TLS and admission](daemon-ipc-security.md). Allow 8 KiB for the typed binding after mutual authentication and the smaller of 1 MiB or the negotiated body limit after admission. Include the whole envelope. Reject zero and oversize before allocation. Validate depth, item counts, strings, integer ranges, duplicate keys, unsupported variants and unknown command fields. No compression in the first slice. Handle fragmented reads, multiple frames per read, mid-frame EOF, stalls and failed writes without accepting partial work.

Use a monotonic clock for in-process waits. Store absolute expiry and issuance context for durable decisions. Invalidate unconsumed approvals on service restart, restore, a backwards clock jump or ambiguous expiry after sleep. Ask again before any new dispatch. This does not release a reservation already associated with a possible external action.

Start qualification with eight authenticated connections, two in-progress handshakes, one coalesced position hint per subscription and an aggregate 4 MiB budget for queued frame bytes. Bound pending requests, decoded allocations and writer tasks separately. Reserve control capacity for Stop and health. Enforce monotonic handshake, incomplete-frame and blocked-write deadlines even on trickle input. Reject before admission when overloaded. If a write may already have committed, issue a status lookup on reconnect. A slow viewer can disconnect without blocking the writer. These limits need a real process-tree memory test.

**Minimum operations.** Negotiate and authenticate, inspect service readiness, attach and synchronize, read a protected revision in bounded pages, save a draft against its revision, look up an operation, stop a run, detach and explicitly request selective undo. Approval and settlement messages use synthetic fixtures only until their gate passes. Each client maps stable error codes to localized text. Distinguish version mismatch, authorization failure, history reset, stale revision, operation conflict, expired operation, overload, storage fault, missing key and uncertain outcome. A refusal must reveal no unrelated session data.

## 4. Recovery without a missing event

```mermaid
sequenceDiagram
    participant D as Desktop
    participant S as Daemon
    participant B as SQLite
    participant C as CLI
    D->>S: Save rename against revision 1, operation X
    S->>B: Commit revision 2, event 2 and receipt X
    B-->>S: Committed
    Note over D,S: Service exits before reply
    C->>S: Authenticate to restarted service
    C->>S: Stop the run
    S->>B: Commit cancellation and event 3
    S-->>C: Stopped at 3
    D->>S: Reauthenticate and look up X
    S-->>D: X committed at 2
    D->>S: Attach with complete view through 1
    S->>B: Read retained suffix through 3
    S-->>D: Save 2 then cancellation 3
    D->>S: Confirm application through 3
    Note over D,C: Same revision 2 and cancelled run
```

**Three distinct signals.** A pipe write means bytes entered a transport. A command receipt confirms the result of a specific local operation. An applied cursor means this client has a complete view through that position. If the client only remembers a number after a restart, request the full snapshot. Never advance a cursor based on a hint, a receipt or the highest event seen out of order.

1. Authenticate, authorize the session and subscribe to change hints **before** opening the short read. Bind the subscription to the active history. Cancel the old stream on reset. Tag pages with a fresh synchronization ID so late fragments cannot overwrite a newer view.
2. In one SQLite read transaction obtain the active history, session projection, relevant revisions, authoritative tail W and retention floor F. F is the last discarded position. A complete client view at C may resume only if the history matches and F ≤ C ≤ W. Verify every position from C + 1 through W. If the prefix is invalid, a gap exists or data is unsupported, discard the partial result. Use a compatible snapshot or show upgrade guidance.
3. Start with a suffix limit of 128 events and 1 MiB of encoded data including the envelope, reduced by the negotiated limit. Check both before building an oversized response. When exceeded, return a small snapshot manifest at W with bounded immutable pages. Pin required revisions before releasing the read. Never stream an open transaction. Apply a finite byte and lifetime quota to pins. Interrupted, invalid, revoked or expired transfers discard their staging view and resynchronize.
4. Verify identity, page order, lengths and protected digests. Atomically replace the local projection only when the required view is complete. Preserve unsent text separately. Fetch long history and additional artifacts lazily by stable references. Only then acknowledge W. A fresh snapshot replaces a prefix. It cannot fill a gap in the edit ancestry required for selective undo.
5. Re-read the authoritative tail after delivery. Fetch contiguous events strictly after the applied position through that new bound. Coalesce hints by maximum position within the same history. Ignore exact duplicate events already applied. Reset on conflicting duplicates or missing ranges. A [bounded broadcast channel can drop older messages](https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html). Recheck on lag, focus, reconnect and a bounded heartbeat while attached, even if the **last** wakeup disappeared. No polling per inactive session.
6. Bound catch-up attempts and retained bytes. If the writer continuously outruns a viewer, coalesce replaceable progress, fall back to a fresh snapshot and surface delayed synchronization. Allow Stop through a separate bounded control path. Never silently present stale state as current or advance an acknowledgement just to discard a backlog.

The [forced interleavings](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md#3-snapshot-delivery-and-checkpointing) show why both the read transaction and final check are necessary. In the production test, drop the last notification permanently, leave the session quiet and measure the time until both clients converge.

## 5. Data and commit contract

Use one local database per profile and channel. Keep authoritative commits in WAL with [FULL synchronization](https://www.sqlite.org/pragma.html#pragma_synchronous). Verify actual settings, engine version, compile options, schema, migration checksums, application identity and [the WAL reset fix](https://sqlite.org/wal.html) against the packaged engine. Only explicit profile creation may create a store. Verify expected metadata before changing an existing database or running migrations. Newer incompatible or missing data enters recovery without writes.

**Storage worker.** Start the Rust comparison with a dedicated thread owning one [rusqlite connection](https://docs.rs/rusqlite/latest/rusqlite/struct.Connection.html) and its [backup API](https://docs.rs/rusqlite/latest/rusqlite/backup/index.html). Compare a bounded wrapper with [tokio-rusqlite](https://docs.rs/tokio-rusqlite/latest/tokio_rusqlite/) and [SQLx SQLite](https://docs.rs/sqlx/latest/sqlx/sqlite/struct.SqliteConnection.html) on the same workload. Compare queue cancellation, supported backup and checkpoint access, actual SQLite patch level, dependency footprint, cold start, idle memory, build compatibility and error fidelity. Test a system engine and a pinned bundled engine before choosing. No crate selection or dependency change is part of this plan.

Enable and verify [foreign keys](https://sqlite.org/foreignkeys.html) outside transactions on every connection. Set a bounded busy timeout and end-to-end command deadline. Keep read connections few and query-only. Start writes with [immediate transactions](https://www.sqlite.org/lang_transaction.html) and use conditional updates against current revisions. On a stale [WAL snapshot](https://sqlite.org/isolation.html) release the read and re-evaluate with fresh state. Never turn an optimistic conflict into a forced overwrite. Avoid waiting for clients, credentials, filesystem content preparation or provider responses inside a transaction.

| Data | Invariants and access path |
| --- | --- |
| Profile and session | One active history. Each session stores tail, retention floor and current projection including run and draft references. Check 0 ≤ floor ≤ tail. Enforce scope with composite keys and references. Order session lists by last activity and stable ID. |
| Public event suffix | Unique session and cursor within the active history. Unique run and sequence where applicable. Store durable changes in the same transaction as the projection. Seek by session and cursor. Prune a contiguous prefix and advance its floor atomically. Never derive the next cursor from retained events. |
| Draft and revision | Conditional head update. Unique draft and revision, parent, actor, exact byte spans, previous and resulting protected references, digests and expiry. Keep the authorized edit chain independent of replay retention. |
| Command receipt | Unique scoped operation ID. Store versioned request digest, decision, resulting position and revision. Use a numeric historical position independent of replay rows. No cascading deletion or mandatory reference to a disposable event. Index pending operations separately. |
| Run and decision | Run lifecycle, terminal reason and effect settlement are distinct. One terminal transition per run, one winning decision per approval revision and one consumption of a grant. Decisions bind the action, caller, resource, revision and expiry. |
| Effects and accounting | Original operation identity, reservation, connection revision, status, vendor request reference and settlement evidence. Check integer subunits, currency, price version, overflow and nonnegative constraints. Distinguish cumulative readings from incremental charges. Index unresolved effects and enforce scoped receipt uniqueness. |

**A local save** follows this order.

1. Authenticate, validate the typed request and recheck authority. A matching committed operation returns its prior outcome even if a later edit changed the head. A changed digest fails. Reject an expired mutation or superseded history. An authorized read-only lookup may still describe an existing receipt. A previously rejected operation never becomes an approval.
2. Validate the base and prepare protected immutable bytes outside the transaction. Prefer an encrypted value in the same database transaction for the small fixture if the size budget allows. For separate objects, prepare a private staged file, authenticate its contents, synchronize it and publish it durably under an immutable opaque ID before committing a reference. Pin it against collection. Prove platform-specific durability. Missing keys or invalid objects block the save. No success on a partial write.
3. In the single writer recheck access, identity, prior receipt, expiry and expected head. Commit the revision, head, safe event, next cursor, projection and receipt together. Return only after commit. Publish the hint afterward. A concurrent duplicate that already won leaves the unused staged object eligible for safe collection.
4. If the commit result is uncertain, reopen and look up the **same** operation. Never synthesize a new operation ID to escape uncertainty. A confirmed absence permits resubmission of the same local edit only while all original conditions remain valid. External effects follow the stronger rule below.
5. On quota, I/O or integrity failure report the original cause and inspect transaction state before rollback. Stop new effects, keep the last verified view, offer protected recovery or export and show pending edits. Only collect orphaned bytes after checking active references, in-flight pins, undo retention, verified backups and unresolved operations. A broken revision chain requires comparison.

**Retention trap.** In the [receipt experiment](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md#4-races-and-log-retention), deleting receipts with replay events allowed all 256 old operations to run again. Keep compact identities and digests separate for the lifetime of an admissible operation. Do not expire random IDs using an ordered floor. For the first slice retain compact guards while the session accepts operations, apply quotas, and reject writes before storage exhaustion. Closing or deleting a session revokes its mutation namespace permanently. Never reuse session IDs. Remove user content according to the [retention policy](owncode-master-plan.md#p06) and disclose minimal unresolved accounting records. Do not retain text in receipts.

**Work limits.** Use cursor pagination. Monitor writer queue age, transaction latency, longest reader, WAL bytes and checkpoint progress. Run bounded passive checkpoints outside critical interactions. Investigate a pinned reader before retrying. Escalate to write pause before exhausting disk. Test a 16-item or 25 ms maximum group for replaceable progress, whichever comes first. Flush or supersede it at a durable transition. User saves, Stop, decisions, reservations, failures and final results do not wait for a batch. The [local timings](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md#8-local-write-and-query-costs) exclude queue wait and encryption.

## 6. Stopping, spending and restoring

**The first proof has no real dispatch.** Exercise the following contract with synthetic markers before connecting a billable or write-capable adapter.

| Point | Required behavior |
| --- | --- |
| Waiting for permission | Only the first valid conditional decision wins. A denial, timeout, policy change or Stop invalidates unused grants. Disconnect cannot imply consent. A durable run waiting for a decision may wait only until its original deadline. |
| Before dispatch | In one transaction validate the decision, reserve the full amount against every relevant limit, record intent and claim the right to dispatch once, append the public event and receipt. Stop and dispatch claim compete under the same writer. A claim that loses must never send. Recheck current authorization before the actual call. |
| In flight or lost response | An interrupted dispatch may have succeeded. Hold the reservation, block automatic retry and show unresolved status. Reconcile using authorized provider status, a reliable local receipt or independent evidence. If no reliable lookup exists, keep the uncertainty visible. An empty local result cannot authorize a repeat. |
| Stop or completion | Stop requests cancellation, revokes unused permissions and bounds cleanup. Preserve the first terminal result by conditional update. Separate cancelled, failed, turn limit and budget limit. A late receipt can settle an effect without changing the terminal state. Acknowledging Stop locally does not guarantee a remote action was prevented. |
| Settlement | Record verified usage, release only the justified remainder, update status and append the event atomically. A duplicate vendor result cannot charge twice. Never invent zero usage for missing information or reset an unresolved reservation when the date changes. |

**Backup and managed restore.** Restore must have exclusive ownership. Pause effects and collection, freeze the committed generation, pin its referenced objects and capture an [online backup](https://www.sqlite.org/backup.html) with an authenticated manifest. Record application identity, schema, object digests, bounds, source history, tail positions and key references. Verify that a restore can actually decrypt the protected content before switching. Never copy a live main database file alone.

1. Keep the last good generation and its later effect and revocation evidence. Write a protected activation record outside the replaceable database naming old and candidate generations, phase and expected manifest identity. Reject stale commands and disconnect streams before activation.
2. Build a private same-volume candidate. Validate archive paths, expansion, authenticity, required tables, schema, references, integrity, foreign keys, projection consistency and protected bytes. An empty database may pass integrity checks. A portable import only copies permitted inert records into a fresh scope.
3. Assign a new history on each activation. Materialize a coherent baseline per session at its verified tail. A simple first implementation can set the replay floor to that tail and start a fresh suffix there. Preserve validated draft ancestry separately. Remove runnable authority, invalidate old approvals and quarantine pending effects. Never relabel a prior operation as newly authorized.
4. Checkpoint and close the candidate, synchronize its files and manifest and replace the active pointer under the owner lock. Verify the selected generation and complete the activation record. Startup while preparing must inspect **both** pointer and phase. If still old, verify and abort or restart preparation. If new, verify and finish the activation. Any ambiguity keeps writes and dispatch blocked. Do not choose by timestamp.
5. Compare all later evidence with the restored ledger. Preserve real effect IDs, subsequent charges, reservations and revocations. If a trustworthy comparison is impossible, show unknown exposure and keep automatic or capped activity blocked. Require a fresh authorized session and an explicit comparison for detached edits. A managed restore cannot roll back an external action or detect arbitrary replacement of all local state.

The [activation experiments](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md#5-abrupt-process-exits) found a valid new pointer with the old preparing phase in all three exits at that boundary. Qualify actual power loss and directory durability separately per OS.

## 7. What the user sees

| Situation | UI and CLI contract |
| --- | --- |
| Local edit pending | Show that this copy exists only in this client. Preserve it while the client lives. Before deliberate close, offer to wait, copy safely or discard explicitly. A forced client exit can lose these bytes. |
| Save confirmed | Show the last saved revision and location in the private draft. Update only if the receipt matches that edit. A later unsent edit remains pending. A private save never means the project file changed. |
| Lost response or connection | Keep the last known view, show reconnection and look up the operation. Preserve current text separately. Do not claim a save failed or retry a tool automatically. |
| Other client edited or stopped | Show the winning revision and final state. Open a comparison for the local edit. A cancelled run still permits an explicit new manual draft revision. |
| Restored or incomplete history | Identify the restored point and any unknown later work. Offer comparison against the detached version. Disable decisions from the old view. |
| Effect unresolved | Explain the possible charge or external change and what evidence is missing. Keep it separate from local cancellation. |
| Storage full, vault locked or object unavailable | Show the last verified version and a recovery action. Never overwrite the original, downgrade to plaintext or silently start a fresh profile. |

For selective undo, verify the complete authenticated revision chain, transform the original byte interval across each recorded edit, check the current digest and exact bytes, preview and commit a new revision against the current head. Preserve insertions at the edges. Block ambiguous spans, overlap and missing ancestry. Duplicate lines must never be located by text search alone. Rehearse keyboard-only operation, screen-reader announcements and both English and Brazilian Portuguese from the same stable state codes. Keep all repository source strings in the localization system during implementation.

**Temporary sessions are separate.** No durable text, revision history, cross-client recovery or file writes. End on disconnect. Screen out content before logging, persistence, backup or search. Disclose permitted minimal accounting separately. The [WAL marker test](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md#6-storage-faults-and-privacy) rules out a strategy based on deleting private content later.

<a id="qualification"></a>
## 8. Delivery order and acceptance

Each row below needs evidence from the real product. Keep [the Windows lab](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md) as an independent reference. Record the build, OS, packaged engine, profile mode, execution counts, first failure and redacted traces. Never record prompt text, code, credentials or raw IPC bodies in support logs.

| Order | Owner and scope | Required proof before advancing |
| --- | --- | --- |
| 1 | Protocol and QA, before M04 | Review and freeze the proposed [acceptance trace](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/acceptance-trace.csv), revision bytes, error codes and English/Portuguese states. Include a lost reply, a late receipt, invalid history, partial snapshot, duplicate, gap and unsupported version. Rust and generated clients agree at large integer boundaries. |
| 2 | M04, runtime and platform | Require the [offline IPC security checks](daemon-ipc-security.md#qualification). Launch competing real daemons against one profile. Verify exactly one owner, readiness, clean handoff, authenticated CLI and desktop, revoked and wrong-channel access denied, bounded reads and writes, working Stop while another client stalls and no leaked child handle. |
| 3 | M05, storage | Verify settings on each connection, migrations, vault failure, immutable revisions, idempotent saves and full-log compaction. Repeat the 256-operation counterexample and cut before and after each storage boundary. No lost acknowledged save, duplicate effect or stale overwrite. |
| 4 | M04 plus M05, offline integration | Run the first trace on two real clients. Kill the writer before commit and after commit before reply. Race 64 pairs of saves, lose the last wakeup and reconnect after pruning. Require identical bytes, one receipt per winning operation, one terminal state and no regression on late receipt. |
| 5 | A01–A03, desktop and CLI | Restart each process independently. Test close, forced exit, Stop, Quit All, interrupted transfer, stalled peer, no network, sleep, recovery with unsent changes, different languages and assistive technology. Compare visible states and underlying revision digests. |
| 6 | D4 and M05, backup and fault recovery | Repeat all 17 cuts, restore the same archive twice and test an older archive after newer spending. Exercise corrupted metadata, missing objects and keys, quota, access loss, forced power interruption on disposable hardware and newer schema refusal. No stale command or grant accepted. Unknown exposure blocks spending. |
| 7 | A08–A09 rehearsal and product research | Repeat the 64 byte-span cases, extend to multiple edits and interrupted object creation. Verify working bytes, Git index, staged listing and branch unchanged. Have participants recover a draft, identify unsaved text, undo only the proposal and explain a blocked overlap without help. |
| 8 | Performance and release | Compare supported engine and driver candidates on the reference hardware. Test after 30 cold and warm startup samples per scenario and five memory launches. Measure attach, save, catch-up, Stop, queue age, WAL and process-tree memory with 1, 2 and 8 clients, 30 and 100 deltas/s, including a stalled subscriber. Publish median, p95, peak and failures. Keep the idle daemon below 15 MiB and the existing desktop and CPU budgets. Qualify platforms separately. |

**Next implementation unit after approval.** Turn the reviewed contract and expected results in row 1 into executable compatibility tests. Then combine a real local listener and a single authoritative draft transaction behind it. Keep all external effects disabled until their own gates pass. Windows x64 is the first release target. Linux and macOS remain unqualified until their platform suites run. A green offline trace does not certify account login, payments, export, Apply or any renderer migration.
