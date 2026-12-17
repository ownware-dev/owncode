# Agent, provider and external process isolation

**Planning revision 19 · 17 December 2026 · Launcher security hardening (ADR-0014), four-provider Windows isolation matrix, ADR-0011 update**

[Master plan](owncode-master-plan.md#p08) · [ADR-0011](adr/0011-agent-execution-boundaries.md) · [ADR-0014](adr/0014-launcher-security-and-verification-hardening.md) · [Launcher hardening](launcher-security-hardening.md) · [Launcher evidence](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/launcher-security/README.md) · [Daemon security](daemon-ipc-security.md) · [Windows lab](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/README.md) · [Codex MXC vs AppContainer](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/codex-mxc-vs-appcontainer.md) · [Claude Code MXC vs AppContainer](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/claude-mxc-vs-appcontainer.md) · [Gemini CLI & OpenCode](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/gemini-and-opencode-mxc-vs-appcontainer.md) · [Qualification](#qualification)

## 1. The first product decision

A user selects one passage, asks for a proposal, reviews the result and can recover or remove the suggestion later. OwnCode should be able to explain which bytes left the computer, which program ran, what it could reach and what remained private. A person should be able to complete the offline demonstration even if no execution backend qualifies.

**Keep the first path small.** The offline demonstration uses no external agent. The first direct API path sends a reviewed request through a trusted adapter with no model tools. A first-party CLI path is separately conditional. Its ability to authenticate does not prove that it can work without reading the project or launching tools. Keep a working login visible while clearly disabling any unqualified task.

**Working tree, 17 December 2026.** The [core](../crates/owncode-core/src/isolation.rs) validates launch data. The [runtime](../crates/owncode-runtime/src/lib.rs) owns a launcher and exposes health and isolation capabilities. The [catalog](../crates/owncode-providers/src/lib.rs) still lists planned connectors. [Doctor](../crates/owncode-cli/src/main.rs) discovers third-party tools passively, then calls a host probe that executes any sibling MXC helper without identity verification. Keep executable probes strictly separate from passive discovery. The [Windows retest](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/README.md) passed twelve prepared I2 scenarios, and the [launcher security review](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/launcher-security/README.md) reproduced seven security gaps (`L1`–`L7`): non-exclusive staging and AppContainer `WRITE_DAC` ACL abuse, unsafe cleanup reconciliation, active helper execution and pipe deadlocks in diagnostics, silent stream-capture failure collapse, ambiguous clipboard denial checks, MXC user-registry environment inheritance (`inherit_default_environment: true`), and grant/token validation gaps. Gates `I1` and `I2` remain open pending [launcher security hardening (`M04a`–`M04e`)](launcher-security-hardening.md). No real connector gains permission from this result.

## 2. Separate the execution paths

| Path | Authority and inputs | Hard boundary | If unavailable |
| --- | --- | --- | --- |
| Restricted preview and offline draft | Native, user-selected bytes and built-in fixture | No Git, project config, provider, external helper or network | Retain detached edits and explain missing data |
| Direct API | Trusted native HTTP adapter receives the exact approved request and a vault reference for one origin | No child, ambient credentials, model tools, implicit file access or automatic destination changes | Keep the proposal local and reopen review |
| Official CLI or ACP provider | Verified vendor program, documented account flow and reviewed input for one supervised task | Vendor owns login. Disable project tools, shell, additional integrations and project discovery. Prove compatibility with outer containment | Offer official setup and the offline task. Never substitute a billable API |
| Fixed helper or version probe | Verified executable and fixed arguments with a minimal read-only input copy | No workspace, profile, account, child creation or network. Fresh scratch and bounded result | Show version unavailable. Never run a less restricted probe |
| Local inference or speech worker | Verified runtime, authorized model and selected input | Separate memory and CPU policy, no account or project. Verify offline operation and no cloud fallback | Preserve input locally. Require consent before any remote alternative |
| MCP server, hooks, build, test or project script | Later, separately approved operation and explicit working copy | Treat code, dependencies, startup files, package lifecycle scripts and descendants as untrusted. No direct access to release, GitHub, SSH or provider credentials | Disable the action until its entire tree is isolated |
| User terminal | Separate user-controlled feature with explicit project trust | A user's interactive terminal must never be an agent's command channel. No inherited daemon handles or secrets | Keep terminal closed |
| Installation, repair and updates | Dedicated trusted maintenance path with reviewed publisher, artifact and destination | No installation from model output, project recipes, automatic elevation or reuse of an agent grant | Use the documented vendor flow or keep unavailable |

**Important compatibility rule.** Prove restrictions for the process OwnCode starts as well as any tools it starts. An agent's own command sandbox may cover only the commands it delegates. The surrounding CLI can still have its own account, configuration and network access. Record those separately. Never allow a worker to select its own backend or ask a more privileged service to repeat the same task on its behalf.

## 3. Architecture and authority

```mermaid
flowchart TD
    User[User reviews one action] --> Policy[Daemon policy and current grant]
    Content[Untrusted files, output and agent requests] --> Review[Typed proposal and source provenance]
    Review --> User
    Policy --> Local[Offline private draft]
    Policy --> Send[Trusted direct request adapter]
    Send --> Origin[One authorized provider origin]
    Policy --> Launch[Verified native launcher]
    Launch --> Vendor[Qualified official client]
    Launch --> Box[Disposable worker and descendants]
    Inputs[Immutable selected inputs] --> Box
    Box --> Filter[Bounded validation of output]
    Vendor --> Filter
    Origin --> Filter
    Filter --> Review
    Policy --> Ledger[(Durable operation status)]
```

Only the daemon can issue a launch grant. The trusted native adapter and launcher have distinct interfaces. A helper receives a bounded data channel, never a general daemon client. Keep [IPC membership](daemon-ipc-security.md), [draft recovery](recoverable-session.md), network consent and irreversible actions independent.

### One grant, one intended result

A grant is a daemon-owned record. The worker receives only what it needs for the task. An opaque operation ID is useful for correlation and does not grant access.

| Field | Bind and verify |
| --- | --- |
| Principal and purpose | Authenticated owner, profile, channel, history, session, run, operation, action class and originating client. Scope child actions beneath the same root and budget. |
| Authority | Current policy and trust versions, allowed resources and operations, confirmation revision, expiry, prior decisions and connector qualification. A nested grant can only narrow authority. |
| Program | Verified installation identity, publisher where applicable, exact version, executable digest, interpreter and dependency identity, architecture and approved arguments. Resolve from trusted installation metadata. |
| Inputs | Immutable manifest, source revision and digest, selected byte ranges, encoding, human-readable names, size limits and destination. Never put raw instructions or secrets into the audit trail. |
| Environment | Selected OS backend and restrictions, scratch identity, inherited descriptors, working directory, network policy, maximum child count, resource limits and deadline. |
| Result | Allowed response schema, maximum bytes, permitted citations and artifact types, retention, cleanup owner and reconciliation class. No implicit export permission. |

Calculate the intersection of user consent, organization policy, connector support, verified OS isolation and resource ownership. For a compound request evaluate every resource. A hard denial wins. Ask only when an action could legitimately be authorized. A missing backend, unknown method or unsupported grant cannot be turned into an override dialog. Invalidate the plan on a material change. A user must review a changed recipient, binary, argument set, selection or cost again.

### Lifecycle and crash recovery

```mermaid
stateDiagram-v2
    [*] --> Requested
    Requested --> Blocked: No qualified route
    Requested --> Reviewed: Permission and limits agreed
    Reviewed --> Prepared: Fresh identity and copied input
    Prepared --> Claimed: Revalidate in the writer
    Prepared --> Cleaning: Cancel or policy changed
    Claimed --> Running: Confirm containment before work
    Claimed --> Cleaning: Launch failed
    Running --> Collecting: Bounded output
    Running --> Stopping: Revoke or hit a limit
    Stopping --> Cleaning: Verify tree exit
    Collecting --> Cleaning: Validate and stage proposal
    Cleaning --> Quarantined: Cleanup uncertain
    Cleaning --> Closed: Release verified
    Quarantined --> Closed: Reconciled
    Blocked --> [*]
    Closed --> [*]
```

1. Persist a preparation record with a random task identity before creating resources. Use only product-owned staging locations. Bind the selected backend, profile identity, private paths and immutable input references. Verify directories and object ownership before use. Never recursively clean a path supplied by a worker.
2. Prepare the immutable input and OS boundary outside the database transaction. Within the serialized writer recheck authority versions, material digests, expiry, cancellation and relevant reservations. Commit a unique operation claim before execution. Bound the lifetime of prepared resources.
3. On Windows establish restrictions at creation, start suspended and verify the live token, expected SID, limits, job membership and exact handle list before releasing work. On Unix require equivalent pre-execution setup. Failed setup destroys the suspended instance and reports a blocked action. Never retry outside containment.
4. Consume bounded outputs while running. Recheck authority before releasing any protected page, sending a request or promoting an output. On Stop revoke pending grants, close input, request bounded cancellation, terminate the whole tree as needed and confirm exit independently. A timeout, forced termination, partial result or protocol violation takes precedence over exit code zero.
5. Preserve the last acknowledged private draft. Keep only approved validated outputs inside protected storage. Remove scratch, temporary identities, pins and handles. On interrupted cleanup persist a quarantine record, exclude those resources from reuse and retry verified cleanup at next startup. Show actionable cleanup status if that fails. Block new launches when the cleanup backlog exceeds the resource budget.
6. On restart inspect all unfinished claims. Never automatically reissue an interrupted command. A missing worker does not prove a provider call, Git operation or file export failed. Reconcile independently and retain uncertain reservations under [D4](owncode-master-plan.md#d4).

## 4. Platform strategy

### Windows

**Dual-tier Windows strategy informed by [the Codex study](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/codex-mxc-vs-appcontainer.md), [the Claude Code study](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/claude-mxc-vs-appcontainer.md), and [the Gemini CLI & OpenCode study](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/gemini-and-opencode-mxc-vs-appcontainer.md).**

1. **Primary boundary for official CLIs on compatible Windows 11 hosts (`24H2 26100.9278+`, `25H2 26200.9278+`, `26H2 26300.9550+`, `26H1 28000.2804+`):** Use [Microsoft Execution Containers](https://learn.microsoft.com/en-us/windows/apps/develop/mxc/quickstart) (`ProcessContainer` / native PSEC only — strictly rejecting MXC's elevated `wxc-host-prep.exe` AppContainer fallback tier) **wrapped in a Win32 Nested Job Object**.
   * Probe `mxc_sdk::v1::probe(None)` at launch and require `tier == "base-container"` and `needs_dacl_augmentation == false` (`26300.10251` passed both, while `isolation_session_available` and `hyperlight_available` remained `false`). Never alter machine policy or invoke elevated host preparation.
   * MXC `deniedPaths` overrode `ALL_APPLICATION_PACKAGES` and junctions (`0/5` private reads, `PermissionError` on AAP-readable and junction targets) without modifying host ACLs (the user-installed `codex.exe` lacks `ALL_APPLICATION_PACKAGES` ACEs). Hard links inside an allowed root still retain per-path access under `BaseContainer`, so keep immutable copy materialization mandatory.
   * MXC `ProcessContainer` `1.0.0` exposes `timeout` and internal `kill-on-close` (killing children in `5.58–6.48 ms` with `0/4` orphaned `sandbox.{UUID}` dirs on abrupt supervisor `TerminateProcess`), **not** `memoryMb`, `cpuCount` or `activeProcessLimit`. Wrapping the MXC launcher in an outer Win32 Nested Job enforced `24 MiB` vs `128 MiB` `JobMemoryLimit` and `ActiveProcessLimit = 2` (grandchild denied with `1816`).
   * For binaries such as `codex.exe` and Python `_ctypes` that fail DLL initialization under `ui.disable: true` (`0xC0000142`), use `ui: {disable: false, clipboard: "none", injection: false}` (verified `err 5` on clipboard read). Preserve the host `LOCALAPPDATA` so Windows virtualizes `AC\Temp` cleanly (overriding `LOCALAPPDATA` broke `codex app-server` at `state_5.sqlite` migration 23 with `SQLITE_CANTOPEN`), while pointing `CODEX_HOME` and `USERPROFILE` at an isolated per-task directory.
   * Scope `network.ingress.hostLoopback: "allow"` **exclusively** to an active ChatGPT OAuth login attempt (`127.0.0.1:1455` reachable with `HTTP 400` and zero admin rights), reverting to `hostLoopback: "deny"` for tasks or using Model 2 `networkProxy` for selective WFP loopback filtering.
   * Isolate `mxc-sdk` (`166` locked crates, `~251 s` cold release build on `i7-3770`, `3.48 MiB` runner) behind a dedicated crate/feature or helper boundary so core builds stay fast and idle daemon RAM stays under budget, require `inherit_default_environment: false` with an explicit curated environment allowlist (`L6`) and a scrubbed helper spawn environment, and require CI/binary verification that `MXC_TELEMETRY_COMPONENT_PATH=""` eliminates Microsoft Required diagnostic telemetry routing before shipping.

2. **Baseline for small offline helpers and fallback on Windows 10 / non-PSEC Windows 11 hosts:** Use a **Hardened [AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer) (`JOB_OBJECT_UILIMIT_*` + `DisallowWin32kSystemCalls` where compatible) with a fresh per-task profile and a [Job Object](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)**.
   * **Why hardening is mandatory:** Plain AppContainer passed file/pipe/network isolation in the [Windows lab](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/README.md#1-a-positive-task-plus-forbidden-resources), **but read the host clipboard secret** in the follow-up matrix; adding `JOB_OBJECT_UILIMIT_*` closed that leak (`err 5`). Grant AppContainer staging ACLs (`scratch`/`home`) via handle-based `SetSecurityInfo` **without** `WRITE_DAC` or `WRITE_OWNER` (`FILE_GENERIC_READ | FILE_GENERIC_WRITE | FILE_GENERIC_EXECUTE | DELETE | FILE_DELETE_CHILD`, never `FILE_ALL_ACCESS`) so contained children cannot lock out host cleanup (`L1`), and verify zero `TokenCapabilities` on suspended tokens (`L7`). [LPAC](https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer) remains disabled because its positive control exited `0xC0000022`.
   * **Documented AppContainer limits:** AppContainer cannot enforce `deniedPaths` over `ALL_APPLICATION_PACKAGES`, requires OwnCode-managed/staged read-only copies if a tool spawns sibling helpers lacking ACL access, and **blocks host-to-container OAuth browser callbacks (`127.0.0.1:1455` timed out under all capability sets)** without admin `CheckNetIsolation LoopbackExempt` (forbidden). On Windows 10 / non-PSEC hosts, `codex` must therefore use supported device-code login where permitted or remain setup-only until a qualified route exists.
   * Create one new profile per independent worker task. The [scratch test](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/README.md#2-lifetime-isolation-between-tasks-and-source-identity) recovered previous content in every reuse trial. Verify `SystemRoot`, `WINDIR` and `LOCALAPPDATA` at launch (`environment.csv` failed with `203` whenever `LOCALAPPDATA` was omitted).

**Codex-specific confinement constraints proved in the lab:**
* Never rely on `codex -c windows.sandbox=mxc` as OwnCode's privacy boundary: its `implicit_read_roots` expose local volumes and read `5/5` private logon-only fixtures even in `read-only` mode.
* Never rely on nested sandboxing (`outer AppContainer/MXC -> inner codex sandbox`): all four combinations (`mxc` and `unelevated` inside both) failed (`HRESULT 0x80070005`, `0x800706D9`, `os error 5`, `no home dir`), and `windowsSandbox/readiness` returned a false-positive `{"status":"ready"}` inside an outer container. Therefore `v0.1` Codex execution under outer containment is strictly **no-tools / non-shell**; tool-executing Codex modes stay deferred to `v0.2+` (evaluating `IsolationSession` where enabled or brokered workers).

**Claude Code (`2.1.347`, `Bun v1.5.0`) constraints proved in [the Claude Code lab](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/claude-mxc-vs-appcontainer.md):**
* Non-interactive `-p` skips the workspace trust prompt and **executed an untrusted repository `SessionStart` hook (`HOOK_RAN`)** when isolation flags were omitted. Always pass `--tools "" --setting-sources "" --strict-mcp-config --no-session-persistence`, a neutral `cwd`, and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` (`analyticsDisabled: true`, `0` extra telemetry requests through the WFP proxy). Never pass `--bare` for `claude.ai` subscription sessions because `--bare` disables OAuth and keychain reads (reserve `--bare` for direct `ANTHROPIC_API_KEY` runs).
* Unlike `codex.exe`, `claude.exe` **passed full `ui.disable: true` / `DisallowWin32kSystemCalls` lockdown** (`--version`, `auth status --json`, and `-p --tools ""`). Keep `ui.disable: true` as the default for new connectors unless Win32k failure is demonstrated.
* Reject Anthropic's `srt-win` machine-wide `srt-sandbox` account and admin WFP rules. Built-in `Bash` (MSYS2 `bash.exe`) crashed under both AppContainer (`0xC0000135`) and MXC (`0xC0000142` / `0xC0000022` in `\BaseNamedObjects`), while native `git.exe` succeeded (`rc=0`); keep `v0.2` contained Claude Code runs strictly **no-tools / non-shell**.
* Calibrate limits per runtime: `claude.exe` (`Bun v1.5.0`) crashed at `JobMemoryLimit = 64 MiB` (`rc=3`) and held `113–116 MiB` live Private Commit (`>= 256–512 MiB` recommended cap, vs `~17 MiB` for `codex.exe`). `auth status --json` took `1.58–1.72 s` inside Low-Integrity containers (`~1.3 s` overhead vs `280 ms` direct), requiring a `>= 5 s` status-probe deadline. On non-PSEC/AppContainer hosts where `claude auth login`'s ephemeral loopback port is unreachable without admin, use the documented stdin paste-code fallback when permitted, and fail-fast on `401`/`403` stream errors instead of waiting through `claude.exe`'s 10 automatic retries.

**Gemini CLI (`0.74.0`, `Node v22.24.0`) constraints proved in [the Gemini CLI & OpenCode lab](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/gemini-and-opencode-mxc-vs-appcontainer.md):**
* **AppContainer hard incompatibility:** Running `node.exe` inside AppContainer failed in `3/3` modes (`plain`, `ui_limits`, `nowin32k`) before loading `gemini.js` with `Error: EPERM: operation not permitted, lstat 'C:\'` (`fs.realpathSync`). **MXC `ProcessContainer` (PSEC) is therefore required on Windows** for Node-based Gemini CLI (do not weaken `C:\` ACLs or use Gemini CLI's persistent `icacls /setintegritylevel Low` native sandbox).
* `node.exe` failed MXC `ui.disable: true` with `0xC0000142`, so use `ui: {disable: false, clipboard: "none", injection: false}` (`0.74.0` and `--acp` both passed).
* Always pass `GEMINI_CLI_NO_RELAUNCH=true`, `GEMINI_TELEMETRY_ENABLED=false`, neutral `cwd`, isolated `GEMINI_CLI_HOME`, and Nested Job `ActiveProcessLimit = 2` (`rc=0`, `2,297.5 ms`). Leaving `ActiveProcessLimit` uncapped allowed `gemini --acp` to self-relaunch and spawn up to `6` concurrent `powershell.exe` + `conhost.exe` children (`38–51 MiB` commit each); capping `ActiveProcessLimit = 2` with `GEMINI_CLI_NO_RELAUNCH=true` eliminated those spawns. Although Gemini CLI blocked untrusted project MCP and `SessionStart` hooks by default (`"Skipping project agents due to untrusted folder"`), always keep a neutral `cwd` and outer containment.
* V8 crashed at `JobMemoryLimit = 128 MiB` and `256 MiB` (`rc=134`) and passed at `512 MiB` (`2,904.6 ms`; live commit `250.9–252.6 MiB`), requiring `>= 512–768 MiB`. Even `gemini --version` took `2,065.9 ms` median (`2,347.9 ms` max) under MXC, so Node.js probe deadlines must be `>= 5 s`. Ephemeral `oauth-personal` loopback succeeded under MXC `hostLoopback: "allow"` (`port 58427`, `HTTP 301`), while a clean `GEMINI_CLI_HOME` without `security.auth.selectedType` exited fail-closed (`rc=41`).

**OpenCode (`v2.5.1`, `263.6 MiB` Bun PE) constraints proved in [the Gemini CLI & OpenCode lab](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/gemini-and-opencode-mxc-vs-appcontainer.md):**
* **Untrusted local MCP auto-execution:** Putting a local MCP server in `<repo>/opencode.json` caused `opencode acp` `session/new` (`cwd=<repo>`) to execute it automatically with zero prompt—even when `OPENCODE_CONFIG_CONTENT` disabled MCPs and permissions. **`OPENCODE_DISABLE_PROJECT_CONFIG=1` is mandatory** (blocked execution, `mcp_executed = False`), alongside `OPENCODE_DISABLE_AUTOUPDATE=1`, neutral `cwd`, and isolated `XDG_*` homes.
* `opencode acp` self-spawns `opencode.exe serve --stdio --port 0` (via stdio pipes, `ActiveProcessLimit >= 3`), requiring a managed RX copy (`263.6 MiB`) to run under AppContainer (`DisallowWin32kSystemCalls` + `0` net passed `rc=0`) whereas MXC ran directly from the user install (`readonlyPaths`, `ui.disable: true`, `rc=0`).
* Dual Bun processes held **`~534.5 MiB` combined live Private Commit**, failed `64–256 MiB` (`0xC0000409` JSC `MemoryExhaustion`) and `512 MiB` (2nd server exit), and passed `768 MiB` / `1024 MiB` (`>= 1024 MiB` recommended cap).

| Official provider (tested on `26300.10251`) | Runtime | AppContainer (user / staged) | MXC `ui.disable: true` | Mandatory anti-autoexec / stabilization flags | Nested Job limits (`ActiveProcessLimit` / cap) |
|---|---|---|---|---|---|
| Codex CLI `0.177.4` | Rust PE (`389 MB`) | Fail / Pass | **No (`0xC0000142`)** | No-tools profile, neutral `cwd`, host `LOCALAPPDATA`, isolated `CODEX_HOME` | `2` / `< 64 MiB` (`~17 MiB` commit) |
| Claude Code `2.1.347` | Bun `v1.5.0` (`300.5 MiB`) | Fail / Pass | **Yes** | `--tools "" --setting-sources "" --strict-mcp-config --no-session-persistence`, `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` | `2` / `>= 256–512 MiB` (`~116 MiB` commit) |
| Gemini CLI `0.74.0` | Node `v22.24.0` (`106.77 MiB`) | **Fail `0/3` (`EPERM lstat 'C:\'`)** | **No (`0xC0000142`)** | `GEMINI_CLI_NO_RELAUNCH=true`, `GEMINI_TELEMETRY_ENABLED=false`, isolated `GEMINI_CLI_HOME` | `2` / `>= 512–768 MiB` (`~251 MiB` commit) |
| OpenCode `v2.5.1` | Bun PE (`263.6 MiB`) | Fail (`self-spawn`) / Pass | **Yes** | `OPENCODE_DISABLE_PROJECT_CONFIG=1`, `OPENCODE_DISABLE_AUTOUPDATE=1`, isolated `XDG_*` | `>= 3` / `>= 1024 MiB` (`~535 MiB` commit) |

### Linux and macOS

| Platform | Candidate | Mandatory negative cases |
| --- | --- | --- |
| Linux | Start from an empty mount view with selected read-only paths, private scratch, isolated user, IPC, PID and network namespaces where supported. Assess [bubblewrap](https://github.com/containers/bubblewrap/blob/10041dc38b56305317862a0f69d61f8f2113f774/README.md) and [Codex's Linux strategy](https://github.com/openai/codex/blob/f7105dae1b3638b8b4726a3c0f66b53f0574d77e/codex-rs/linux-sandbox/README.md). Layer appropriate syscall filtering and [Landlock](https://docs.kernel.org/userspace-api/landlock.html) after checking available features. Use [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html) when delegated for tree limits. | Disabled user namespaces, missing delegation, nested containers, desktop bus, display, SSH agent, keyring sockets, host mounts and proc visibility. Do not expose the desktop session merely because a project is trusted. |
| macOS | Assess a separately signed, least-privilege [App Sandbox](https://developer.apple.com/documentation/security/app-sandbox) helper with a narrow [XPC](https://developer.apple.com/documentation/xpc) protocol. Treat inherited entitlements, selected resource permissions and child code identity as release checks. | Keychain, app groups, home and project access, stale grants, Apple events, clipboard, helper identity, entitlements, background network and descendants. Do not assume a sandboxed parent can safely host arbitrary third-party tools. |

Qualify actual packaged builds on the supported systems. Missing enforcement is an unsupported action. A container or VM label alone provides no assurance about host mounts, host sockets, credentials or network. Avoid requiring a heavyweight container engine for the first offline task.

## 5. Bound the information each worker can use

### Files and scratch

1. In restricted preview, never run project Git, scripts, hooks, package managers, editors, language servers, MCP discovery or repository-provided settings. Opening a folder is not consent to execute its contents. [VS Code Workspace Trust](https://code.visualstudio.com/docs/editing/workspaces/workspace-trust) is a useful interaction reference.
2. Request the smallest useful selection. Materialize it through a trusted reader into independent new files under a private task identity. Prefer exact selected bytes over a project copy. Reject unexpected links, reparse points, alternate streams, special devices, ambiguous aliases, traversals and unsuitable filesystems. Verify opened object identity, byte length and digest. Do not follow a worker-selected path outside the approved set.
3. Avoid hard links, a live repository mount and writable access to Git metadata. A worktree organizes Git changes. It shares repository resources and cannot serve as the isolation boundary. [Changing bytes while preserving time and length](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/README.md#2-lifetime-isolation-between-tasks-and-source-identity) defeated metadata-only comparison in all six trials. Revalidate the source before accepting a later result. On divergence show the two revisions for review.
4. Keep writable scratch distinct from immutable input and installed binaries. Later tools that absolutely require a writable project receive a disposable independent copy without credentials or real remotes. Treat build outputs, caches, archives, returned links and filenames as hostile. Accept regular files only after type, size, path and identity checks. Never execute a returned artifact automatically.
5. Protect the host from disk exhaustion. A private directory is not a quota. Before permitting an untrusted producer with write access, demonstrate an enforceable storage ceiling or a broker-managed bounded output mechanism covering all writable locations, including OS-provided temp. Stop and quarantine when a limit is reached. Polling alone cannot certify a hard limit.

### Network and credentials

* **Direct provider.** The trusted adapter owns transport. Resolve an exact approved origin, account, model, API operation, request schema and connection revision. Keep a vault reference until dispatch. Attach credentials only at the authorized boundary. Never give keys to the model, worker, renderer or another origin. No ambient proxy, inherited certificate override, automatic redirect, implicit cloud fallback or unexpected prior conversation.
* **Select and send.** The preview states recipient, bytes or ranges, omissions, expected operation and possible charge. Bind the reviewed request, request path, selected sources, digest, policy version and destination to the grant. Changing any field requires review. Repeat checks after delayed preparation. A user cannot approve an action that is disabled by policy. Do not transmit a denied selection or an older derivative from a cache.
* **Network enforcement.** Check canonical scheme, port, host, address class, every resolved address and the actual peer under the approved policy. Recheck after DNS changes, proxy changes and retries. Reject unexpected local destinations for cloud profiles. Local inference is a distinct explicit destination bound to a verified service. Test IPv4, IPv6, UDP, DNS, redirects, proxies, VPN changes and loopback with independent receivers. Local access can reach other services. Never infer successful enforcement from a sender's return code.
* **Official CLI.** Use supported vendor authentication only, no token extraction, credential replay or implementation-specific login imports. Show what OwnCode passes and state that vendor additions and downstream handling may be unknown. Separate login consent and task consent. No hidden prompts, unattended loops or automated cross-model replay. Qualify each installed version and its subprocess settings before use.
* **Later networked helpers.** Prefer a trusted broker with typed requests and fixed destinations. It must enforce the initiating session, bounds and quota itself. Reconsider any integration that needs an arbitrary URL fetcher, broad proxy access, a host container socket, a general shell or access to the full home directory.

The [two-recipient recording test](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/README.md#5-provider-and-agent-boundaries) verified a local model of request freezing and refusal. It did not certify TLS, DNS or a provider's implementation.

### Agent output, ACP and MCP

Treat model prose, terminal output, repository instructions, manifests, generated patches, links and remote messages as data. Text can request an operation. Only the trusted decision path can authorize it. [OWASP's guidance on indirect prompt injection](https://cheatsheetseries.owasp.org/cheatsheets/LLM_Prompt_Injection_Prevention_Cheat_Sheet.html) informs review and separation of privileges. Classifiers and keyword matching cannot replace enforcement.

* A provider can return a draft proposal. It cannot confirm its own change, choose new credentials, mark a project trusted, install software or forward data. Display imperative text as text. Render safe Markdown with external resources disabled by default. Never paste output into a shell, follow a returned URL or interpret terminal control sequences as UI instructions.
* Advertise only supported protocol capabilities. [ACP terminal methods](https://agentclientprotocol.com/protocol/v1/terminals) allow delegated execution. Keep terminal and filesystem callbacks unavailable in the first CLI path. A client request handler must enforce these denials even if a peer sends an unadvertised method. A subagent, server callback or tool request may not inherit broader authority than its parent.
* For later [MCP transports](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports), pin the server identity, protocol and allowed operations. Treat local servers as executable code. Require separate approval for configuration and tool changes. Never transfer the caller's bearer credential to a downstream server. Follow the [MCP security guidance](https://modelcontextprotocol.io/specification/2025-11-25/basic/security_best_practices). A server with filesystem or terminal privileges is a separately authorized agent.
* Separate protocol stdout from bounded diagnostic stderr in the product. Check the schema, type, request ID, run, history, ordering, expiry, current authority version, terminal result and byte limits before releasing any visible or durable result. Decoder failures, missing final events, cancellation, timeout, unknown methods and unexpected output must not initiate a second action. A naturally written instruction that passes validation can still be unsafe to execute.

## 6. What the user sees

Before a task, display a small summary tied to the real enforcement state. Use localizable terms such as **Selected text only**, **Private copy**, **No network**, **Sends to the selected account**, **Managed by the provider** and **Unavailable on this system**. A badge describes one verified capability for one route. Do not display a universal “safe” badge. Keep technical details available on demand.

| Situation | Visible behavior |
| --- | --- |
| The app can read the selection but no agent is configured | Start the offline draft. Do not run discovery commands in the project. |
| A provider is installed and signed in but execution is unqualified | Preserve account status. Explain the missing restriction. Offer setup details and the offline draft. |
| A tool wants an extra file, another recipient or a child process | Block the current action. If permitted, show the exact incremental scope for a fresh decision. |
| A process fails, exceeds a limit or is stopped | Keep the last confirmed draft and mark output partial. Report the actual reason even when the OS reports zero. |
| A prior effect may have reached an external service | Show the unresolved effect separately. No automatic retry or budget release. |
| A task leaves scratch or a profile pending cleanup | Report cleanup pending, exclude it from reuse and retain a redacted recovery record. |

A task receipt should list purpose, effective isolation backend, allowed input count, recipient category, whether a child was started, result, observed limit and cleanup state. Keep raw prompts, arguments, credentials, filenames, tokens, model reasoning, command output and private paths out of ordinary diagnostics. No telemetry. A receipt cannot prove what an opaque third-party service did internally.

## 7. Controls to compare during implementation

| Area | Trial baseline for the first fixed helper | Evidence before expanding |
| --- | --- | --- |
| Execution | Enforce `ActiveProcessLimit` (`2` for Codex/Claude/Gemini-no-relaunch; `>= 3` for OpenCode self-spawn), no network, and no general shell. Limit native `--version` probes to `2 s`, OpenCode probes to `3 s`, and Node.js `--version` / Low-Integrity status probes (`gemini --version`, `claude auth status`) to `>= 5 s` with `8 KiB` of retained output per stream. | Confirm positive work plus denied reads, writes, IPC, clipboard (`JOB_OBJECT_UILIMIT_*` or MXC `ui`), descendants, network and effective temp policy (`LOCALAPPDATA` virtualization). A retained byte limit alone does not bound bytes produced. |
| Protocol | Explicit input ceiling, bounded frame length, maximum cumulative bytes, monotonic deadline and separate control capacity | Test chunked UTF-8, duplicate keys, unexpected methods, saturation, missing termination, late results and cancellation under load. Fail fast on `401`/`403` rather than waiting out provider retry backoffs (`claude -p` attempts up to 10 retries). |
| Resources | Set process, job, CPU, workspace and output bounds per measured runtime (`< 64 MiB` for native Codex/helpers; `>= 256–512 MiB` for single-process Claude Code; `>= 512–768 MiB` for Node.js Gemini CLI; `>= 1024 MiB` for dual-process OpenCode). Count descendants inside the same limit (use an outer Win32 Nested Job Object over MXC `ProcessContainer`). | Repeat deliberate allocation failure (`24` vs `128 MiB` over MXC; `64 MiB` vs `128+` on Claude; `256 MiB` vs `512` on Gemini; `512 MiB` vs `768–1024` on OpenCode), output limits, storage exhaustion and interrupted cleanup using real notifications. Small failing limits are calibration controls only. |
| Runtime reuse | Stable verified program with a new task identity and independent scratch | Measure fresh identity and steady-state startup separately (`87.33 ms` AppContainer vs `122.5 ms` MXC `spawn+wait` on `codex --version`; `98.23 ms` vs `113.6 ms` on `claude --version`; `753.49 ms` / `1,852.87 ms` MXC wrapper medians on OpenCode `--version` / `acp`; `2,065.86 ms` / `3,186.93 ms` on Gemini `--version` / `--acp`). Keep `mxc-sdk` (`166` crates) isolated from core builds, keep the idle daemon under 15 MiB and account for active workers separately. |
| Qualification record | OS/build, architecture, launcher version, executable identity, effective backend, `ui.disable` posture, mandatory anti-autoexec and telemetry-suppression env (`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`, `GEMINI_CLI_NO_RELAUNCH=true`, `GEMINI_TELEMETRY_ENABLED=false`, `OPENCODE_DISABLE_PROJECT_CONFIG=1`), `MXC_TELEMETRY_COMPONENT_PATH=""` audit, policy version, test date, expiry and observed gaps | Invalidate on updates, provider changes, OS policy drift, revoked permissions or missing controls. Recheck live enforcement at launch (do not trust Codex `windowsSandbox/readiness` inside an outer container). A cached success cannot authorize a new combination. |

### Lessons from open-source implementations

| Reference | Decision for OwnCode |
| --- | --- |
| [T3 Code permission modes](https://github.com/pingdotgg/t3code/blob/6f1fd4a076e999a07e5b21f5626122d33cac1a5a/docs/user/permission-modes.md) and [OpenCode resource permissions](https://opencode.ai/docs/permissions/) | Explain permission choices per task and evaluate every resource in a compound action. Preserve hard restrictions across subagents and requests. |
| [Codex sandbox manager](https://github.com/openai/codex/blob/f7105dae1b3638b8b4726a3c0f66b53f0574d77e/codex-rs/sandboxing/src/manager.rs) and [Windows MXC wrapper](https://github.com/openai/codex/blob/f7105dae1b3638b8b4726a3c0f66b53f0574d77e/codex-rs/mxc-sandbox/README.md) | Separate selection, preparation and actual enforcement. Record a failed start as a failed qualification. |
| [Anthropic sandbox runtime](https://github.com/anthropics/sandbox-runtime/blob/18a8172452da9067dabd9365139dd9209d15e347/README.md#how-it-works) | Plan filesystem and network isolation together. Its dedicated Windows account and filtering requirements are separate operational choices. Do not silently provision either. |
| [Gemini CLI sandbox launcher](https://github.com/google-gemini/gemini-cli/blob/34a994f4e4b4017ff3682df2a6da949073b3cbea/packages/cli/src/utils/sandbox.ts#L620-L640) | Construct a narrow settings view. Do not copy the user's full configuration to solve compatibility. |
| [Bubblewrap](https://github.com/containers/bubblewrap/blob/10041dc38b56305317862a0f69d61f8f2113f774/README.md) and [Linux sandbox design](https://github.com/openai/codex/blob/f7105dae1b3638b8b4726a3c0f66b53f0574d77e/codex-rs/linux-sandbox/README.md) | The caller must build and test the confinement policy. Runtime availability alone cannot qualify a tool. |

<a id="qualification"></a>
## 8. Delivery and release gates

The lab justifies candidate designs. Every product gate remains open. One unavailable connector must not disable unrelated offline features. A release claiming a named integration still requires that integration to pass.

| Order | Deliverable and owner | Required evidence |
| --- | --- | --- |
| I1 · M04, S6 | Keep passive tool discovery. Separate the active MXC probe and bind each approved executable to a verified identity ([M04c](launcher-security-hardening.md#4-staged-delivery-and-acceptance-tests-m04a-m04e)). Runtime and Security enforce grant scope and denial codes. | Opening an untrusted checkout and passive diagnostics (`owncode doctor`) start zero child programs. Unknown capability, stale authority, unpinned helper identity, and uncontrolled/deadlocking probes fail closed. |
| I2 · M04–M05 | Platform team trials one signed helper on a fresh identity with selected input and typed bounded return channels ([M04a–M04e](launcher-security-hardening.md#4-staged-delivery-and-acceptance-tests-m04a-m04e)). Storage owns the cleanup ledger. | Verify identity, positive output, reserve-first ledger ownership, no `WRITE_DAC` ACL lockout, lock/liveness-guarded reconciliation, no ambient registry env leakage (`L6`), typed capture errors (`L4`), positive-controlled clipboard denial (`L5`), no other profile, vault or clipboard access, no task residue available to the next worker, no unapproved network, reliable whole-tree teardown, cleanup after crash, enforceable Nested Job limits, and `MXC_TELEMETRY_COMPONENT_PATH=""` zero-telemetry audit where MXC is enabled. |
| I3 · A04–A06 | Providers qualify installation, vendor login, direct origin and diagnostic paths separately (Codex first in `v0.1`, then Claude Code, Gemini CLI and OpenCode ACP in `v0.2`). | Verify original publisher, incompatible versions, account switching, extension autoloading, scoped OAuth loopback/device-code eligibility, no-tools boundary inside outer containment, effective network scope, cancellation and no credential leakage. Unqualified tools remain setup-only. |
| I4 · A07–A10 | Runtime and desktop rehearse one reviewed request, one private proposal and one selective undo. | Repeat the recording-server and hostile-output cases with real parsers. Reconnect after a crash, revoke during output, preserve manual work and require an independent export decision. |
| I5 · 0.2–0.4 | Add connectors, handoff, disposable project copies, terminal and voice in separate qualifications. | Test exact supported platforms, vendor-controlled additions, local-only behavior, link and path changes, Git hooks, shared metadata, PTY boundaries, microphone access and inference budgets. |
| I6 · 0.5 onward | Separate recipients, workers and budgets before comparison or automation. Qualify hooks, MCP and unattended actions individually. | Verified official direct API only for automated loops. No implicit delegation, release, publication or scheduled action on a changed grant. Require independent review and recovery evidence for each new authority. |

**Next technical proof after planning.** Windows 11 (`26300.10251`) lab studies for all four planned official CLI/ACP providers—Codex (`0.177.4`), Claude Code (`2.1.347`), Gemini CLI (`0.74.0`), and OpenCode (`v2.5.1`)—and the launcher security reproduction (`L1`–`L7`, [evidence](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/launcher-security/README.md)) are complete. Next steps are implementing the staged launcher hardening slices [`M04a`–`M04e`](launcher-security-hardening.md#4-staged-delivery-and-acceptance-tests-m04a-m04e) ([ADR-0014](adr/0014-launcher-security-and-verification-hardening.md)), executing gate `I2` in the hardened Rust launcher alongside the zero-telemetry `mxc-sdk` release audit (`MXC_TELEMETRY_COMPONENT_PATH=""`), running live budgeted API/OAuth verification (including Gemini CLI's WFP proxy pass with configured `security.auth.selectedType`), and completing Windows 10 physical testing.
