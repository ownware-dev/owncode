# Daemon and local IPC security plan

**Proposed · 16 December 2026 · M04, M05 and the offline session proof**

[Master plan](owncode-master-plan.md#p05) · [Recoverable session](recoverable-session.md) · [ADR-0010 and project comparisons](adr/0010-local-ipc-trust.md) · [Windows evidence](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/README.md) · [Qualification](#qualification) · [Agent and worker isolation](agent-isolation.md)

## 1. What has to be true

A beginner opens the desktop, then runs the CLI later. Both attach to the same verified local service without a password prompt, manual certificate setup or a listening network port. Either client can recover the authorized draft and stop its run. Opening another workspace, changing channel or restoring a backup cannot transfer an approval. A process started to report a version receives no access to the profile.

**Release boundary.** The first proof uses an offline synthetic run. It needs no arbitrary executable, real provider, Git mutation, installation, update, original-file write or general-purpose command endpoint. Keep those actions unavailable. Independently verify the controls for each later capability.

| Asset or caller | Boundary | Failure to prevent |
| --- | --- | --- |
| Desktop view, file text, tool output, links and model suggestions | Untrusted input to a typed native bridge | Text, markup, an extra window or an imported command gaining native privileges |
| Desktop native host and CLI | Same local account and generation, each with an authenticated connection | A self-declared client name acquiring a different role or reading another session |
| Daemon and private profile | Sole live storage owner, ordinary OS privileges | Competing owners, unauthorized reads, weaker fallback or reuse of an older approval |
| Helper, connector, hook and tool | One delegated operation with independently enforced access | Reopening the bootstrap, database, vault, pipe, project or network outside its assignment |
| Same-account unrestricted software, administrator or compromised OS | Outside the local account trust guarantee | Promising application isolation that a per-user file, TLS certificate or keyring cannot provide |

A malicious program already running with the user's unrestricted authority may access the same user resources. **OwnCode must still contain the processes it launches.** If a helper cannot run within the declared boundary, refuse the capability and explain the limitation. An unrestricted same-user CLI remains a trusted local application with those account privileges. Never describe the shared client credential as proof of the official CLI binary.

### Current gaps

* [Daemon startup](../crates/owncode-daemon/src/main.rs) computes a local health value and waits. The [v1 handshake](../crates/owncode-protocol/src/lib.rs) contains version and client-provided labels. There is no authenticated listener today. Treat this work as a pre-implementation design.
* [The desktop](../apps/desktop/src-tauri/src/lib.rs) currently registers three metadata commands. Its [build script](../apps/desktop/src-tauri/build.rs) uses default generation. The [main-window capability](../apps/desktop/src-tauri/capabilities/default.json) alone does not establish the future scope of custom commands. [Tauri documents their default availability](https://v2.tauri.app/security/capabilities/). Define the command manifest and per-window permissions before adding sensitive commands.
* [Doctor](../crates/owncode-cli/src/main.rs) now discovers third-party tool paths without invoking them. The subsequent [host capability check](../crates/owncode-launcher/src/launcher.rs) can run a sibling MXC helper. The [bridge](../crates/owncode-launcher/src/windows/mxc_bridge.rs) checks file presence during discovery. Require verified identity and explicit active diagnostics before execution. Validate zero child launches for passive diagnostics even with a helper installed. See the [working-tree review](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/README.md#what-still-blocks-confidence).

## 2. Connection lifecycle

```mermaid
sequenceDiagram
    participant C as Native desktop or CLI
    participant R as Private launch record
    participant D as Profile owner
    participant W as Storage writer
    D->>D: Acquire profile lock and verify local state
    D->>D: Prepare endpoints and fresh credentials
    D->>R: Publish one complete protected generation
    C->>R: Read and validate owner, scope and generation
    C->>D: Open local endpoint and verify peer
    D->>D: Check connected OS identity
    C->>D: Request mutual TLS with exact application protocol
    D-->>C: Verify both credentials and negotiated protocol
    C->>D: Bind intended profile, channel and instance
    D-->>C: New connection with minimal rights
    C->>D: Request access to one session
    D->>W: Check ownership and current authorization version
    W-->>D: Authorized projection or refusal
    D-->>C: Bounded response
```

### Keep five lifetimes distinct

| Identity | Changes when | Meaning after a change |
| --- | --- | --- |
| Physical profile and channel | User selects or creates another scope | Use a separate owner lock, vault namespace, private directory and endpoint set. |
| Daemon instance | Process starts | Reconnect through fresh discovery. No old transport secret survives as authority. |
| Credential generation | Startup, planned renewal, emergency invalidation or managed activation | Force a new authenticated channel. The daemon may still be the same process. |
| Session history | Restore, import or destructive replacement | Apply [ADR-0008](adr/0008-session-history-after-restore.md). A normal process restart does not reset the draft. |
| Authorization version | Revocation, regrant, trust or policy change for the relevant resource | Invalidate queued rights, dialogs, handles to protected pages and deliveries. A later grant gets a new version. |

A transport connection also has a fresh opaque identifier. It is never a durable principal. A receipt can survive reconnection in the same history. Looking it up still requires current access. A credential generation change cannot clear costs or authorize an old command.

### Start and discover

1. Resolve the intended installation, channel and physical profile through trusted native configuration. Never take an endpoint, certificate path, daemon binary or profile root directly from project files, renderer requests, deep links, shell output or workspace-controlled environment variables.
2. Try verified attachment. Start a daemon only when appropriate through a trusted absolute installation path. Competing launchers race for the same exclusive OS lock outside replaceable database generations. Keep that lock until the last live store handle closes. Inaccessible or occupied means busy or unavailable. No deleting another owner's endpoint, second writer or automatic profile recreation.
3. Validate the active generation and recovery phase. A recovering owner can expose narrowly scoped authenticated readiness. No sessions or mutations before checks pass. Create endpoints before publishing. Put the launch record in a private runtime location outside repositories, logs, backups and synced settings. Separate durable account-owned storage from short-lived logon-specific material.
4. In one bounded, versioned record include application identity, profile, channel, instance, credential generation, supported protocol, endpoint set, expiry, launch trust anchor, expected server identity and a client membership credential. Include all meaningful fields inside protection. Use fresh unguessable names, an explicit private ACL at creation, checked owner, directory and object type, and a same-directory atomic publication. Reject links, substituted parents, unexpected inheritance, incomplete data, duplicate fields and oversized records. Validate opened handles. Never deserialize untrusted executable paths.
5. On Windows use user-scoped [DPAPI](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) for this short-lived record with UI disabled and expected app/profile/channel context from the caller. A public context binds the record to its intended use and adds no secrecy. Verify the decoded identities, certificate material and live peer independently. Never use machine-wide protection. A protected record is still readable by ordinary same-account software as the [child test](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/README.md#2-a-child-can-reopen-what-it-never-inherited) demonstrates.
6. If discovery races a rotation, discard all partial state and read the protected record again once under a bounded deadline. If the generation is unchanged and verification failed, stop. Never enroll a peer automatically, trust the first answer, disable certificate checks, downgrade to v1, switch channels or try TCP. Keep the last verified draft and detached edits visible under the [recovery rules](recoverable-session.md).

### Platform transports

**Windows x64.** Create independently named local-only byte pipes, one live instance per name, exclusive first creation and a fixed pool. Reuse each handle by disconnecting and listening again. Keep the handle alive while its name is published. A failed handle is replaced under a fresh name and an updated protected record. A client encountering a stale name must authenticate the new generation from scratch. No name is itself a credential.

* Require a non-elevated owner, account owner SID, a narrowly scoped explicit logon SID DACL and remote-client rejection. Account SID and logon SID in two independent allow entries would grant their union. Check account identity separately. A second logon with no access sees a busy profile. Do not create a second database writer.
* The [Windows access trials](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/README.md#1-access-control-changes-listener-design) used individual read-data, write-data, read-attributes, read-control and synchronize rights. The narrower mask blocked both the intended client and same-name spare creation. Adding read-attributes admitted the client while still blocking another server. [Generic write includes a pipe-instance creation right](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights). Do not broaden permissions to satisfy a library default.
* Verify the connected pipe's owner and complete DACL before sending TLS bytes. Reject an absent or unexpectedly permissive ACL. Explicitly request identification quality of service. Read only a bounded initial transport fragment before checking the connected client's user, logon, session, integrity and elevation. Never trust the parent PID. Review [Tailscale's checks](https://github.com/tailscale/tailscale/blob/ae1087cf61604eb266c60bb522fa688a9b90e78e/safesocket/pipe_windows.go#L23-L100) when defining supported ACL shapes.
* Perform the [Windows identity check](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-impersonatenamedpipeclient) in a dedicated synchronous OS boundary. No await, file I/O, callback, user code or privilege-bearing action during impersonation. Copy only necessary claims and revert on all paths. If [reversion fails](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-reverttoself), end the process safely. An unavailable or anonymous identity cannot pass.
* [Tokio 1.54.2](https://github.com/tokio-rs/tokio/blob/tokio-1.54.2/tokio/src/net/windows/named_pipe.rs#L2546-L2565) requests generic rights through its normal client options. Evaluate a narrow platform module that creates a non-inheritable overlapped handle with explicit rights and transfers sole ownership through the [documented handle boundary](https://github.com/tokio-rs/tokio/blob/tokio-1.54.2/tokio/src/net/windows/named_pipe.rs#L993-L1015). Verify runtime registration, cancellation completion, exactly one close and no I/O on a reused handle. Keep OS FFI isolated and reviewed. The synchronous fixture does not qualify this adapter.

**Linux.** Require a verified user-owned 0700 [runtime directory](https://specifications.freedesktop.org/basedir/latest/), short private filesystem socket names, 0600 records and [peer credentials](https://man7.org/linux/man-pages/man7/unix.7.html) on both sides. Use close-on-exec at creation. Reject unverified paths, abstract namespace as a permissions substitute, unsafe stale cleanup and path truncation. [VS Code's socket path handling](https://github.com/microsoft/vscode/blob/57c8e4c19bd9b412a4f236a03f982a9be5e3700c/src/vs/base/parts/ipc/node/ipc.net.ts#L736-L781) illustrates length constraints. A desktop and CLI with incompatible session contexts must get an explicit refusal. No global temporary-directory fallback.

**macOS.** Use the verified private per-user runtime path, short socket names and native peer credentials. Evaluate [signed XPC peer requirements](https://developer.apple.com/documentation/xpc/xpc_connection_set_peer_code_signing_requirement%28_%3A_%3A%29) for packaged clients if stronger binary identity is required. Validate the separately installed CLI, signing identity, Keychain and [sandbox entitlements](https://developer.apple.com/documentation/security/app-sandbox). Gate any XPC variant on the same application-level authorization tests. Neither Unix platform is qualified yet.

## 3. Authentication candidate and admission limits

Use the TLS byte stream directly over a pipe or Unix socket. No HTTP endpoint, loopback port, DNS query, public certificate service or browser-visible cookie is required. Compare against an OS-only transport for measurement. Shipping a weaker fallback requires a new decision. **The proposed mTLS design verifies possession of a launch credential. It cannot distinguish unrestricted programs that share that credential.**

1. Create a fresh private issuer for each credential generation. Issue exactly one server identity and one native membership identity with separate private keys, short validity, appropriate extended key usage and a fixed local DNS-format subject alternative name such as `owncode.invalid`. Destroy the issuing private key after issuance. Keep the server key in daemon memory. Share only the membership credential through the protected record. No system trust store changes or plaintext key files.
2. Require [TLS 1.3](https://www.rfc-editor.org/rfc/rfc8446.html) and normal chain, usage, time and [service identity checks](https://www.rfc-editor.org/rfc/rfc9525.html) against that generation's sole trust anchor. Check expected leaf identity on each side in addition to chain validation. Reject anonymous clients, role reversal, stale keys and missing or different [ALPN](https://www.rfc-editor.org/rfc/rfc7301) selection. The candidate v2 identifier is `owncode-ipc/2`. TLS success alone allowed a missing or mismatched ALPN in the lab.
3. Require a full handshake with fresh transport challenges. Disable early data, tickets and resumption on both ends. Do not build a second custom challenge algorithm. After authentication, exchange one typed binding inside the protected channel. Verify the caller's intended profile, channel, instance, credential generation, negotiated version, capabilities and bounds against local state. The daemon answers with the agreed intersection and a new connection identity. No session list, health details or draft content before admission.
4. Rotate before expiry using a protected replacement. Initial trial policy is at most 24 hours per generation, renew before the last hour and bound established connections to the same expiry. Force reauthentication on replacement, managed restore and suspected exposure. Disconnect obsolete streams and invalidate pending native handles. Reject clock ambiguity on sensitive actions. Retain durable drafts and receipts independently. A compromised same-user context needs OS-level containment before reopening. Rotation alone cannot exclude it.
5. Evaluate [rustls with mandatory client verification](https://docs.rs/rustls/latest/rustls/server/struct.WebPkiClientVerifier.html), [disabled client resumption](https://docs.rs/rustls/latest/rustls/client/struct.Resumption.html), explicitly configured [server defaults](https://docs.rs/rustls/latest/rustls/server/struct.ServerConfig.html) and a reviewed certificate generator such as [rcgen](https://docs.rs/rcgen/latest/rcgen/). Compare supported [crypto providers](https://docs.rs/rustls/latest/rustls/crypto/index.html) for no-AVX2 hardware, build footprint and native dependencies. Do not silently enable a heavy compiler toolchain. Do not disable certificate verification to make a test pass. No dependency selection is final.

**Initial resource limits for qualification.** These are proposed test inputs pending measurements in the actual product. Keep parser, crypto and decoded memory counters separate from queued bytes. Apply admission controls before expensive work.

| Stage | Starting limit | Required response |
| --- | --- | --- |
| Discovery | One bounded record up to 64 KiB, one refresh on generation change | Reject ambiguous records and missing prerequisites. Back off under a launch deadline. |
| Transport | Eight admitted connections plus at most two extra handshake slots per profile | Precreate bounded resources. Refuse excess work. A reconnect cannot consume a live client's Stop capacity. Measure with all slots occupied. |
| TLS | Two concurrent handshakes, 32 KiB cumulative handshake traffic per connection and 3 s absolute deadline | Bound incomplete reads and certificate chains. Include pending accepts and unverified clients in the budget. Close on exhaustion even during trickled input. |
| Binding | One message each way up to 8 KiB, 1 s post-handshake deadline | Reject unknown mandatory fields, duplicate keys and invalid scope. Do not allocate the session parser prematurely. |
| Admitted IPC | 1 MiB negotiated body ceiling, 4 MiB aggregate queued frame bytes, bounded decoded objects and outstanding requests | Keep [session framing and flow control](recoverable-session.md) inside TLS. Bound write stalls and page pins. Drop slow viewers and resynchronize. |
| Control | Reserve scheduling and byte capacity per admitted connection for Stop and essential responses | A large response cannot occupy the writer. Chunk large artifacts, cap uninterrupted output and test head-of-line blocking on one stream. |

If an application deadline expires after a local commit may have occurred, look up the same operation after a fresh authorized attachment. Avoid retry loops on authentication failures. Apply bounded per-profile failure counters and rate limits. Do not let unauthenticated traffic revoke valid connections or indefinitely lock the profile. Report transport capacity, timeouts and reason classes without identifying other sessions.

## 4. Authority in the daemon

A connection starts without a selected session. The native layer derives identity from the verified connection. The daemon resolves all handles under that identity. A requested role, scope, object ID, receipt, cursor, filesystem path or prompt requires independent verification. Default to denial for an unknown operation or scope.

| Action | Required facts above authenticated membership | Explicit restriction |
| --- | --- | --- |
| Read readiness | Allowed service status for this profile and channel | No session title, arbitrary environment values or provider details. |
| Attach, resume or fetch a page | Current owner, session, history, read capability, authorization version and valid bounded range | Recheck before each disclosure. A pin preserves data lifetime only. |
| Look up a receipt | Same owner and session scope, current access to the operation and history | A stored receipt cannot restore permission, disclose full arguments or move the applied cursor. |
| Save a private edit | Draft scope, current base, exact operation identity, action permission and relevant policy version | A duplicate needs fresh authorization. A stale edit is detached for comparison. |
| Remove a suggestion | All edit checks, exact protected ancestry, reviewed inverse and current confirmation | Refuse overlap, missing bytes, changed base or a stale preview. |
| Stop | Verified authority over that run and current authorization to cancel | Target a concrete run. A later draft revision does not block Stop. No permission to start a new run follows. |
| Approve an external action | Outside the offline proof. Later require exact resource, action digest, cost, caller, expiry, trust, expected version and a single-use decision | No blanket consent on reconnect or approval by a child, rendered document or previous connection. |
| Start a tool, send a provider request, export, install or update | No capability in this offline slice | No generic shell, file RPC, database query, raw IPC forwarding or provider proxy. |

### Revocation before and after a claim

```mermaid
flowchart TD
    Q[Receive authenticated request] --> P[Validate scope and prepare outside writer]
    P --> T[Begin serialized claim]
    T --> V{Current authority and version match?}
    V -->|No| X[Refuse and invalidate stale work]
    V -->|Yes| C[Commit permitted state and receipt]
    C --> R[Return result only if still authorized]
    C -. Later external integration .-> F[Recheck before dispatch]
    F --> U[Reconcile any uncertain outcome]
```

* Use one serialized authority source with a durable monotonic version for each relevant policy scope. Every revoke, regrant and trust change advances its version. Capture the applicable versions on admission. A prepared action must present the original versions, even if permission currently appears enabled again. Invalidate all derived rights on history replacement.
* Serialize the check and claim with revocation. Re-read the current authorization, principal, resource, decision, policy versions, limits and expected state inside the same transaction as the mutation or dispatch claim. Also protect session issuance against concurrent revocation. [The ordering experiment](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/README.md#4-revocation-and-offline-permissions) reproduced stale claims even with a separate last-minute check.
* For protected output, purge queued pages, invalidate subscriptions and recheck authorization before handing each bounded chunk to the transport. Serialize release with revocation using a short per-connection decision. Do not hold the database transaction during I/O. Bytes already released may be in flight and cannot be recalled. A fresh connection starts with no inherited grants.
* A revocation that wins prevents a later claim. A claim that wins may already have produced an effect. Stop any remaining work where possible. Reconcile uncertainty and keep reservations under [the effect contract](recoverable-session.md). Never translate an interrupted reply or process exit into rollback of an external action.
* Release authority is independent of launch credential validity. Closing a connection ends its live grants. A new connection with the same shared membership credential may reapply for ordinary account permissions. Durable per-device revocation would require distinct enrollment and a different trust model.

## 5. Renderer, CLI and child processes

**Desktop.** Keep the launch record, keys, raw pipe, vault, operation ledger and native resource handles outside JS. Expose typed methods with a command manifest, minimum permissions, a specific bundled window or webview and native argument validation. Refuse remote origins, unknown frames, unexpected navigation, arbitrary opener targets and renderer-specified executables. Restrict bridge methods by the native window's actual lifecycle. Invalidate handles on navigation or closure. A primary view can still call whatever rights it received. Reserve irreversible confirmation for a trusted native surface that displays the daemon's exact reviewed action. Follow [Tauri capabilities](https://v2.tauri.app/security/capabilities/) and the [Electron guidance on validating IPC senders](https://www.electronjs.org/docs/latest/tutorial/security). Apply the same authority rules to a future Rune front end.

**CLI and doctor.** Keep metadata-only diagnostics available when the daemon is offline. Distinguish local build information from authenticated service health. Version discovery should first inspect installation metadata. For an approved executable probe use a verified absolute path and identity, a neutral private working directory, fixed arguments, no shell and a fresh environment. Do not run arbitrary workspace programs during discovery. Bound concurrent probes, deadline, output bytes and cleanup. Treat stdout and stderr as untrusted data, strip terminal control sequences, redact and report partial results. A timeout, cancellation, forced termination, truncated response or invalid format overrides a nominal exit code. Never turn a tool version string into authorization.

**Children.** Derive a positive list of required variables per connector. Never copy the complete daemon environment. Remove credential, proxy, loader, tracing, home and tool configuration variables by default. Add back only reviewed necessities for the chosen mode. Preserve official CLI authentication boundaries. Never read another CLI's private token files. If an official client requires access that conflicts with the promised boundary, disclose that limitation and keep the incompatible operation disabled.

**S6 evidence update.** [ADR-0011](adr/0011-agent-execution-boundaries.md) proposes a fresh identity per independent disposable task. [The AppContainer study](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/README.md) completed a positive workload, denied synthetic private reads and detected residual data when a profile was reused. Check the effective environment after OS setup. This Windows fixture needed LOCALAPPDATA and observed OS-added temporary paths. Never use one successful helper to qualify a vendor CLI, service or arbitrary command.

| Layer | Windows | Linux and macOS |
| --- | --- | --- |
| Inheritance | Non-inheritable handles by default. Only explicit minimal [handle lists](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute) for reviewed streams. Audit concurrent spawns and standard handles. | Close-on-exec at creation, close unrelated descriptors and pass only intended streams. Verify after exec. |
| Lifetime | Prefer assignment at process creation. Verify the suspended process belongs to its [Job Object](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) before it executes. Bound drain, kill and wait. Refuse uncontrolled fallback. | Supervise the process group with bounded shutdown. Test descendants and loss of supervision. |
| Access | Evaluate a minimal [AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) or dedicated isolated broker. A [restricted token](https://learn.microsoft.com/en-us/windows/win32/secauthz/restricted-tokens) is one control with a separate compatibility test. | Evaluate filesystem, IPC, process and network isolation separately. Check available [Linux Landlock](https://docs.kernel.org/userspace-api/landlock.html) features and macOS sandbox entitlements. A process group alone controls lifetime. |

Require a positive test for the single intended task and negative tests for the runtime record, main DB, WAL, shared memory, artifacts, backups, vault, live endpoint, other profiles, indirect CLI launch, parent handles, inherited streams, network and descendants. Give any broker only the bytes and action it needs. Keep signing, installation and updates out of the day-to-day daemon. Never run the entire daemon elevated to support one operation.

**Safe failure and observability.** Show separate localized states for busy profile, service unavailable, incompatible build, verification failure, expired session, policy changed and isolation unavailable. Offer retry after verified restart, reattach or retain the detached draft. Never offer a silent bypass. Diagnostics use stable reason categories, build, elapsed time, counts and queue depth. Exclude raw frames, session names, commands, keys, certificates, SIDs, private paths, pipe names, draft hashes, environment and child output. Bound log volume, test crash reports and support exports with synthetic canaries, and keep telemetry off.

<a id="qualification"></a>
## 6. Qualification and release decisions

Keep all rows open until verified in the packaged product. The [Windows fixtures](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/README.md) inform the expected behavior. Neither the observations nor the [offline policy table](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/offline-policy.csv) substitute for Rust integration tests.

| Step | Owner and required proof | Stop condition |
| --- | --- | --- |
| S1 · Contract | Protocol and security freeze the threat boundary, typed operations, expected error classes and missing permissions. Verify desktop and CLI interpret the same denials. | Any user-controlled identity, generic bridge, unauthenticated health detail or cross-resource disclosure. |
| S2 · Local ownership | Runtime verifies one owner, recovery before readiness, real client access flags, private directory, pipe ACL, token checks, handle transfer and cancellation. Test multiple launches, simultaneous logons, elevation mismatch, wrong account, remote refusal, startup crash and a stale record. | A second owner, unverified peer, leaked identity state or a broader ACL needed for compatibility. |
| S3 · Mutual authentication | Compare OS-only and authenticated paths on identical fixtures. Repeat all [13 handshake cases](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/handshake.csv), stale credentials, torn record publication, restart, renewal during use, sleep and clock rollback. Prove all rejected paths disclose no protected application bytes. | Any weaker fallback, secret in child context or acceptance after generation invalidation. |
| S4 · Claim and delivery | Storage and runtime reproduce [revocation orderings](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/revocation.csv) with two clients, queued reads, page pins, approval dialogs, disconnects and concurrent regrant. Run the [lost-save trace](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/acceptance-trace.csv) through authenticated clients. | Stale claim, newly released protected data after revocation, repeated effect, lost acknowledged draft or stale receipt moving the view backwards. |
| S5 · Bridge and launcher | Desktop and CLI restrict every command and caller. Test secondary windows, remote content, forged labels, stale handles, a stalled probe, zero exit after forced stop, control characters, unlimited output and concurrent process launches. | A renderer gaining native membership, a tool executing during passive discovery or a forced stop reported as success. |
| S6 · Isolation before tools | Follow the [task-specific qualification matrix](agent-isolation.md#qualification). Platform owners verify the actual child and descendant boundary with a harmless task, synthetic secrets and per-resource denials. Prove indirect CLI invocation cannot regain profile access. | Disable the affected tool or integration whenever isolation cannot enforce its stated scope. No blocker for a tool-free offline proof. |
| S7 · Availability and packaging | Exercise 1, 2 and 8 clients, two stalled admissions, slow readers, interrupted writes, saturation, repeated rotations and cleanup. Measure 30 cold and warm samples per scenario, five memory launches, CPU, process tree, handle growth, startup, Stop and p95 bind time. | Unbounded memory, orphaned tasks, control starvation, idle daemon ≥15 MiB or other [product budget](owncode-master-plan.md#p12) regression without resolution. |

Record OS build, architecture, packaging and signing state, crypto provider, linked versions, results, failure reasons and limits. Verify Windows 11 and supported Windows 10 builds separately. Repeat Unix tests on physical hardware before certification. Test the oldest supported CPU without AVX2 and compare a release build with cryptography enabled against the same workload without it.

**First implementation decision after approval.** Start with S1 and a Windows S2 prototype using the real Rust client, one read-only readiness response and no profile content. Verify the individual access rights, owner checks and reconnect behavior before adding TLS or persistent sessions. A failure here changes the platform adapter. It must never silently broaden access. The final authentication choice requires security review and S3 timing and memory data. No provider or renderer migration depends on adopting a particular TLS library today.
