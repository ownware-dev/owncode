# ADR-0010: Authenticate the local daemon and authorize each operation

* **Date:** 2026-12-16
* **Status:** Proposed

## Context

[ADR-0009](0009-local-session-authority.md) makes the daemon the owner of local sessions. An independently launched desktop and CLI both need to find that owner without copying credentials through a renderer or requiring a person to paste a secret. An approved tool may run under the same OS account. Knowing the account, client name or process ID cannot establish which actions the user intended.

In the [Windows experiments](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/README.md), limiting access to a logon and closing inherited handles still allowed an ordinary child to open and decrypt the test record. A restricted token denied direct access in the tested cases. A second problem appeared when narrowing the pipe ACL. The original plan required another listener on the same name, which the stricter ACL prevented. Finally, revocation between a permission check and a queued write allowed a stale claim.

## Decision

Propose three independent checks for the first offline session.

1. **Local transport.** One non-elevated daemon owns the physical profile under an exclusive lock. Windows uses independently named, reusable single-instance pipes with explicit logon access and verified peer identities. Unix uses private pathname sockets with platform peer verification. No TCP fallback.
2. **Native membership.** Test TLS 1.3 with mutual authentication over the local byte stream. Use an ephemeral issuer per credential generation, distinct client and server purposes, an explicit application protocol and exact peer binding. Only a protected native record supplies the current client credential. The server private key stays in the daemon. Disable early data, tickets and resumption in the first slice. A completed handshake establishes membership in one local generation. Authenticated clients still need an authorized session.
3. **Action authority.** Enforce scope on reads, streams, updates and approvals. Check the authorization version again inside the transaction that grants a right or commits an operation. Keep authorization independent of the session history and connection lifetime. Never derive privilege from client metadata, an IPC method name, a previously valid approval or a connection alone.

Keep all external effects disabled in the offline proof. Do not start untrusted tools with the user's normal profile access. Require a qualified execution boundary or disable the affected capability. Keep direct user-started third-party software outside the same-account isolation guarantee. Review the [security plan and qualification matrix](../daemon-ipc-security.md#qualification) before accepting this ADR.

## Consequences

* Native clients can attach without a login prompt or passing a token through the command line. A normal same-account process may also obtain membership. A shared credential cannot identify one executable or permanently revoke one client. A new generation invalidates old credentials but cannot isolate a process that can read the replacement.
* The first candidate adds certificate rotation, an OS-specific bootstrap, validation costs and a narrow Windows adapter. Measure the actual Rust build on the reference hardware. No library, cryptographic provider or platform certification is selected here.
* A Windows reconnect must reuse a protected handle or publish a fresh endpoint. Unverified discovery, failed authentication or a missing key yields a bounded recovery state. The client keeps any unsent draft separately and never retries via a weaker transport.
* Keep the existing user-facing recovery model. Losing transport authority does not delete the draft or settle an uncertain effect. A fresh authorization cannot revive a queued operation from a revoked version.

## Alternatives Considered

* **Pipe owner or PID alone.** [Tailscale's Windows transport](https://github.com/tailscale/tailscale/blob/ae1087cf61604eb266c60bb522fa688a9b90e78e/safesocket/pipe_windows.go#L23-L100) checks both ownership and DACL in its current-user path and uses identification quality of service. The [D-Bus specification](https://dbus.freedesktop.org/doc/dbus-specification.html#auth-mechanisms-external) illustrates transport-supplied identity. Adopt peer checks. Same-user callers still need explicit limits.
* **Pass a fixed server password to children.** [OpenCode's web server](https://opencode.ai/docs/cli/web/) supports a password from the environment. The local OwnCode path has different constraints. An ordinary inherited environment can carry that material into tools. Use native discovery with no shared command-line or environment secret.
* **Use a permanent device identity.** [Syncthing](https://docs.syncthing.net/dev/device-ids.html) binds peer identity to a certificate. A local service can instead rotate credentials on restart and give the profile a separate durable history identifier. Avoid a persistent new device key for this offline task.
* **Trust an authenticated session until disconnect.** [T3 Code's authorization service](https://github.com/pingdotgg/t3code/blob/6f1fd4a076e999a07e5b21f5626122d33cac1a5a/apps/server/src/auth/EnvironmentAuth.ts#L991-L1058) checks whether revocations occurred while issuing a session. Apply the same principle to OwnCode's queued claims, subscriptions and protected reads.
* **Use only inherited private channels.** Useful for a tightly controlled child. They do not solve discovery by an independent CLI that starts hours after the desktop.
* **Design a custom challenge protocol or arbitrary JSON tunnel.** Both add review scope. Use a standard authenticated transport, typed application requests and a limited native bridge. Compare with an OS-only transport as a performance control. Never silently remove a security check when the preferred path fails.
