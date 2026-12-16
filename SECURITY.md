# Security Policy

## Supported Versions

OwnCode is currently in early alpha (`0.1.x`). Security fixes are applied to `main` and the latest minor release.

| Version | Supported |
| :--- | :--- |
| `0.1.x` (latest) | Yes |
| `< 0.1.0` | No |

## Reporting a Vulnerability

**Please do not report security vulnerabilities through public GitHub issues or discussions.**

Use **GitHub Private Vulnerability Reporting** on this repository (`Security` -> `Advisories` -> `Report a vulnerability`).

Please include:
* A clear description of the vulnerability and its potential impact.
* Steps to reproduce (or a minimal proof of concept).
* Affected OS, architecture, and OwnCode version.

### Response Targets
* **Initial acknowledgment:** within 48 hours.
* **Triage and severity assessment:** within 5 business days.
* **Coordinated disclosure:** once a fix is released, we will credit the reporter unless anonymity is requested.

## Security Architecture Commitments

1. **Zero telemetry:** OwnCode sends data only to the AI, voice, or GitHub endpoints explicitly configured by the user.
2. **OS-native secret storage:** API keys and tokens are stored in the operating system keyring (`dev.ownware.owncode`) — never written to SQLite, plain-text config files, or logs.
3. **Authenticated local IPC:** The daemon binds strictly to a user-scoped Named Pipe (Windows) or Unix Domain Socket (macOS/Linux) authenticated with a per-boot random token.
4. **Workspace Trust & safe defaults:** New sessions start in `read_only` mode. Untrusted repositories cannot auto-load `.mcp.json` servers, hooks, or elevated edit policies without explicit user approval.
5. **No OAuth token extraction:** OwnCode never reads, decrypts, proxies, or replays internal consumer OAuth credentials belonging to third-party CLIs.
6. **Signed updates & supply chain:** Release binaries include SHA-256 checksums, Ed25519 updater signatures verified against a pinned public key, and build provenance attestations.
