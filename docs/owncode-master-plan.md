> **Frozen reference (2026-12).** Planning now lives in [ROADMAP.md](../ROADMAP.md) and GitHub issues. Evidence, D7 trials and verification datasets cited here live in the private [`ownware-dev/owncode-labs`](https://github.com/ownware-dev/owncode-labs) repository.

# OwnCode · Product and engineering plan

**Revision 21 · 17 December 2026 · Launcher security hardening and qualification plan · [OwnCode baseline 9c85c35][base]**

**Next milestone.** [Resume one private draft safely](#next-study) in two clients. A lost save response followed by cancellation must leave the saved text and the cancelled run visible together. The [session plan](recoverable-session.md) defines the offline proof. The [Rune experiment](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-engine-retest.md) remains independent and the renderer decision stays open. First qualify [native peer verification and authorization](daemon-ipc-security.md#qualification) before connecting a real draft. Keep the first demonstration free of external tools. Apply [launcher security hardening](launcher-security-hardening.md) ([ADR-0014](adr/0014-launcher-security-and-verification-hardening.md)) and the [worker isolation gates](agent-isolation.md#qualification) before enabling any connector that executes code.

**Before extending the implementation.** Use [ADR-0013](adr/0013-ci-and-toolchain-contract.md) and the [M01–M02 rollout](ci-and-toolchains.md) to qualify Rust 1.92.0 and stable, and resolve the reproduced `L1`–`L7` launcher defects in [ADR-0014](adr/0014-launcher-security-and-verification-hardening.md) (`M04a`–`M04e`). The [hosted and local review](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ci/README.md) found separate failures in runner allocation, Windows prerequisites and the current compiler claim, while the [launcher security review](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/launcher-security/README.md) reproduced the five engineering-review blockers plus AppContainer `WRITE_DAC` ACL abuse, MXC `CreateEnvironmentBlock` registry leakage, and grant/token validation gaps. Keep the offline proof independent of Windows worker qualification and the Rune source decision.

**Current implementation.** The working tree contains an offline review exercise, [D7 experiments](https://github.com/ownware-dev/owncode-labs/blob/main/tools/d7/README.md), passive PATH discovery, a native Windows launcher and a separate MXC helper. The [17 December review](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/README.md), the [CI study](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ci/README.md), and the [launcher security evidence](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/launcher-security/README.md) record the baseline and exact reproductions. The [four-provider study](agent-isolation.md) remains experimental. The daemon reports health and waits for shutdown. Authenticated IPC, durable product sessions, project edits and live provider calls remain planned. The promise below describes the target product.

> **Try a change in a private draft, review the diff, and apply safely with automatic backup or export a new copy.** Draft revision history and pre-write digest checks protect ongoing edits; when an external editor modifies the source concurrently or a file is locked, OwnCode declines overwrite and falls back to exporting a new copy.

This document proposes product decisions and acceptance criteria. It describes future behavior except where marked as observed. It does not change the [published roadmap][road], accepted [architecture][adr1] (as amended for [Gate D7](#d7)), [provider policy][adr2], [voice decision][adr3], [amended platform policy][adr4], [versioning governance](adr/0005-versioning-channels-and-release-governance.md), [design system](design-system.md), or [localization specification](localization.md). A conflicting implementation needs an explicit decision before development. The document revision is independent of the app version.

**Revision 8 amendments (2026-12-16):** Added [Gate D7 · UI Rendering Engine Comparative Spike](#d7) (and amended [ADR-0001][adr1]) to benchmark tuned **Tauri v2 / WebView2** against native Rust GPU UI options (`anomalyco/rune`, `Slint`, or a custom Ownware `wgpu` + `taffy` + `cosmic-text` + `accesskit` stack) on the `i7-3770` Windows 11 baseline before locking the `v0.1` desktop frontend, keeping `owncode-daemon` strictly UI-agnostic over local IPC.

**Revision 5 amendments (2026-12-16):** (1) **Windows-first v0.1:** Windows x64 (Windows 11 primary, Windows 10 within tested build bounds) is the sole certified target for v0.1; Linux and macOS stay cleanly cross-platform in architecture and non-blocking in preview until physical test hardware is available. (2) **D2 pragmatic delivery:** Retain private draft + exact-span undo as the review engine and keep the NTFS `ReplaceFileW` concurrency proof intact, while allowing explicit user-approved **Apply to file** guarded by digest recheck + automatic pre-write backup/checkpoint (falling back to **Export new copy** on mismatch, lock, or conflict), acknowledging that no desktop OS provides cross-process ACID transactions against non-cooperating editors. (3) **Visual direction:** Adopt **Monolith Editorial (experimental)** per [design-system.md](design-system.md), with native window frames as the verified baseline transitioning to custom Win32 `WM_NCHITTEST` chrome with a native-frame fallback toggle. (4) **Windows OSS signing:** Ship v0.1 Alpha/Preview via GitHub Releases + SHA-256 + Artifact Attestations with transparent SmartScreen notice; target free OSS signing (SignPath.io / Azure Trusted Signing) for Beta/Stable. (5) **WebView2 RAM discipline:** Define Windows idle memory via **Windows Private Working Set** (reporting USS alongside it) and mandate concrete WebView2 mitigation tactics. (6) **Tiered gates:** Separate lean v0.1 engineering/pilot gates from 1.0 formal 30-participant usability studies, multi-key TUF rotation, and multi-OS hardware certification.

| Start here | Read |
|---|---|
| Product and design | [01 · Positioning](#p01) · [02 · First session](#p02) · [03 · Connections](#p03) · [04 · Desktop](#p04) |
| Engineering | [05 · Architecture](#p05) · [06 · Data](#p06) · [07 · Change safety](#p07) · [08 · Trust and costs](#p08) |
| Delivery | [09 · Versions and updates](#p09) · [10 · First release](#p10) · [11 · Roadmap to 1.0](#p11) |
| Validation and management | [12 · Quality](#p12) · [13 · Governance and risks](#p13) · [14 · References](#p14) |

### Validation of the seven decisions

**Recommendation.** Proceed with the offline demonstration, review and export. Keep writes to existing files, unattended work and managed updates disabled until their respective gates pass. The Windows tests below distinguish observations of the actual M0 build, external tools tested separately and disposable simulations of proposed behavior. None of the seven has passed end to end. This document changes no release or security policy.

| Decision and owner | Evidence from this review | Action before release |
|---|---|---|
| [D1 · Connections](#d1) · Product and Providers | **Partial.** Earlier CLI account discovery worked in an empty profile. The [Codex](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/codex-mxc-vs-appcontainer.md), [Claude Code](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/claude-mxc-vs-appcontainer.md), and [Gemini CLI & OpenCode](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/gemini-and-opencode-mxc-vs-appcontainer.md) Windows studies tested all four official CLI/ACP binaries (`codex-cli 0.177.4`, `claude 2.1.347`, `@google/gemini-cli 0.74.0`, `opencode v2.5.1`), OAuth loopback/fallback flows, hook/MCP bypasses (`OPENCODE_DISABLE_PROJECT_CONFIG=1`, `GEMINI_CLI_NO_RELAUNCH=true`), WFP proxy chokepoints and `mxc-sdk 1.2.0` on Windows 11 `26300.10251`. No live adapter or authenticated generation is ready. | Distinguish installed, connected, permitted and verified. Keep contained `v0.1`/`v0.2` CLIs no-tools (blocking untrusted hooks/MCP auto-execution, MSYS2/nested failures, and Node AppContainer `EPERM lstat 'C:\'` on non-PSEC hosts), verify zero-telemetry `MXC_TELEMETRY_COMPONENT_PATH=""` builds, and never switch billing routes implicitly. |
| [D2 · Changes](#d2) · Git and Storage | **Original blind replacement blocked.** [Recorded draft edits](#d2undo) resolved 44 adjacent cases. [New-file export](#d2export) survived controlled NTFS contention. | Prototype draft history, review, **Apply with digest recheck + pre-write backup**, and exclusive new-file export fallback. Require separate evidence per filesystem and recovery path. |
| [D3 · Spending](#d3) · Core | **Conditional.** Serialized reservations held in 40/40 rounds on SQLite. | Prove real pricing bounds, usage reconciliation and persistent admission in the daemon. |
| [D4 · Recovery](#d4) · Storage and Runtime | **Partial.** [Windows experiments](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md) reproduced inconsistent reads, repeated operations after log deletion and a restore with a new pointer still marked preparing. | Prove [history-aware resumption](adr/0008-session-history-after-restore.md) and [committed receipts](adr/0009-local-session-authority.md) in the actual daemon and both clients. Block uncertain effects and exclude temporary content from storage. |
| [D5 · Updates](#d5) · Release | **Conditional.** Revised fixture policy passed 25 cases. A staged two-profile migration recovered after failure. | Require a real signed installer, trusted version checks and recovery for each format. |
| [D6 · Quality](#d6) · Quality and Design | **Partial.** 18 web tests pass across five suites. The sample works in both languages in Chrome. | Retest physical Windows accessibility, DPI, resizing and user tasks. |
| [D7 · UI Renderer](#d7) · Desktop and Architecture | **Open after the [engine retest](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-engine-retest.md).** The new default met the wheel timing target in two of three runs. | Preserve the [local changes](https://github.com/ownware-dev/owncode-labs/blob/main/tools/d7/patches/README.md), isolate the remaining stalls and verify real input, hardware recovery, accessibility and equivalent sessions on both clients. |

**Reading the results.** Go directly to each linked test for the failure, control, solution and remaining proof. A forced interleaving establishes possibility, never a field failure rate. No real credential, paid generation, remote Git write, product publication or change to application source was required. Windows results do not certify Linux or macOS.

**Revision 4 guide.** [Workflow](#p07) · [Open-source projects and libraries](#d2sources) · [Reversal tests](#d2undo) · [Concurrent revisions](#d2state) · [NTFS interruption and export](#d2export) · [What would unblock delivery](#d2exit). Only D2 was retested in this revision. Other results retain their revision 3 scope.

<a id="p01"></a>
## 01 · Who would switch and why

**Primary user.** Someone with a partially edited Git project who wants to try a small change and keep control of the result. A newcomer can try the sample or ask a question with a supported account, without learning terminal commands. The complete managed-edit trial requires separate API access, an eligible file and Git. A terminal user can inspect the same durable run. Measure where these requirements prevent adoption.

**Observed at M0.** Desktop, CLI and daemon build independently on the audited Windows machine. The UI changes language and theme. The provider list is static. There is no session transport, persistent history, working provider or Git recovery path. Linux CI passed for the audited commit. The [macOS runner did not start][ci]. No installation or cross-platform compatibility claim follows from that result.

### Three promises to test in 0.1, scoped by connection

| Reason to try OwnCode | What already exists | Proof required before making the claim |
|---|---|---|
| Preserve ongoing work | [OpenCode snapshots][oc] document the possibility of replacing later edits to an affected file. [T3 Code][t3diff] distinguishes changes by turn. | Demonstrate removing one agent change inside a private draft while retaining the user’s adjacent changes. Prove the source and index are intact. Measure the extra step required to move the result into the project. |
| Understand direct API requests | [T3 Code usage][t3usage] covers costs and quotas. | Remove an attachment, verify its absence from the final payload and block a request above a supported local limit. The CLI cannot provide this same inspection. |
| Start without terminal setup | Multiple providers and [portable handoffs][t3handoff] are already available elsewhere. | On a clean supported machine, connect an existing account or key and complete a real task without typing a command. Reopen the project in another editor with ordinary files intact. |

**Switching strategy.** Try one ordinary folder without changing the existing editor, Git settings or provider credentials. Start with user-selected text input and a reviewed Markdown or patch export. Plain text is untrusted input and conveys no authorship. Defer patch ingestion and structured migration to 0.2. Never import another app’s private database, active permissions or tokens. Test the switching hypothesis before expanding the catalog.

**Scope limits.** Local desktop and CLI, no mandatory Ownware account. No hosted proxy, token resale, full IDE, mobile client, real-time collaborative editing or arbitrary plugin runtime through 1.0. Prioritize reliable recovery over a larger catalog.

<a id="p02"></a>
## 02 · From a fresh install to the first useful change

**Design goal.** The first window asks what the person wants to do. Default to the system language, light or dark preference and a single primary action. Put diagnostics, model parameters, endpoint URLs and executable paths under Advanced. Avoid a mandatory tour or account wall.

```mermaid
flowchart TD
    A["Open OwnCode"] --> B{"Choose a starting point"}
    B --> C["Try a sample locally"]
    B --> D["Open my project"]
    C --> E["Review a recorded change and undo it"]
    E --> D
    D --> F["Restricted preview"]
    F --> G{"Choose a connection"}
    G --> H["Use my account"]
    G --> I["Use my API key"]
    H --> J{"Official tool available?"}
    J -->|Yes| K["Official sign-in"]
    J -->|No| L["Review managed or guided setup"]
    L -->|Verified| K
    L -->|Declined or unsupported| C
    K --> M["Check access and show limits"]
    I --> M
    M --> N{"What can this connection do?"}
    N --> P["CLI with verified restrictions and disclosed limits"]
    N --> Q["Direct API preview and cost consent"]
    N --> R["Keep draft and explain missing access"]
    P --> S["Review answer or export suggestion"]
    Q --> S
    Q --> T["Eligible selection in a private draft"]
    T --> U["Review or undo the suggestion in the draft"]
    U --> V["Compare and export a new copy"]
```

| Screen | What the user sees | What the app does |
|---|---|---|
| 1 · Welcome | **Open a folder** or **Try a sample**. | Use a bundled, disposable sample with a labeled recorded response. No network, charge or real repository. The sample is always available from Help. |
| 2 · Project | Folder name and what the app may read. | In restricted preview, list only permitted local entries. Do not run Git, provider tools, scripts or project configuration. Git status appears only after explicit trust and safe discovery. Offer selected text without Git. |
| 3 · Connect | **I use ChatGPT**, **I have an API key**, **Help me choose**, **Later**. | Ask which account the person already has. Explain eligibility and separate billing. Return to the same draft if sign-in is cancelled. |
| 4 · First task | **Explain selected text** or **Suggest a small fix**. | Identify recipient, access, selected inputs and cost status before sending. Removing input invalidates the preview. Disable unavailable actions with a reason and an alternative. |
| 5 · Review | **Use in draft**, **Remove suggestion**, **Compare**, **Stop**. | Show original, proposal and the user’s edits separately. If the original changed, mark the comparison stale and require fresh review. |
| 6 · Return | **Continue draft**, **Export new copy**, **Open exported copy**. | Recheck trust. A draft action never changes an exported file. A collision offers a different name. No automatic resend, overwrite or account switch. |

**Example copy for a newcomer.** “Your request will send two files to OpenAI. Your API account will be billed. You can remove files before sending.” For a CLI, replace that claim with what is observable. “Codex will receive your prompt. It controls its own account and may collect additional context under its settings.” All UI copy belongs in both locale catalogs when implemented.

**Successful exit without an account.** The example runs from a bundled fixture with no CLI, Git, project access, telemetry or background update checks. Reset returns to the same bytes. A user who declines login can continue the example, export a local draft or leave. No payment, provider signup or real model is implied.

<a id="p03"></a>
## 03 · Connections and installation inside OwnCode

**Decision.** One Connections screen under Settings, also accessible from the composer. A provider is a service. A connector is the integration. A CLI, local engine or model is an installable component. Only show Install when software is actually missing. Every card shows who operates it, where data goes, how it is paid for, its status and one next action.

**Execution eligibility.** [ADR-0011](adr/0011-agent-execution-boundaries.md) separates installation, login, ability to launch and authority to perform a task. Report these independently. A compatible account may still have an unqualified execution path. Show the specific restriction and keep the offline option. Never silently switch the recipient or billing method.

| Path | First action | Verification and boundaries |
|---|---|---|
| 0.1 · [Codex CLI][codex] | **Connect with ChatGPT**. Detect a trusted installation or offer a managed copy. | Use the [official app server][server] over stdio. Verify protocol, account state and the [outer process boundary](agent-isolation.md#qualification) for that installation. Eligibility depends on the account and policy. No unattended operation. |
| 0.1 · [OpenAI API][api] | **Connect with a key**. Open the official key page on request. No local agent installation. | Store the key in the OS vault. Check account access through a documented, non-generative operation if available. Explain [separate API billing][billing]. Validate model access independently. |
| 0.2 · Other direct APIs | Pick Anthropic, Gemini or a tested compatible endpoint. | Separate credentials per origin. Presets hide technical fields. Custom host, proxy and CA settings remain advanced. Each model has its own capability and price record. |
| 0.2 · Other agents | Choose [Claude Code][claude], [Gemini CLI][gemini] or [OpenCode via ACP][ocacp] as each qualifies. | Validate actual protocol, supported OS, auth and cancellation. Use vendor setup when managed installation is unsupported. On Windows (`26300.10251`): **Claude Code `2.1.347`** ([lab](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/claude-mxc-vs-appcontainer.md)) requires `--tools "" --setting-sources "" --strict-mcp-config --no-session-persistence`, `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`, `ui.disable: true`, `>= 256–512 MiB` Bun cap, and no MSYS2 `Bash` (`0xC0000022`). **Gemini CLI `0.74.0`** ([lab](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/gemini-and-opencode-mxc-vs-appcontainer.md)) requires MXC PSEC (Node.js fails AppContainer with `EPERM, lstat 'C:\'`), `GEMINI_CLI_NO_RELAUNCH=true`, `GEMINI_TELEMETRY_ENABLED=false`, `ActiveProcessLimit = 2` (blocking `6x powershell.exe`), `ui.disable: false, clipboard: "none"`, `>= 512–768 MiB`, `>= 5 s` probe timeout, and no `icacls /setintegritylevel Low`. **OpenCode `v2.5.1`** requires `OPENCODE_DISABLE_PROJECT_CONFIG=1` (blocking `<repo>/opencode.json` local MCP RCE), `OPENCODE_DISABLE_AUTOUPDATE=1`, `ActiveProcessLimit >= 3` (self-spawns `serve --stdio`), `ui.disable: true`, `>= 1024 MiB` for dual Bun processes (`~535 MiB` commit), and either MXC direct user install or a staged AppContainer copy. Do not assume all agents speak ACP. |
| 0.2 · Local inference | **Use this computer**. Start with an existing [Ollama][ollama] service. Offer engine setup and a separate model picker. | Show disk, memory estimate, CPU/architecture, license and download size. A local endpoint is not proof of offline inference. Verify the model and explicitly prohibit cloud fallback in local-only mode. |

**Capability test for 0.1.** Hold the task constant across three paths. The sample simulates undo on disposable data. A supported CLI account can ask about pasted or selected text, review an answer and export it. Start the CLI outside the project, with project tools, commands and additional integrations disabled. Verify this boundary on each supported version. If it cannot be enforced, offer setup and the offline example only. Never imply that OwnCode can inspect the CLI’s internal traffic or enforce an API price cap there.

The direct API can return a proposal for [managed review](#p07), with no model tools in 0.1. A ChatGPT login never authorizes API billing. Explain this before sign-in and again before the first paid request. On disconnect, stop new requests, invalidate approvals, distinguish pending charges from drafts and offer to forget only the selected credential. Changing account, origin or model always requires a fresh review.

### 3.1 · Account flow for Codex

1. Detect known installations without executing them. Verify identity, supported version, permissions and source before launch. Show path, publisher and owner. Exclude the open project and untrusted search paths. Offer repair or official setup if verification fails.
2. Only after verifying the execution boundary, start the validated tool in a neutral directory with its reviewed environment. On Windows 11 with verified native PSEC (`tier == "base-container"`, `needs_dacl_augmentation == false`), prefer MXC `ProcessContainer` wrapped in a Win32 Nested Job Object (`ui.disable: false, clipboard: "none"`, host `LOCALAPPDATA` preserved for `AC\Temp` virtualization while isolating `CODEX_HOME` and `USERPROFILE`); on Windows 10 or non-PSEC hosts use Hardened AppContainer (`JOB_OBJECT_UILIMIT_*`). Keep local tools/shell disabled: do not trust `windowsSandbox/readiness` inside an outer container because nested `codex sandbox` failed in all tested modes (`0x80070005`, `0x800706D9`, `os error 5`, `no home dir`). Initialize the documented protocol and read account status using `account/read` without requesting token refresh. A successful version probe means installed, nothing more.
3. If needed, use `account/login/start` with the supported ChatGPT flow. On PSEC hosts, temporarily scope `ingress.hostLoopback: "allow"` exclusively to the active login attempt so the browser callback on `127.0.0.1:1455` reaches `codex.exe` without admin rights (reverting to `hostLoopback: "deny"` for tasks). Because AppContainer blocks host-to-container loopback without forbidden admin `LoopbackExempt`, offer the documented device-code flow on non-PSEC hosts when supported and permitted, or stop at setup. Open the provider URL in the default browser; the official app server owns the callback. Never ask for a ChatGPT password, browser cookie or OAuth file.
4. Correlate `account/login/completed` with the pending attempt. Handle cancellation, timeout, workspace selection and policy denial. Recheck account state and model capabilities. Do not write auth URLs, codes or tokens to history or logs.
5. Show **Connected** and the effective mode. Offer an optional small generation test only after disclosing the sample content and possible charge. Disconnecting locally must not silently sign the user out of a shared CLI. Offer separate instructions for vendor logout and server-side revocation.

**Verification is optional and networked.** Explain the destination before probing an account. Access to a model list does not prove generation will succeed. A paid test follows the same approval, budget and cancellation rules as a real task. Bind every callback to the active connection attempt. Discard late responses from a cancelled attempt.

<a id="d1"></a>
### D1 · Connection tests and decisions

**M0 and the current catalog.** The historical [catalog][catalogbase] grouped compatible endpoints with OpenAI. The reviewed [working tree](../crates/owncode-providers/src/lib.rs) lists five planned rows. OpenAI has its own row. Compatible endpoints and official CLI clients have automation disabled. Passive PATH discovery reports unverified installations. A separately discovered MXC helper can still launch during `doctor`. [Close that gap](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/README.md#what-still-blocks-confidence) before making a zero-execution claim. A catalog entry establishes neither transport nor live eligibility.

In a separate disposable profile, Codex CLI 0.177.4 generated 333 schema files. The [official app server][server] initialized over stdio. Both `account/read` calls with refresh disabled reported no account and required authentication. Cancelling a random, nonexistent login returned `notFound`. The exported completion schema requires success but allows the login ID to be absent. Only accept a matched active attempt and independently recheck account state. An ambiguous callback cannot bind an account.

In the follow-up [Codex MXC vs AppContainer study](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/codex-mxc-vs-appcontainer.md) on Windows 11 `26300.10251`, `codex app-server` failed at `state_5.sqlite` migration 23 (`SQLITE_CANTOPEN`) when `LOCALAPPDATA` was overridden, and succeeded (`rc=0`, `333.0 ms` AppContainer / `446.6 ms` MXC wrapper) when host `LOCALAPPDATA` was preserved with an isolated `CODEX_HOME`. Under MXC `ui.disable: true`, `codex.exe` exited `0xC0000142` (`STATUS_DLL_INIT_FAILED`), whereas `ui.disable: false, clipboard: "none"` succeeded (`164.9 ms`). Browser callback probes to `127.0.0.1:1455` timed out across all AppContainer capability combinations and succeeded (`HTTP 400`) under MXC with `hostLoopback: "allow"`. Nested `codex sandbox` inside both outer containers failed in `4/4` combinations even though `windowsSandbox/readiness` still reported `ready`.

**Independent HTTP recorder.** Eight loopback requests used synthetic content. Deleting only the attachment still transmitted its marker through an old summary. Rebuilding the selection removed the marker in all seven remaining requests. The clean body matched its preview hash. A truncated stream lacked completion. Tests observed 401, 403, 429, a 307 without follow-up and a timeout after one arrival. These are controls for a future connector.

**A04–A07.** Separate catalog metadata, installed binary, account, model permission and proven restrictions. Require verified official direct credentials and an explicit destination policy for automation. Rebuild every derivative when a source is removed. Before release, test a live approved login, actual refusal, account switch, denied model, browser return and a real budgeted response. No authenticated generation was run here.

### 3.2 · Component ownership and supply chain

| Owner | Install and update policy | Removal |
|---|---|---|
| OwnCode | Approved, versioned, user-local package in a private app directory. No system PATH changes by default. | Remove only files recorded as owned. Keep conversations unless explicitly deleted. |
| User or package manager | Reuse after confirmation. Offer an official upgrade link or hand off to the original package manager. | Disconnect the profile. Leave the installation untouched. |
| Vendor installer | Show publisher, privileges, source and instructions before handoff. Rediscover when the user returns. | Open the official uninstall instructions. |
| Remote or browser service | Connect or open official setup. No binary download. | Forget local credentials and explain any remaining remote authorization. |

**Catalog contract.** Ship a signed starter catalog with the app. Each entry specifies component ID, publisher, version, supported OS and CPU, minimum app and protocol versions, official source, file size, digest, signature or provenance policy, license, dependencies, expected files, health probe, owner and recovery method. Record release sequence, expiration and revocations. A catalog update may select an audited installer type already built into the app. It cannot deliver executable scripts, arbitrary command lines or new adapter code.

**Installation policy.** Prefer a vendor-provided, verifiable standalone artifact for the exact target. Review licensing and redistribution before mirroring. If integrity, platform support or consent cannot be established, offer official guided setup. Never run a downloaded shell pipeline. Do not install Node.js, Git, WSL, a driver or a package manager silently. If Git is missing, offer Help me install Git and keep read-only functions available.

```mermaid
flowchart LR
    A["Detect"] --> B["Review source, size and rights"]
    B --> C["Consent"] --> D["Download to staging"]
    D --> E{"Verify"}
    E -->|Pass| F["Isolated probe"]
    E -->|Fail| X["Reject and retain previous version"]
    F --> G{"Healthy?"}
    G -->|Yes| H["Activate for new sessions"]
    G -->|No| X
```

**Operational details.** Serialize install, repair and removal per component. Check available disk for download, extraction and recovery. Show progress, bytes, cancel and retry. Resume only for the same artifact and revalidate the entire download. Reject unsafe paths, links and oversized extractions. Probe under a deadline with no project credentials. Switch the active version atomically where supported. Keep the prior trusted version until checks pass. Existing sessions keep their pinned tool unless revoked. Persist phase and ownership so a restart can clean up or resume safely.

The installation lock covers the actual directory and all profiles using it. Block removal while a version is in use. A known critical revocation disables new launches, stops affected work safely and prevents rollback to that version. If no trusted replacement is available, retain drafts and show official recovery instructions.

### 3.3 · Status and recovery

Keep installation, sign-in, model access and service availability separate. Display the first actionable problem. Never label a profile Ready from a version string alone. Each error includes a plain-language explanation, the effect on the draft, one primary recovery action and expandable redacted details.

| Condition | Primary action | Safe behavior |
|---|---|---|
| Missing or unsupported tool | Install, choose another copy or open official setup | Preserve the project and draft. Explain unsupported platforms before download. |
| Offline, proxy or TLS error | Retry or open network settings | Keep local history available. Never disable certificate checks. |
| Locked or missing vault, expired login | Unlock or sign in again | Only a direct key may be explicitly used once in memory. No plaintext fallback, unattended use or managed edit without secure recovery. |
| Wrong organization or denied model | Switch account or choose an allowed model | Keep the selected destination until the user explicitly changes it. |
| Rate limit or exhausted balance | Show retry time or open official billing | No automatic switch to a paid account. Do not replay a possibly billed request. |
| Failed verification, full disk or interrupted setup | Explain the cause and offer repair | Keep the last trusted component. Never offer an unsafe override. |

<a id="p04"></a>
## 04 · Desktop experience and platform decisions

**Work surface.** Keep project, branch, provider and effective permissions visible. The center holds the conversation, review and composer. The left column lists projects and sessions. The optional right panel holds changes, context, cost and restore points. Use full-page settings with search for Connections, Privacy, Usage, Appearance, Storage, Updates and Help. Hide unfinished actions.

| Width in logical pixels, proposed | Layout and interaction |
|---|---|
| 1,180 and above | Three panes if requested. Constrain reading width, allow diff expansion and persist pane sizes per display. |
| 760–1,179 | One sidebar and the conversation. Inspect changes in a drawer or replace the conversation temporarily. |
| 500–759 | Single column, compact toolbar and accessible project switcher. |
| 330–499 | Stress target for desktop snapping. Wrap actions, stack comparisons and keep Stop visible. No horizontal page scroll. |

**M0 mismatch.** The [desktop configuration][shellbase] sets a minimum of 820 × 540. A narrower web preview cannot prove that a packaged window can snap to 500 pixels. M03 must resolve the native constraint and verify that dialogs, permission details, Stop and the composer remain reachable at the proposed minimum on each platform.

**Visual direction.** Adopt **Monolith Editorial (experimental)** as specified in [design-system.md](design-system.md): anti-halation charcoal surfaces (`#101010` / `#161616` / `#1E1E1E` dark; `#F5F4F0` / `#EAE8E2` / `#FFFFFF` light), high-contrast monochrome primary actions (`#F5F5F3` on `#101010` dark; `#101010` on `#FFFFFF` light), surgical crimson (`#F05252` dark / `#B91C1C` light) reserved for active status/recording accents, firm `4px–6px` architectural corners, and neutral typographic styling for reasoning/tool blocks (avoiding generic AI blue/purple gradients). Start with verified WCAG 2.2 AA contrast (`>= 7.0:1` primary text, `>= 4.5:1` secondary/muted text and semantic status, `>= 3.0:1` essential non-text indicators). Use labels and symbols alongside color and never rely on a faint separator for focus.

**Contrast check on opaque sRGB pairs.** Verified Monolith Editorial pairs yield >14:1 for primary text in both themes, >5.0:1 for muted text, >14:1 for primary action labels, and >4.7:1 for surgical crimson and semantic status colors against all three surface tiers (`Canvas`, `Sidebar`, `Surface`). Enforce these ratios continuously with automated token tests. Never interpolate theme tokens (`transition-colors`) across theme switches.

**Interaction rules.** Native window decoration is the first supported path. Ask the native shell for platform and capabilities. Persist language, theme, font size and pane state before first paint. Support keyboard-only setup, 200% zoom, reduced motion, visible focus, text selection, screen reader summaries, IME composition and Portuguese dead keys. The language control includes its visible label in its accessible name. Govern all translations under [localization.md](localization.md): `en.json` as canonical source, 100% AI-driven hash-incremental translation pipeline with DNT technical glossary, lazy-loaded non-active catalogs (`0 MB` idle overhead), and six mandatory CI validation gates (key parity, placeholder/plural integrity, `1.45x` expansion budget, injection hygiene, `Intl` formatting, and human override lock).

**D6 · Historical UI defects at 9c85c35.** Chrome 159 loaded both locales at seven viewport sizes each. The 224 px sidebar persisted at all widths. At 500 × 540 there was no horizontal overflow. At 330 × 540 and 250 × 270, the document extended 61 and 141 px beyond the viewport respectively, with one button beyond the right edge. The [original 820 × 540 minimum][shellbase] has since changed to 500 × 540. Treat smaller sizes as browser stress tests.

Both locales started dark despite a simulated light system preference. Keyboard toggles worked, then reset after reload. The language button exposed “Language” or “Idioma” without its visible locale in the name. The sidebar contained no interactive controls and folder opening was disabled. In 11 of 12 theme switches the language button’s computed contrast dipped below 4.5 to 1, with a minimum sample of 1.015 to 1. The 150 ms transition remained even with reduced motion. These samples identify a transient defect. Full accessibility review remains open.

**M03 fix and retest.** Apply the foreground and background together without interpolating between themes. Honor system preference before paint and persist explicit overrides. Match visible and accessible labels, collapse the sidebar at narrow widths and test all controls at 200% zoom. Repeat the viewport and frame checks in packaged WebViews with keyboard and screen readers.

| Environment | Requirements for a supported build |
|---|---|
| Windows 11 | Native caption controls, [Snap Layouts][snap], mixed DPI, system menu, high contrast and WebView2 checks. Optional Mica with solid fallback. |
| Windows 10 | Solid surfaces, classic snapping and explicit tested edition, build and WebView2 floor. Publish actual support boundaries given [OS lifecycle][win10]. |
| macOS | Preserve traffic lights, native menus, Cmd shortcuts, fullscreen and Spaces. Test toolbar insets before overlay. [Liquid Glass][glass] only via supported native APIs with reduced transparency and older release fallbacks. |
| GNOME, Ubuntu, Mint | Verify GNOME and Ubuntu Yaru, Cinnamon on Mint, system fonts, GTK button order, theme switches, X11 and Wayland where available. |
| KDE, COSMIC, Sway, Hyprland | Test floating and tiled layouts, fractional scale, dialogs and keyboard focus. Respect [negotiated decorations][wayland] and [desktop preferences][portal]. Never assume server decorations or force saved geometry in a tiling session. |

A single platform adapter reports available features. A distribution name is diagnostic context. Avoid one custom shell per distribution. Keep the native frame if custom drag, maximize, focus or accessibility behavior cannot be verified.

**Reconcile with [ADR 0004][adr4] and [Design System](design-system.md).** Windows x64 is the first certified target for `v0.1`; Linux and macOS remain architecture-ready and non-blocking in preview until verified on physical hardware. Keep native window frames (`decorations: true`) as the verified baseline while rolling out custom Win32 `WM_NCHITTEST` chrome (`DwmExtendFrameIntoClientArea`, `DWMWCP_ROUND`, Snap Layouts) with an explicit native-frame fallback toggle. Start with a usable minimum width of `500` logical pixels (keeping `330` as a browser stress case). At 200% zoom allow vertical scrolling and independent diff scrolling. Announce streaming progress in batches without moving focus away from Stop.

<a id="d7"></a>
### D7 · UI Rendering Engine Comparative Spike

**Current decision.** Prioritize the editable Rune trial on Windows and retain the existing product client. In the [same-binary comparison](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-engine-retest.md), median wheel p95 fell from 28.08 to 14.41 ms with both engine changes enabled. The three default runs measured 26.01, 14.08 and 14.41 ms. Test timing alone against the default and retain the failures in the sample. The independent benefit of delaying cursor changes remains unproven. Require a reproducible [source reconstruction](https://github.com/ownware-dev/owncode-labs/blob/main/tools/d7/patches/README.md) and the outstanding interactive checks before switching the product.

**Earlier foreground baseline.** The [foreground series](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-foreground.md) measured the composed list on the 75 Hz monitor. A bounded Windows compositor wait reduced scroll p95 from 27.10 to 13.88 ms across the first three observations per mode. The text excerpt p95 reached 13.66 ms. The normal directed wheel path reached 27.91 ms. Foreground idle private working set was 11.78 MB at the median. A [local source build](https://github.com/ownware-dev/owncode-labs/blob/main/tools/d7/README.md#foreground-presentation-and-local-sources) corrects the rapid dead-key crash. Keep the ownership and license conditions in [ADR-0007](adr/0007-owning-the-rune-trial.md) and require the outstanding checks before switching the product.

**16 December result.** Median private working set for the paired five-minute run was **90.52 MB on WebView2** and **38.02 MB on Rune**. WebView2 crossed the cap in 45 of 61 observations. Rune automatically used DX12 software rendering on the Intel HD Graphics 4000 machine. Both reached row 1,000 through different drivers. Keep Tauri for the offline pilot and prioritize Rune for the next physical foreground test. No renderer has passed all criteria. Candidate C was assessed for schedule only.

**Earlier compatibility experiment.** The [direct CPU trial](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-rune-performance.md) measured 11.76 MB median private working set in a separate five-minute run. With directed wheel messages the median of three p95 intervals fell from 40.53 ms on WARP to 14.74 ms on direct CPU. With the original scroll timer, direct CPU still measured 18.39 ms. These intervals end at the application frame callback on an inactive desktop. Use the foreground series above for desktop image timing.

**Run status.** Use [the Windows report](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-windows.md) for the initial comparison. The table below records initial hypotheses. The desktop still uses Tauri and React. The native example uses the Rust [Rune framework](https://github.com/anomalyco/rune) behind [OpenCode Rune](https://github.com/anomalyco/opencode-rune). Its Windows stack includes AccessKit, text editing and selection primitives. Verify each interaction in OwnCode. Keep experimental browser arguments confined to the D7 build.

**Why D7 exists.** The M0 shell opened six Chromium child processes on Windows 11 (`i7-3770`). Short launches used `84.29 MiB` (~88.38 MB) Private Working Set. Five-minute USS reached `86.70 MiB` median and `96.73 MiB` peak. The original shell and a loaded synthetic thread are different workloads. Compare A and B under the same conditions. Keep the proposed daemon contract renderer-independent.

**Controlled Spike Workload.** Build one minimal prototype window using identical Monolith Editorial tokens, a `1,000`-message synthetic thread, one collapsible diff view, multi-block selectable text, and a focused composer supporting Portuguese dead-key input (`á`, `ã`, `ç`, `ê`, `ô`), benchmarked identically across three candidates:

| Candidate | Stack & Dependency Model | Primary Hypothesis & Risk to Measure |
| :--- | :--- | :--- |
| **A · Tuned Tauri v2 + WebView2** | Existing OS WebView2 with restrictive `additional_browser_args` (disabling unused translation, autofill, heavy spellcheck, and background services), virtualized lists, and zero-MB lazy loading. | Lowest implementation risk and built-in selection/UIA/IME; test whether idle Windows Private Working Set reliably stays `< 70 MB` (hard ceiling `< 90 MB`). |
| **B · Open-Source Native Rust UI** (`anomalyco/rune` or `Slint`) | Zero WebView2/DOM at startup; direct GPU or native widget pipeline in Rust. | Expected `~20–45 MB` idle footprint; evaluate upstream API stability, licensing fit (`MIT`), DX12/fallback stability on `i7-3770` class hardware, and PT-BR IME/UIA completeness. |
| **C · Custom Ownware Rust GPU Engine** (`wgpu` + `taffy` + `cosmic-text` + `accesskit`) | Zero external UI framework lock-in; Ownware-owned rendering pipeline. | Maximum long-term sovereignty and minimal runtime footprint, weighed strictly against multi-month engineering schedule risk for `v0.1` delivery. |

**Mandatory Quantitative Pass/Fail Criteria:**

| Criterion | Required Passing Threshold |
| :--- | :--- |
| **5-Minute Idle Memory** | `< 70 MB` target, `< 90 MB` decimal hard cap (reported as both Windows Private Working Set and USS across the full process tree); `1,000`-message scroll `<= 220 MiB`. |
| **GPU & Modest Hardware Compatibility** | Smooth `60 Hz` (`p95 <= 16.6 ms`) on modern DX12 GPUs **plus** verified safe fallback (WARP/software or DX11) on older integrated GPUs (`i7-3770` baseline) with zero shader stalls or startup failures. |
| **Text Selection & Portuguese IME** | Multi-block Markdown/code selection, copy/paste, `200%` scaling, and verified Windows dead-key composition (`á`, `ã`, `ç`, `ê`, `ô`). |
| **Windows Accessibility** | Functional Microsoft UI Automation (UIA) tree, keyboard-only `Tab` traversal, visible `:focus-visible` indicators, and screen-reader announcements. |
| **v0.1 Delivery Schedule Gate** | Documented engineering estimate to reach `v0.1` scope parity; if a custom GPU engine compromises `v0.1` timeline without an overwhelming gain over the best passing candidate, ship `v0.1` on the fastest passing candidate and attach an optional native Rust UI client to the unchanged `owncode-daemon` IPC in `v0.2+`. |

<a id="p05"></a>
## 05 · Architecture and ownership

Keep the Rust 2024 workspace, Tokio daemon, Tauri v2 shell, React 19, strict TypeScript and semantic CSS. Keep one deployable local service. Context selection, installation and cost management start as modules inside existing crates. Extract a crate only when it has a stable, independently testable boundary.

The [proposed code organization](engineering-standards.md#2-dependency-direction) describes target imports, test placement and ownership of errors. The table below is the intended split. The current CLI still constructs a launcher, and the runtime exposes protocol health directly.

```mermaid
flowchart TD
    U["React UI"] -->|Scoped commands| T["Tauri host"]
    T --> P["Authenticated local IPC"]
    C["owncode CLI"] --> P
    P --> D["owncode-daemon"]
    D --> R["Runtime and session coordinator"]
    R --> B["Core policies and budgets"]
    R --> G["Git and file operations"]
    R --> S["Storage and event log"]
    R --> A["Provider adapters"]
    R --> I["Component manager"]
    S --> Q["SQLite"]
    S --> V["OS vault"]
    A --> H["Direct API"]
    A --> O["Official CLI or ACP"]
    I --> K["Verified packages"]
```

| Existing unit | Authority and deliverables |
|---|---|
| `owncode-core` | Pure decisions, permissions, cost arithmetic, limits and state transitions. Inject clocks and IDs. No I/O. |
| `owncode-protocol` | Request, response, event and error schemas. Compatibility fixtures and generated TypeScript. Never edit generated bindings manually. |
| `owncode-daemon` | Per-profile process lock, private listener, migration ownership, session discovery, readiness, shutdown and upgrade coordination. |
| `owncode-runtime` | Session state, context assembly, permission checks, cancellation, bounded queues, process trees, job reservations and component lifecycle. |
| `owncode-launcher` | Consume a validated grant, enforce OS-specific isolation and supervise staging, teardown and quarantine. Keep provider policy outside this crate. |
| `owncode-mxc` | Isolated Windows helper workspace with a private contract, separate lockfile and independent build and audit. |
| `owncode-providers` | Provider-specific requests, capability negotiation, streaming parsers, auth status, cancellation and normalized usage. No independent policy escalation. |
| `owncode-storage` | Migrations, local projections, vault references, retention, exports and backup validation. |
| `owncode-git` | System Git, index preservation, worktrees, review, recovery, remote state and later GitHub operations. |
| `owncode-voice` | Optional capture and transcription boundary in 0.4. Keep inference and large libraries in a separate process. |
| `owncode-cli` and `apps/desktop` | Two clients for one authority. Native host holds IPC credentials. UI receives only scoped operations and sanitized event data. |

**Authority.** The runtime must obtain a core policy decision for every effect, regardless of which arrow leads to the adapter. A grant is scoped to one principal, profile, connection, checkout and action as applicable. Preserve existing denials when requests pass through the CLI, resume after a crash or arrive from a second window. Keep policy checks and persistence outside UI and provider callbacks.

### Transport and session lifecycle

**Proposed session contract.** [ADR-0009](adr/0009-local-session-authority.md) and the [session plan](recoverable-session.md) specify the first incompatible IPC revision. Keep a live profile lock outside restorable data. Verify the connected peer separately from the launcher. A receipt confirms one command. Only an applied snapshot or contiguous events advance a client's view. A late receipt must never erase a newer cancellation.

**Proposed trust boundary.** [ADR-0010](adr/0010-local-ipc-trust.md) and the [daemon security plan](daemon-ipc-security.md) separate OS identity, authenticated membership and authority to perform an action. The launcher PID, client name and the ability to open a pipe cannot convey permission.

- **Discovery.** One unprivileged owner per user, profile and channel. On Windows use independent local-only, single-instance pipe names with reusable handles, an explicit logon ACL and a separate account check. On Unix use a private runtime directory and pathname socket. Validate both peers. Keep native bootstrap material outside JS, command lines, inherited environments, logs and backups. No network fallback.

- **Shared resources.** Rotate membership credentials on launch, renewal and managed activation. Scope client access to the authenticated session. Serialize mutations across profiles and channels by physical resource identity, including shared Git metadata and installations. Lock in a fixed order with timeouts. Share no grants or database handles. This coordinates OwnCode clients only. Local malware acting as the same user is outside this boundary.
- **Compatibility.** Evaluate credential-generation-specific mutual TLS 1.3 over native local IPC. Require exact protocol selection and explicit scope binding before bounded length-prefixed application JSON. Negotiate an overlapping protocol range, capabilities and frame limit. Reject incompatible clients with upgrade guidance. Treat today’s v1 health stub as a fixture. Bump the protocol on the first incompatible change.
- **Commands.** Correlate messages by `request_id`. Commit local state, the authorized operation identity, argument digest, preconditions, receipt and event together. Commit intent and any reservation before an external action. Recheck authority on duplicate requests. Return pending or the recorded outcome, reject mismatches and never repeat an expired or uncertain operation. Only the first unexpired decision on the same approval revision wins across clients. Invalidate stale dialogs. Version CLI JSON independently of help text.
- **Events.** Include history ID, session ID, session cursor, schema revision, UTC time and bounded payload. Include run ID and sequence for run events. A user can edit a draft before or after a run. Subscribe before reading the projection and cursor in one transaction. Release the reader before delivery, then catch up and recheck the durable tail even if the final notification was lost. [ADR-0008](adr/0008-session-history-after-restore.md) proposes resuming from a cursor only after confirming the authorized profile, history, session and retained range. A history mismatch, retention gap or invalid position requires a fresh snapshot. Preserve unsent edits separately. Use decimal strings for large 64-bit counters crossing JSON into JavaScript.

- **Schema gap at M0.** The [current core events][coreevents] do not fully describe blocked attempts or unresolved effects. Keep lifecycle, stop reason and settlement distinct. Preserve turn and budget limit reasons. Exclude private reasoning and raw tool output from durable projections. Negotiate the revised contract and test old clients before relying on new states.
- **Shutdown.** Close detaches a viewer. As [ADR 0001][adr1] anticipates, an approved durable run can finish after the last window closes, within its original time and spending limits. Warn before closing and offer Stop. New approvals wait for an authenticated client and expire without consent. Never approve on disconnect. Stop covers one run. Quit All lists active work and requests cancellation. Bound stream draining, process cleanup and idle time. Use Windows Job Objects or Unix process groups. Temporary sessions end on disconnect. Reconcile on forced exit before accepting new effects.

```mermaid
stateDiagram-v2
    state "Checking" as Checking
    state "Active" as Active
    state "Waiting for approval" as Waiting
    state "Stopping" as Stopping
    state "Reconciling" as Reconciling
    state "Blocked" as Blocked
    state "Cancelled" as Cancelled
    state "Completed" as Completed
    state "Failed" as Failed
    state "Closed with pending effects" as Unknown
    [*] --> Checking
    Checking --> Blocked
    Checking --> Cancelled
    Checking --> Active
    Active --> Waiting
    Waiting --> Active
    Waiting --> Stopping
    Active --> Stopping
    Active --> Completed
    Active --> Failed
    Active --> Reconciling
    Stopping --> Cancelled
    Stopping --> Reconciling
    Reconciling --> Completed
    Reconciling --> Failed
    Reconciling --> Cancelled
    Reconciling --> Unknown
    Blocked --> [*]
    Completed --> [*]
    Failed --> [*]
    Cancelled --> [*]
    Unknown --> [*]
```

Drafts precede runs. A rejected check ends that attempt. Denial, timeout and Stop revoke unused approvals. Commit one terminal state by conditional revision update. Cancellation after dispatch cannot prove that a charge or write was prevented. Reconcile in-flight operations by local evidence or an authorized status query. Bound the wait, show unresolved effects separately and retain reservations. A late receipt updates the effect ledger without reopening the run. Reconnect reads state and never resends work.

<a id="p06"></a>
## 06 · Data, migrations and recovery

**Decision.** The daemon owns SQLite in a private per-profile local directory, separate from repositories, synchronized folders, developer builds and temporary test profiles. Use a dedicated writer thread, bounded work queue and short read transactions. Start with WAL, foreign keys per connection, bounded busy timeout and full synchronization for authoritative data. Validate the actual library and [WAL reset fix][wal] on each build target. Benchmark a bundled SQLite build against the system library before selecting the shipping dependency.

```mermaid
erDiagram
    LOCAL_PROFILE ||--o{ CONNECTION : configures
    LOCAL_PROFILE ||--o{ WORKSPACE : knows
    WORKSPACE ||--o{ CHECKOUT : has
    LOCAL_PROFILE ||--o{ SESSION : owns
    WORKSPACE |o--o{ SESSION : groups
    CHECKOUT |o--o{ SESSION : hosts
    SESSION ||--o{ MESSAGE : displays
    SESSION ||--o{ RUN : contains
    CONNECTION |o--o{ RUN : serves
    SESSION ||--o{ EVENT : orders
    RUN |o--o{ EVENT : emits
    SESSION ||--o{ COMMAND_RECEIPT : retains
    SESSION ||--o{ DRAFT : holds
    DRAFT ||--|{ REVISION : tracks
    RUN ||--o{ OPERATION : requests
    OPERATION ||--o{ APPROVAL : requires
    OPERATION ||--o{ CHECKPOINT : protects
    RUN ||--o{ USAGE : records
    RUN ||--o{ RESERVATION : holds
    SESSION ||--o{ ARTIFACT : references
```

| Record | Required invariant |
|---|---|
| Scope and identity | Local profile owns the database and one active history ID. An offline fixture has no connection, credential or billable dispatch. Connection selects a service, account and opaque vault reference. Each provider run freezes exactly one secret-free connection revision. A session can start without a Git checkout. Enforce same-profile references and matching workspace. Revalidate trust on root, account or configuration changes. |
| Session, run, message and event | Keep the session tail and discarded prefix independently of retained rows. Unique cursor per session and unique run and sequence pair for run events. Page by cursor. Coalesce replaceable progress while preserving decisions and terminal events. |
| Command receipt | Scope operation IDs by authenticated owner, profile, channel, history and session. Keep compact retry guards independent of event deletion. A receipt records a historical position without a cascading reference to the replay log. |
| Operation and approval | Bind permission to exact resource, action digest, principal, run, expected version and expiry. Keep intent and outcome separate. |
| Artifact, revision and checkpoint | Profile, session, base identity, revision, parent, actor, exact byte span, prior and resulting digests, protected content references, retention and resolution. Keep external publication receipts separate. Never store raw changes in ordinary event or diagnostic logs. |
| Usage and reservation | Integer monetary subunits, currency, price revision and vendor request ID. Distinguish cumulative from incremental usage. |
| Maintenance | Track migration checksums, schema versions, component ownership, installation phase and pending external effects separately. |

**Migration and restore procedure**

1. Hold the profile lock. Block new effects and garbage collection. Flush the writer and pin the immutable files referenced by the committed snapshot. Check free space, supported schema and engine. Pair the [SQLite backup][backup] with the matching files, a generation ID and an integrity manifest. Verify a staged restore before marking it usable. A missing artifact, interruption or failed validation leaves the last good copy intact.
2. Apply numbered immutable migrations and the version marker in one transaction where supported. For large rewrites build a staged copy, check integrity and foreign keys, then activate with a recoverable swap. Keep pre-upgrade data until validation succeeds.
3. Separate same-device disaster recovery from portable import. Restore in isolation. Validate authenticity for local recovery, schema, path confinement, expanded sizes, hashes, foreign keys and content references. An import is inert, even with correct hashes. Copy only allowed records into a fresh database. Never activate jobs, trust, credentials, device identity or approvals from either copy. Preview changes and reconnect explicitly.
4. On disk failure stop new effects, keep the last committed cursor visible and offer repair or export. Monitor WAL growth, long readers and actual writes per task. Never hold a transaction across network calls or human review.

5. Compare the restored generation with later local operation records before resuming. Preserve revocations, completed effects and spending after the backup. Never replay an outbox, move files back or reset a budget just because a backup is older. If later evidence is unavailable, mark balances unknown, block automatic activity and require reconciliation before new capped work. A restore cannot reverse a provider charge or GitHub action.

**Proposed defaults.** Local history until deleted with optional 7, 30 or 90 day expiry. Redacted diagnostics rotate at seven days or 20 MiB, whichever comes first. Recovery targets 14 days or 1 GiB per profile. Protect before-images with a profile key in the OS vault. Validate access before every edit. Explain the loss of undo if the key is lost. Warn before expiry and never purge unresolved operations automatically. If retention cannot be met, pause new writes and offer export. Keep audio and private reasoning out of history.

**Temporary conversation.** In 0.1 offer this only for direct questions, with no file writes or cross-client resume. Keep content in memory, outside durable events, previews on disk, search, diagnostics and backups. Disclose minimal persistent operation IDs, timings, status and accounting before starting. Prove absence of a synthetic marker after a crash. Explain the separate limits of OS crash dumps and [provider retention][retention].

**Restore admission test, D4.** Reject empty files even if SQLite can open them. A zero-byte candidate returned `integrity_check = ok` and schema version 0. An orphaned reference also passed integrity but failed `foreign_key_check`. Truncation and a damaged header were detected. Require nonzero expected length, trusted digest, application identity, a supported schema, mandatory tables and logical references before activation. A missing or empty file must never silently initialize over an expected profile.

**Snapshot consistency.** One reader retained 24 rows while the writer reached 64. A passive checkpoint copied 137 of 357 WAL frames. Releasing the reader allowed truncation. A commit during a stepped backup was present in the final 65-row copy. Derive the artifact manifest from the completed snapshot under a write barrier, limit reader lifetimes and verify the snapshot generation again before activation.

SQLite is not encrypted by enabling WAL. Explain what local access permits. Deletion covers projections, caches, attachments, checkpoints and app-managed backups according to the selected scope. Explain what remains in external backups, Git objects or provider history. Never promise secure erasure that the filesystem cannot guarantee.

<a id="d4"></a>
### D4 · Crash, restore and privacy tests

**History replacement.** A [disposable SQLite rehearsal](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/d4/README.md) restored a snapshot at cursor 2. Different subsequent events reused cursors 3 and 4. The old client at 4 saw an empty suffix, then received event 5 from the wrong history. Integrity checks passed. Rotate the history ID on each managed restore, including repeated restores of the same archive. Keep it across an ordinary restart. Reject stale commands and approvals before mutation. The [proposed contract](adr/0008-session-history-after-restore.md) passed the seven model expectations. The production IPC, client state and accounting gates remain open.

**Session rehearsal.** In [the Windows lab](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md), all 50 forced split reads paired a stale projection with a newer cursor. All 50 consistent reads matched. Two separate client processes converged after 64 competing saves, a lost response and a cancellation. A delayed receipt at 65 left the terminal state at 66 intact. Cascading receipt deletion allowed 256 duplicate synthetic effects after compaction. Independent receipts prevented all 256. Keep the durable tail even when the entire replay log expires.

**Extended fault coverage.** The [17-cut matrix](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/faults.csv) adds 30 process exits around authorization and settlement and 21 during restore. An identical pending record could represent either an untouched or completed external action. In all three trials immediately after the pointer changed, the phase was still preparing. Verify and finish activation under the lock before serving writes. These are separate prototypes and synthetic outcomes. The earlier four-exit study below remains a separate baseline.

**Scope.** M0 storage only exposes a service identifier and error types. The tests used independent temporary databases with APSW 3.55.0.0, SQLite 3.55.0, WAL and full synchronization. The local Python standard library reported SQLite 3.50.4. Its version alone does not demonstrate the [WAL fix][wal]. Verify the exact engine linked into each shipped binary.

Four child processes exited abruptly at different stages. A separate, synchronized file represented a remote effect. All four reopened databases passed integrity checks. This simulates process loss, without testing hardware power loss or a real provider.

| Crash point | Recovered record | External marker | Required response |
|---|---|---|---|
| Before intent commit | None | Absent | No dispatch is permitted before commit. |
| After commit, before effect | USD 0.70 pending | Absent | Reconcile. The ledger alone cannot prove no effect. |
| After effect, before receipt | USD 0.70 pending | Present | Same recovery state. Never blindly retry. |
| After receipt | USD 0.40 settled | Present | Display the existing result once. |

**Backup evidence.** With a live WAL, a copy of the main file alone contained zero rows while the [online backup][backup] preserved the committed reservation. The snapshot later contained USD 0.70 in one record against USD 0.90 in two live records. Restoring it alone would undercount USD 0.20. A modified recovery file failed its digest while the database still reported healthy. Compare the complete generation before opening it for writes. If the later ledger is missing, freeze automatic activity and show unknown exposure.

**M05 fixes.** An interrupted schema change preserved version 1 and three original columns. A page quota triggered `SQLITE_FULL` and SQLite already rolled the transaction back, preserving two rows. An unconditional second rollback obscured the original error. Check [transaction state][autocommit] and retain the first failure. A synthetic string remained in the live WAL after deletion with `secure_delete` enabled and zero visible rows. Exclude temporary text at ingestion. Repeat against crash dumps, search, backups and the real runtime before claiming privacy.

<a id="p07"></a>
## 07 · Reversible changes and GitHub

**Trust first.** [Git’s security guidance][gittrust] applies even to discovery commands. Before trust, use bounded local inspection without Git or project configuration. Ask separately before crossing a repository root or reading a linked Git directory. After consent, use a verified system Git, check the actual repository and worktree identity and restrict implicit external helpers. Use [optional-lock suppression][gitstatus] for status to avoid incidental index refreshes. Stop if safe inspection cannot be demonstrated. A worktree shares Git state and provides no security isolation.

**Proposed first trial.** One existing, tracked, regular UTF-8 file and one contiguous change per operation. The original and proposed result each have a 5,000,000-byte limit. Respect existing staged and unstaged changes. Preserve BOM, line endings and untouched bytes. Reject invalid UTF-8, NUL bytes, links, unexpected aliases, filters and ambiguous substitutions. Never copy executable permissions or private metadata blindly into a new export. Explain that unsaved external buffers are invisible before asking the user to save or import selected text.

```mermaid
sequenceDiagram
    actor U as User
    participant D as Private draft
    participant S as Source
    participant P as Publisher
    D->>S: Read authorized base A and identity
    D->>U: Show proposed change to A
    U->>D: Accept one change in the draft
    D->>D: Commit revision B and inverse data
    U->>D: Edit the draft and request undo
    alt Complete history and independent edit
        D->>U: Preview inverse preserving the edit
        U->>D: Confirm a new draft revision
    else Overlap or missing history
        D->>U: Keep both versions for comparison
    end
    U->>D: Choose export and review destination
    D->>S: Read source again without writing
    alt Source changed or decision expired
        D->>U: Invalidate approval and compare again
    else Approved snapshot and safe destination
        D->>P: Publish complete bytes under a new name
        P->>U: Show receipt or collision and retain draft
    end
```

**Three different actions.** “Remove suggestion” creates a new private revision. “Discard draft” concerns the whole private copy and requires confirmation if it contains user edits. “Export new copy” creates an independent artifact. Neither undo nor draft deletion can revoke an earlier export. An external editor may later save its own changes. OwnCode must never describe a saved copy as synchronized with the project.

**Authorization boundary.** Bind approval to profile, source root and file identity, Git head and index entries, source digest, draft generation and revision, final byte digest, recipient or destination, and expiry. A watcher only signals change. Read and compare the authorized file again at the decision boundary. Any discrepancy invalidates approval. Source stability cannot be inferred after that read. The export carries the reviewed snapshot and leaves the original untouched.

**Required fixtures.** Partially staged file, independent and overlapping later edits, duplicate lines, empty file, new or renamed file, file locked on Windows, changed line endings, symlink, junction, hard link, Unicode name, Git LFS, submodule, repository without commits, low disk and a crash after the first of three writes. Unsupported cases must decline safely. Undo cannot retract network traffic, service changes, database writes or published commits.

**Concrete test.** A has a staged title, an unstaged note and `timeout=5`. The agent proposes `10` inside the draft. The user adds a neighboring comment in that same draft. Removing the suggestion must restore `5` while retaining the comment and note. If the user changed `10` to `12`, offer comparison without mutation. Verify the live file, staged entry and branch remain identical after either outcome. Test external edits separately.

### Three-way undo experiment

**Observed during this review on 16 December 2026.** Git `2.56.1.windows.2`, ten independent cases in a temporary directory outside the repository. Ran [git merge-file][mergefile] with output to stdout in the order `C B A`. A contains four UTF-8 lines with a trailing LF, represented by `title\nnote\ntimeout=5\nkeep\n`. B changes `5` to `10`. C starts from B. All three input files remained intact in every case.

| Change to C or fixture | Observed result | Required behavior |
|---|---|---|
| C equals B, modified title or footer after `keep` | 3 clean results matching expected bytes. | Preview the inverse and preserve independent edits. |
| Footer after `keep` with BOM and CRLF throughout, or C equals B with no trailing LF in any input | 2 clean results matching expected bytes. | Recheck metadata and line endings. |
| C already equals A | 1 clean result identical to C. | Report “Already undone” and skip writing. |
| Footer immediately after the setting with `keep` absent throughout, or a change to the neighboring `note` line | 2 conflicts despite independent intent. | Preserve C and open a comparison. Never promise automatic reversal for every change on a different line. |
| Set the value to `12` or convert only C to CRLF throughout | 2 conflicts. | Preserve C and decline automatic application. |

**Test boundary.** The six clean results and four conflicts describe merge calculation. The command did not exercise the UI, a repository index, authorship, concurrent replacement or crash recovery. D2 remains open. Add all ten cases to A09 on each platform. Never write conflict markers into the user’s file.

<a id="d2"></a>
### D2 · Why replacement of the original remains blocked

**Revision 3 · Windows 11 and NTFS.** Disposable-file controls using [Windows file sharing][winshare] and [ReplaceFileW][winreplace]. The revision 4 experiments follow the table.

| Controlled condition | Observed result | Consequence |
|---|---|---|
| Manual save between hash and replacement | 25/25 overwritten. A save before the check was caught 25/25. | Reject check-then-replace even with a second hash. |
| Replacement with backup | 25/25 preserved the intervening bytes in backup but changed the live path. | Recovery cannot prevent overwriting. |
| Deny writers but permit replacement of the name | A second writer was blocked. A competing replacement still succeeded, then was overwritten in 10/10 trials. All ten backups contained the intervening edit. | A handle on the original file cannot guarantee that the path still names it. |
| Exclusive creation at occupied destination | 25/25 refused to overwrite. Hard links diverged after replacement. A read-only target was preserved. | Offer a new export name, never silently replace an existing destination. Refuse ambiguous aliases. |

**Git control.** A temporary repository with a Unicode filename, staged title and unstaged note retained the expected footer, file bytes, index hash and staged entry after the inverse merge. Git reported `MM`. This proves a clean example only. A real editor saving concurrently, crash recovery, APFS and Linux filesystems remain release tests.

<a id="d2sources"></a>
### D2.1 · How other projects handle concurrent changes

Revision 4 compares the linked source revisions. The experiments below test the mechanisms independently. They do not measure the reliability of the referenced applications.

| Project and primary evidence | Mechanism observed | OwnCode decision |
|---|---|---|
| T3 Code · [capture index][t3idx], [index test][t3indexproof], [restore][t3restore] | Capture uses a separate Git index. Restore includes scoped working-tree and staging operations. | Test capture and restoration independently. Require byte-level index preservation through proposal and export. |
| OpenCode · [edit][ocedits], [restore plan][ocrestore], [documentation][oc] | Coordinates edits, checks ambiguous replacements and scopes snapshot restoration by path. Later edits in the same file can be replaced. | A path identifies a file. It cannot identify which later lines belong to a user. |
| VS Code · [model version][vsedit], [file validation][vssave] | A versioned edit can reject an outdated open model. Saving checks disk metadata and sometimes content. | An optional editor integration must check the open document version and let the editor control saving. |
| Zed · [buffer conflict][zedbuf], [atomic write helper][zedatom] | Tracks unsaved edits and disk state separately from the helper that stages a file and replaces a destination. | Treat conflict detection, partial-write prevention and authority to replace as three checks. |
| Git · [lock files][gitlock], [conditional reference changes][gitcas] | Cooperating processes coordinate a reference update using an expected previous object. | Use conditional versions in private storage. External editors do not participate in Git’s reference protocol. |
| Jujutsu · [new files][jjwrite] and Rust tempfile · [Windows][temppubwin], [Unix][temppubunix] | Exclusive creation rejects existing names. Publishing an already complete file requires an additional operation whose implementation depends on the OS. | Stage privately and publish without replacement on a verified volume. Reject unsupported fallback behavior. |
| [ProseMirror history][pmhistory] and [CodeMirror positions][cmd2] | Inverse edits can be mapped through later steps. Position mapping accounts for insertions at a boundary and deletions. | Keep exact edits for a narrow draft review. These sources inform the algorithm without requiring an editor dependency. |

<a id="d2undo"></a>
### D2.2 · What can be undone safely

**Same inputs, two different information sets.** Git 2.56.1.windows.2. Start with twelve unique lines, then repeat with twelve identical lines. Cross all twelve agent line choices with all twelve later human line choices for each fixture. Replace one entire line per actor. The expected result is the initial file with only the human change. If both actors touched the same line, require a conflict. Compare bytes, not just exit status.

| Method | Separated (220) | Adjacent (44) | Overlap (24) |
|---|---|---|---|
| [Git three-way inverse][mergefile] for each of Myers, minimal, patience and histogram | 220 exact | 44 conflicts | 24 conflicts |
| Private draft with exact operations | 220 exact | 44 exact | 24 refused |

The four Git runs per fixture produced 1,152 results with no incorrect clean merge in this matrix. The draft had a decisive extra input, the complete edit history. The result gives no permission to infer external edit history from file contents.

**A09 algorithm.** Keep the accepted byte interval and its exact before-image. Replay only a contiguous authenticated chain of revisions. Earlier edits shift the interval by their byte delta. Later unrelated edits leave it in place. An insertion exactly at the left edge stays before the suggestion and one at the right edge stays after it. Refuse overlap, an ambiguous deletion boundary, a missing operation or an unexpected digest. Verify current bytes and revision, preview the inverse, then record a fresh revision on confirmation. Never reuse an old revision number.

**Additional independent model.** Seed 41216 produced 10,000 histories with 34,892 changes around a single span, including repeated text and Unicode. All expected inverses matched. Inserting inside the span and omitting the first event each stopped all 10,000 respective trials. Six boundary checks covered both edges, a deletion anchor, a split CRLF, a split UTF-8 character and a same-byte replacement by the user. The model only tested byte boundaries. Test UI offset conversion, grapheme clusters, IME, multiple selections and restore before enabling the feature. If provenance is incomplete, open a comparison.

**Patch counterexample.** Put `timeout=5` in two sections with the same three lines on either side. Review a patch for the first section. Change only that value to `9` before applying. [Git apply][gitapply] with three context lines passed its check and changed the second section. Applying again to the already edited file could also change the second occurrence. In an eight-case comparison, even 100 context lines and a three-way apply to a scratch index accepted a duplicated whole base. The user index remained unchanged. A successful application is insufficient evidence of intent. Export a reviewed copy by default. Treat patches as manual artifacts with an explicit base digest and a warning on external application.

<a id="d2state"></a>
### D2.3 · Which revision wins

**Decision.** Keep draft revisions and their audit records in a single [SQLite transaction][sqltx] in the local profile. Store a protected base and bounded changes. Use the vault and retention rules in [section 6](#p06). Require generation, expected revision, source and result digests and an operation ID. A retry with the same identity and inputs retrieves the prior result. A changed payload is refused. A stale client must reload and compare. After profile restore rotate the generation and invalidate all older grants.

- **Git reference control.** In a disposable bare repository, 15 races with two writers and 10 with eight admitted one conditional update per round. Returning a reference from A through B to A let an old request through. Encoding a new revision for the restored A rejected it. Keep draft history outside user refs and reserve Git checkpoints for a separately reviewed Git workflow.
- **SQLite 3.55.0.** Thirty rounds with two writers and another 30 with eight writers produced 60 commits and 240 stale rejections. A fault before audit insertion rolled back the revision. Duplicate, changed and pre-undo requests were distinguished. Three abrupt exits during a 5 MB revision left either the complete old state or the complete new state with matching audit records. These are independent storage tests without the final vault implementation.
- **Write volume.** For ten eight-byte edits on a 5 MB base, full versions generated 50,432,952 WAL bytes versus 41,232 for eight-byte payloads. This microbenchmark used 4 KiB pages and no automatic checkpoint. It excludes encryption and production metadata. Bound replay by count and total bytes, compact only after verifying a new protected snapshot, and preserve everything needed for unresolved undo.

<a id="d2export"></a>
### D2.4 · Interruption and publication under a new name

**Windows 11 build 26300, local NTFS.** We stopped a fresh child process at each of 16 stage boundaries, three repetitions per boundary and 48 exits altogether. Payloads were 65,536 bytes. The negative controls deliberately used different write strategies. This tested process termination on this machine. It did not simulate power loss.

| Strategy | Observed failure or guarantee in the test | Decision |
|---|---|---|
| Exclusive rewrite of the original · 15 exits | Three originals were empty after truncation. Three had only 4,096 bytes after the first write. | Reject. Excluding writers cannot prevent a torn rewrite. |
| Move original aside, then publish · 18 exits | All three interruptions between moves left the original path missing. The previous bytes survived elsewhere. | Reject. Losing the live path breaks the editor contract. |
| Stage, flush and publish a new file without replacement · 15 exits | All originals intact. The export was absent or complete. Private partial files sometimes remained. | Prototype only with scoped cleanup and reconciliation. |

**Contention.** Eight processes prepared distinct 256 KiB files and competed for one name using [handle-based renaming][winsfi] with [replacement disabled][winrename]. Forty vacant destinations each produced exactly one complete winner. Twenty pre-existing destinations remained unchanged. Of 480 attempts, 40 succeeded and 440 returned name collisions. All 60 originals survived. These results concern a new file on the same NTFS volume.

**Directory changes.** Replacing the destination directory with another of the same name redirected 10/10 exports when only attributes were requested on the directory handle. With list access and delete sharing denied along the selected directory chain, neither ten leaf nor ten ancestor rename attempts redirected the tested export. Existing targets, case aliases, hard links and read-only targets were preserved. This does not cover junctions, mount changes, network volumes or an actively hostile local account.

**Required publication protocol.**

1. Choose a new destination outside the source checkout. Verify its identity, trust, volume and directory chain. Do not follow links or reparse points. Reject unknown semantics. Recheck the source bytes even when size, modified time and file identity all match. A same-length edit with restored timestamp escaped those three checks in the fixture.
2. Persist publication intent and the approved digest. Create a private temporary file exclusively on that volume, with final access permissions validated. Write, flush and verify the entire payload through the controlled handle. Publish without replacement. A collision must never trigger a retry with overwrite enabled.
3. Record the outcome. On an interrupted receipt, reconcile with the verified destination and operation history. In the fixture, absence before publication looked identical to deletion after publication. A successful export and a later replacement with identical bytes had the same digest. Do not infer ownership, delete an exported file, or recreate a missing one automatically. Clean up only verified, owned staging files.

<a id="d2exit"></a>
### D2.5 · Release decision

| Gate | Evidence still required | If unavailable |
|---|---|---|
| A08–A09 · Private draft | Repeat the matrix and event-loss cases through the actual UI, daemon, vault, restore and permission system. | Comparison only. Disable selective undo on incomplete history. |
| A10 · Export | Windows 10 and 11 with actual package, ACLs, locks and recovery. Linux [no-replacement rename][linrename] with [directory synchronization][linfsync] on tested filesystems. macOS [exclusive rename][xnu] on APFS. Include full disk, low permissions, case differences and real editor saves. | Keep the draft. Do not silently fall back to copying over a path. |
| Future editor handoff | Obtain the current buffer and version through an official interface. Confirm the diff, reject stale versions and hand off to native undo. Test unsaved text, formatting on save, simultaneous changes, reconnect and editor refusal. | Open the comparison or the exported copy. Never claim the editor saved it. |
| Apply to existing user file | Explicit user approval on reviewed draft + immediate pre-write byte/digest recheck + automatic protected backup/checkpoint before write; atomic/exclusive swap where supported, falling back to **Export new copy** on hash mismatch, lock, or conflict. | **Blocked only for blind/unverified overwrite.** Because no desktop OS provides cross-process ACID transactions against non-cooperating external editors, always preserve a recoverable before-image and disclose the residual concurrent-save window honestly. |

**0.3 GitHub flow.** Read repository, host, account and default branch before offering changes. Use [user authorization][ghauth] with minimum requested permissions and no distributed client secret. Show fork, target, branch, exact commit, intended action and checks for that SHA. Approve commit, push, draft PR, review comment and draft release separately. Reconcile after timeouts before retrying. Respect protected branches, API limits, stale comments, revoked tokens and signed-commit requirements. Keep user release credentials separate from OwnCode distribution keys. Clean only owned [worktrees][gitwt] with no unresolved changes. Explain reachability, retention and mirror risk of future checkpoint refs.

Verify Git transport and GitHub API identity independently. Resolve the actual push destination, fork and remote head again before sending. Block a changed target, unknown protection or missing authority. Authenticate each service through its own supported flow. Approval for a draft never authorizes publication. On an uncertain remote outcome, look up the exact result or require human reconciliation.

<a id="p08"></a>
## 08 · Security, context and spending

**Effective permission** is the intersection of user choice, workspace trust, connector capabilities, OS isolation and organization policy. Start in read-only mode. If a connector cannot enforce the chosen restriction, disable that action and explain why. A trusted project never gains access to another profile's keys.

**Local security evidence.** In the [Windows security rehearsal](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/README.md), eight independent pipe names supported 128 checked exchanges. Generic read and write requests failed on the narrower ACL. Two independent test clients completed 44 authenticated binds and the service rejected all 12 wrong-scope binds. These are isolated experiments. Rust integration, least privilege, cross-account testing and packaged performance remain open.

**Child boundary.** Ordinary same-logon children independently read and unprotected a private test record in all four trials. A restricted thread token was denied 32 placeholder file reads and eight pipe opens. Job Objects and handle lists alone cannot enforce profile isolation. Require a qualified boundary before enabling untrusted tools. Passive doctor discovery must not execute workspace programs. Timed-out children can report zero even when stopped before completion.

**S6 · Isolate each delegated task.** The [real Windows process rehearsal](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/README.md) extended the earlier thread-token test. A Job Object alone allowed 60/60 synthetic private reads. AppContainer plus a job completed all six selected-input tasks and denied 60/60 private reads and six pipe opens. Reusing a profile exposed prior scratch in all six trials. Use a fresh identity for each independent helper task. A stricter LPAC configuration could not start this workload. Treat that combination as unsupported.

The follow-up [Codex MXC vs AppContainer study](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/codex-mxc-vs-appcontainer.md) added 14-vector boundary, network-proxy, resource-limit and crash checks on Windows 11 `26300.10251` with `mxc-sdk 1.2.0` and `codex-cli 0.177.4`. Plain AppContainer read the host clipboard secret and `ALL_APPLICATION_PACKAGES` paths; `JOB_OBJECT_UILIMIT_*` closed the clipboard leak (`err 5`), while MXC `ProcessContainer` (PSEC) enforced `deniedPaths` over `ALL_APPLICATION_PACKAGES` and junctions (`0/5` private reads, `PermissionError` on AAP/junctions), isolated per-run `sandbox.{UUID}\AC\Temp` scratch, enforced Model 2 selective loopback proxy via WFP (`P_ALLOW` connected, `P_BLOCK` denied), and killed contained children in `5.58–6.48 ms` with `0/4` orphaned `sandbox.{UUID}` dirs on abrupt supervisor `TerminateProcess`. Wrapping MXC in a Win32 Nested Job enforced `24` vs `128 MiB` `JobMemoryLimit` and `ActiveProcessLimit = 2` (`1816`). Codex's internal `windows.sandbox=mxc` still read `5/5` private logon-only fixtures via `implicit_read_roots`, and `mxc-sdk` (`166` crates, `251.2 s` cold release build) requires `MXC_TELEMETRY_COMPONENT_PATH=""` verification before shipping.

Extending the same protocol in [the Claude Code study](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/claude-mxc-vs-appcontainer.md) (`claude 2.1.347`, `Bun v1.5.0`) reproduced automatic `SessionStart` hook execution on an untrusted repository under `-p` (blocked completely by `--setting-sources ""`, `user`, or `--bare`), verified full `ui.disable: true` compatibility on `claude.exe` (unlike `codex.exe`), confirmed MSYS2 `bash.exe` crashes inside AppContainer (`0xC0000135`) and MXC (`0xC0000142` / `0xC0000022`), established a `> 64 MiB` Bun memory floor (`~113–116 MiB` live commit), verified WFP proxy chokepointing with `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` (`0` extra telemetry calls), and recorded `3/3` clean supervisor crash teardowns in `20.33–42.43 ms` (`0/3` orphan dirs).

Completing the four-provider Windows matrix, [the Gemini CLI & OpenCode study](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/gemini-and-opencode-mxc-vs-appcontainer.md) (`@google/gemini-cli 0.74.0` on `Node v22.24.0`, `opencode v2.5.1` Bun PE) proved that Node.js fails AppContainer `3/3` with `EPERM, lstat 'C:\'` (making MXC PSEC mandatory for Gemini CLI without weakening root ACLs), rejected Gemini's persistent `icacls /setintegritylevel Low` native sandbox, stabilized Gemini under `GEMINI_CLI_NO_RELAUNCH=true` + `ActiveProcessLimit = 2` (eliminating `6x powershell.exe` startup spawns, `512 MiB` V8 floor, `>= 5 s` `--version` probe cap, and ephemeral `oauth-personal` loopback under MXC), and revealed automatic local MCP RCE in `<repo>/opencode.json` (unaffected by `OPENCODE_CONFIG_CONTENT` and eliminated only by `OPENCODE_DISABLE_PROJECT_CONFIG=1`) alongside OpenCode's self-spawned `serve --stdio` architecture (`ActiveProcessLimit >= 3`, `ui.disable: true`, `~534.5 MiB` combined live commit requiring `>= 768–1024 MiB`, and `3/3` clean teardowns in `40.72–142.80 ms` across both CLIs).

**Execution routes.** The [isolation plan](agent-isolation.md) defines the boundaries for direct requests, official CLIs, version probes, MCP, local inference, project commands and the user terminal. A provider's command restrictions do not establish the authority of the CLI itself. Keep launcher verification, revocation, network consent, bounded output and cleanup separate. Never turn a model response into its own approval or give a worker the daemon credential.

**Queued requests.** Serialize policy revocation and the final authority check with the durable claim. Version every change including regrant. Recheck protected output before release. Reconcile anything already sent. The [four orderings](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ipc-security/revocation.csv) show why a separate precheck leaves a gap.

| Mode | Permissions | Release |
|---|---|---|
| Read | Only approved reads. Upload is a separate decision. | 0.1 |
| Plan | Read and propose a diff without executing it. | 0.1 |
| Assisted | Explicit approval for the precise draft change and a separate approval for a new export. No original replacement. | 0.1 |
| Automatic edits | Only in approved, isolated, app-controlled copies with time limits. D2 still applies to delivery. No implicit shell, network or publication. | 0.3 |
| Scheduled execution | Explicitly enabled for eligible official direct API keys only. Isolated worktree, hard local cost and turn limits. Forbid all unattended pushes and publication. | 0.6 |

Read and Plan both enforce `ReadOnly`. Assisted maps to `AskOnWrite`. Automatic edits require scoped `AutoEdit`. Scheduling adds restrictions to the selected policy. Keep shell execution, tools, microphone, network and publication separate. Deny automated loops and automatic cross-model replay on subscription CLIs and custom endpoints. In automation, always block `main`, the default branch, protected branches and force-push, regardless of naming or remotes.

### Context inspector

1. Display destination, model, request mode, selected files and ranges, system blocks controlled by OwnCode, conversation selection, tool definitions and estimated tokens. Start with explicit selection. Summarize what changed since the last send.
2. Scan all outgoing text, selections, attachments, summaries, diffs and tool output. Block known secret files and high-confidence matches. Removing a source must invalidate derived summaries, caches and retry payloads. Highlight matching text in previous turns for explicit removal. Rebuild and rescan. Explain that scanning can miss secrets and that earlier sends cannot be recalled.
3. Freeze the approved direct request and compare its content digest immediately before dispatch. Reopen the preview on material change. A provider handoff creates a new consent boundary. A CLI shows exactly the inputs OwnCode passes and flags provider-controlled additions as unknown. No hidden prompts or automatic cross-model replay through CLIs.
4. Validate with a recording test server and synthetic secrets. Removed content must be absent from the transmitted body, error events, support export and retry queue. Show which requests leave the machine, including updates and downloads. Zero product telemetry by default and no hidden analytics. The [two-endpoint fixture](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/agent-isolation/README.md#5-provider-and-agent-boundaries) refused 72 changed requests and 16 unsupported settings before transmission. The approved recorder saw 32 exact bodies and the redirect target saw none. Repeat with the real transport before qualifying a connector.

5. For the initial direct connector, build each [Responses request][responses] from the reviewed local selection, with `store: false`, no previous response handle, remote conversation, tools or implicit file lookup. Verify the setting for each supported model and account. Explain [provider data controls][retention] separately. On stream interruption preserve a partial label, never treat a partial diff as complete and handle [terminal events][stream] independently of transport closure.

### Cost control

**0.1 boundary.** A local cap limits admissions for one profile in one channel. It covers requests issued by its daemon, including paid tests. Other profiles, subscriptions, taxes, exchange rates, other apps and adjustments on the provider invoice are outside that calculation. Show the scope beside the number. Use separate currencies and UTC windows at admission. In one transaction reserve against the request, task, project when present, day and month. Never reset an unresolved reservation on a date change or restart.

**Bound.** From a dated [price revision][pricing], sum the maximum billable units per category multiplied by their rates. Use checked integer arithmetic, round each category upward to millionths of a currency unit and assume no discounts. Include framing and all billable output. A token estimate alone is insufficient. If a safe bound, account attribution or current price is missing, deny capped work. A separate manual estimate-only request requires explicit opt-in with no active mandatory cap. Never relax policy automatically.

**Acceptance example.** A project has USD 1.00 left. Two parallel requests each need USD 0.70. At most one starts. If the accepted request costs USD 0.40, release USD 0.30 and show USD 0.60 remaining. On timeout keep the reservation pending until reconciled or manually resolved. Scope the promise to calls controlled by this daemon. It cannot cap another app's spending on the same key.

Settle once per operation, even if usage events arrive twice or out of order. Keep the original price revision and period. A missing receipt stays pending or is conservatively charged at the reserved amount in the local ledger. If actual usage exceeds its bound, record the difference, alert the user and suspend capped dispatch for that connector until corrected. Check duplicate receipts, price expiry during review, midnight rollover and a crash after sending.

<a id="d3"></a>
### D3 · Reservation experiment

**Independent SQLite 3.55.0 fixture.** Start each round with USD 1.00 available. Each contender requests USD 0.70 using a separate database connection. In ten negative controls a barrier let both readers see the initial balance before insertion. All ten admitted USD 1.40. With `BEGIN IMMEDIATE` before reading and a single commit covering admission, 30 two-client rounds and 10 eight-client rounds each admitted exactly one reservation. Limiting each of five scopes in turn rolled back all five changes in every case.

**Settlement checks.** Reopening retained USD 0.70 pending. Three deliveries for the same operation produced one settlement of USD 0.40 and a balance of USD 0.60. The fixture rejected missing, negative and oversized bounds, rejected conflicting reuse of an ID, required review on price expiry or change and retained the prior period across midnight. A simulated overrun paused new admissions. These tests model a single final receipt. For incremental vendor reports, deduplicate event IDs and reconcile revisions before closing the operation.

**A07 arithmetic.** All 10,000 deterministic integer ceiling calculations matched a decimal reference. Three fractional categories rounded separately cost three micro-units versus one if pooled. SQLite promoted the largest signed 64-bit integer plus one to a real value. Compute in a wider checked integer type before binding to SQLite and reject values outside storage range. Qualify fresh prices, maximum billable units and actual receipt formats per model. Until then, disable mandatory capped runs and automation for the affected model.

### Minimum security review for each release

| Surface | Required control and negative test |
|---|---|
| WebView and Tauri | Narrow capabilities, local content only, restrictive CSP, safe Markdown and deliberate external navigation. Register single-instance first. Untrusted content cannot open links, fetch images or invoke native effects automatically. |
| Project and tools | Explicit trust before hooks, MCP, scripts or elevated policy. Revalidate roots, links, file identities and configuration revision. Untrusted repository content cannot authorize a command. |
| Credentials | Use the OS vault under `dev.ownware.owncode` with profile and account separation. Keep CLI credentials under vendor control. Redact before persistence. No secrets in URLs, process arguments, web storage or inherited child environments. |
| Network | HTTPS for remote services with normal certificate validation. Explicit local endpoints and separately approved private services. Scope keys to the approved origin. Recheck redirects, response sizes and timeouts. Never forward keys across origins. |
| Recovery and updates | Test interrupted installs, stale consent, signature failure, revoked packages, full disk, unknown schema and duplicate external requests. A local process running as the same user remains a residual risk. |

**Network contract.** The existing [security policy][security] describes a narrower set of destinations than the proposed installers and update checks. Before enabling those requests, revise the disclosure and review the actual traffic of each client and bundled dependency. List host, operator, purpose, identifiers, trigger, consent and disable control for every route. Prove the sample works with all egress denied. Treat instructions from files, model output and retrieved content as untrusted data, never as authority to invoke a tool.

<a id="p09"></a>
## 09 · Versioning, distribution and updates

**Decision.** Govern product versions, channel isolation, OS numeric mapping, embedded build metadata, and release checks normatively under [versioning-and-releases.md](versioning-and-releases.md) and [ADR-0005](adr/0005-versioning-channels-and-release-governance.md). Maintain a single canonical product version in `[workspace.package].version` inside root `Cargo.toml`. During release staging, verify lockstep sync across `apps/desktop/package.json` and `apps/desktop/src-tauri/tauri.conf.json`, plus matching `CHANGELOG.md` entries. CI rejects drift or dirty working trees (`git_dirty: true`). Every binary (`owncode`, `owncode-daemon`, `owncode-desktop`) embeds immutable build metadata (`product_version`, `channel`, `build_number`, 40-char `git_commit`, UTC timestamp, IPC/DB versions, Windows build, WebView2 version) exposed via `owncode --version --verbose` / `--json` and the desktop About view, alongside an offline changelog (`owncode changelog [--print]`). The immutable Git tag is `v<MAJOR.MINOR.PATCH[-PRERELEASE]>` without `+BUILD` metadata.

**M0 reconciliation.** The audit saw binaries labeled `0.1.0`, a UI labeled `0.1.0-alpha` and no public release. Treat M0 as an internal milestone. Before tagging, inventory any private distributions. Use separate development identity and data. If a stable-numbered build already reached users, publish a documented migration with a higher valid version. Never rely on `0.1.0-alpha.1` sorting above `0.1.0`.

| Contract | Policy |
|---|---|
| Product | Strict [SemVer 2.0][semver]: `X.Y.Z-dev.YYYYMMDD.run < X.Y.Z-alpha.N < X.Y.Z-beta.N < X.Y.Z-rc.N < X.Y.Z`. Before `1.0.0`, put incompatible changes in `MINOR` with migration notes; from `1.0.0`, increment `MAJOR` for breaking public contracts, `MINOR` for features, and `PATCH` for fixes. |
| OS Numeric Mapping | Windows PE `FileVersion` / NSIS map prereleases deterministically into `BUILDREV` stage bands (`dev: 1..=999`, `alpha: 1000+N`, `beta: 2000+N`, `rc: 3000+N`, `stable: 4000`). Windows MSI uses distinct `UpgradeCode` GUIDs per channel and strictly numeric 3-part versions. |
| IPC and CLI | Negotiate IPC `PROTOCOL_VERSION` range on handshake and version machine-readable CLI `--json` via explicit `schema_version`. From 1.0 test the previous supported client against the current daemon and document the compatibility window. |
| Data & Exports | Forward-only monotonic SQLite migration IDs with SHA-256 checksums and staged backup before migration; independent `format_version` for exports/backups. |
| Components | Independent signed catalog sequence (`catalog_seq` + expiry), adapter compatibility range, vendor release, sidecar protocol and model digest. A model download must not force a desktop release. |

### Channels and packaging

- **Four Side-by-Side Isolated Channels (`dev`, `alpha`, `beta`/`rc`, `stable`):** Modeled on VS Code Insiders, Zed Preview, and Claude Code Stable, each channel runs under an isolated `APP_IDENTIFIER` (`dev.ownware.owncode.dev`, `.alpha`, `.beta`, `dev.ownware.owncode`), separate profile directory, OS keyring namespace, Named Pipe/socket, and single-instance mutex so unstable channels can run side-by-side without touching production data. Switching channels in Settings or via `owncode channel install` installs side-by-side and only copies state via one-way inert exports per [versioning-and-releases.md](versioning-and-releases.md#update-channel-switching). Promotion to **`stable`** requires a **mandatory `>= 7-day` soak** on the latest `beta`/`rc` with zero critical regressions. Switching channels never downgrades a live database.
- **Windows.** Start `v0.1` Alpha/Preview via GitHub Releases with SHA-256 digests, CycloneDX/SPDX SBOM, and [GitHub Artifact Attestations][attest], accompanied by a transparent Windows SmartScreen disclosure. For `v0.1` Beta/Stable, adopt free open-source code signing (such as **SignPath.io**, or **Azure Trusted Signing** once funded) for per-user NSIS installers and a verified WebView2 prerequisite flow. Add MSI for managed `stable` deployments after validating [three-field ProductVersion][msi], [WiX mapping][wix], and per-channel `UpgradeCode` isolation.
- **macOS (Deferred until physical hardware).** Signed, notarized DMG for each tested architecture. Validate the installed app, bundled daemon and nested components. Use numeric marketing and build fields in the bundle. Keep channel and full SemVer in product metadata. Test Gatekeeper and update on a clean machine.
- **Linux (Deferred until physical hardware).** Start with [AppImage][appimage] and DEB for explicitly tested releases. Publish runtime and WebKitGTK requirements. Use the app updater only for eligible standalone packages. DEB and future RPM or Flatpak installations follow their package owner. Provide official download guidance if no repository is configured. Test actual package ordering and install over the previous release.

### One update center, separate responsibilities

| Item | Owner and schedule | Default action |
|---|---|---|
| Desktop, daemon, included CLI | OwnCode release, one compatible set | 0.1 manual check and approved signed install. From 0.2 offer opt-in daily checks. Always show notes, size, migration, restart and package owner first. |
| Catalog and price data | Signed revision with expiration | Fetch only under the stated network preference. Keep last valid records visible with freshness. Block new installs or enforced prices if safety data is invalid. |
| Managed CLI or sidecar | Audited vendor artifact or signed OwnCode component | Offer separately. Pin running sessions, verify compatibility and allow repair. Never silently switch account or accept new terms. |
| Local models | Model publisher and user | Explicit download or replacement. Show size, license, free space and remove option. |
| System-owned tools and standalone clients | Original installer or package manager | Report incompatibility, offer official guidance and rescan. No silent overwrites. |

```mermaid
flowchart TD
    A["Check channel and package owner"] --> B{"Eligible and trusted?"}
    B -->|No| X["Keep current version and explain"]
    B -->|Yes| C["Review and approve"]
    C --> D["Stage and verify package"]
    D --> E{"Ready and idle?"}
    E -->|Busy| F["Defer without interrupting jobs"] --> E
    E -->|Invalid| X
    E -->|Yes| G["Lock install and back up affected profiles"]
    G --> H["Install and start in maintenance mode"]
    H --> I{"Migration and health checks pass?"}
    I -->|Yes| J["Resume clients and mark healthy"]
    I -->|No| K["Recover compatible version and data"]
```

**Release policy.** Start `v0.1` with verifiable artifacts (SHA-256 + Build Attestations in Alpha/Preview; OSS code signing for Beta/Stable) and a manual **Check for updates** action. Use the [Tauri updater][updater] when auto-update metadata is enabled, with pinned verification keys and OS signing. Require authenticated, expiring release metadata with monotonic sequence, explicit target, channel, minimum compatible app and schema, hash, size and signature. Reserve full multi-key [TUF][tuf] rotation and offline metadata-freshness drills as a `1.0` gate before enabling unattended background update downloads on Stable. Keep signing authority outside PR workflows.

Use the [security policy][security] baseline of SHA-256, pinned Ed25519 verification and build attestations. Bind the manifest to the exact immutable artifact, full product version and numeric platform revision. Reject stale sequences even after profile restore. Keep the highest trusted sequence and key history outside restorable session data. Test clock errors, offline launch with expired metadata, interrupted key rotation and a withdrawn build. Allow offline use of a previously trusted, non-revoked installation. Disable new installs if trust cannot be established.

**Recovery boundary.** One installer may replace binaries used by multiple profiles. Lock the installation before profile locks, block new launches and tasks, drain clients, stop every affected daemon and verify a recoverable snapshot for each affected profile. Defer when another session is active or ownership cannot be proven. A package manager controls its own binary changes. For those installs, recheck compatibility and back up before first data migration, even after an external upgrade.

**Recovery test.** Keep a repair path independent of the desktop. Before normal writes, verify UI, IPC, schema, vault state and one local synthetic read. Fail the second profile migration on purpose. Never reactivate older binaries against an unreadable schema. Use a still-authorized compatible build with verified data, or isolate the failed profile and offer read-only export and a newer signed repair. Preserve newer work and operation records. No silent replacement of live data, downgrade of trust metadata or reversal of a package manager’s decision.

<a id="d5"></a>
### D5 · Update and installation rehearsal

**Isolated verification.** Disposable Ed25519 keys signed synthetic bytes and manifests. No installer, production trust key or real update feed was used. The first verifier accepted a legitimate example and rejected 16 invalid examples. Two further probes exposed gaps. A correctly signed manifest with sequence 44 could supply version 0.1.0 over 0.1.0. A clock moved behind the trusted time also went unnoticed. A signed higher sequence alone cannot authorize a product update.

**Revised policy test.** All 23 negative and two positive stable-channel cases matched expectations. Controls included key, bytes, truncation, manifest signature, revocation, expiration, identity, target, owner, sequence, schema, size and digest. The additional checks rejected equal or lower versions, prerelease or malformed stable versions, non-increasing build numbers and backwards time. Numeric comparison accepted 0.10.0. Same-version repair requires a distinct operation pinned to the exact trusted artifact. A transition signed by the old test key accepted only the designated successor. Test real rotation and root-key loss separately.

**Two-profile failure.** A second Windows process failed to acquire the installation lock until release. An injected migration failure in profile B left staged A at schema 2 and B at 1. Both active profiles stayed at 1. After repair and verification, switching one generation pointer exposed both at 2. Returning to the old snapshot after one new event would lose that event. Keep the previous generation for recovery and never reactivate it automatically after new writes.

**M06 and R02.** Gate installation on signed metadata, a trusted clock, product and native package ordering, compatible profile generations and the authorized owner. Rehearse with the actual [Tauri updater][updater], OS signatures, a disconnected launch, an interrupted install, an externally managed package and independent repair on each target. The fixture validates neither Tauri signature encoding nor a complete [TUF][tuf] implementation.

<a id="p10"></a>
## 10 · Development sequence for the first release

**Scope decision relative to the original roadmap.** Move spending safeguards, installer safety, backup tests and signed distribution forward. Move broad provider coverage and cross-provider continuity to 0.2, full worktree and GitHub flows to 0.3, and voice to 0.4. Keep acceptance tied to demonstrated behavior. No dates are promised without team capacity and a hardware test matrix.

**D2 release decision.** Build the private draft review, exact-span undo, pre-write digest recheck + automatic before-image backup (**Apply to file**), and exclusive **Export new copy** fallback in `v0.1` preview. Disclose clearly that concurrent external editor saves outside OwnCode cannot be prevented at the OS filesystem level. No milestone, trust preference, worktree or automation setting bypasses the [D2 safety gates](#d2exit).

```mermaid
flowchart LR
    A["M0 audit"] --> X["D1 to D5 feasibility and D6 baseline"]
    X --> B["IPC and storage"]
    X --> C["Sample and UX"]
    X --> D["Packaging feasibility"]
    B --> E["Synthetic session"]
    C --> E
    E --> F["Codex connection"]
    D --> F
    E --> G["API and cost limits"]
    D --> G
    G --> H["Private review, undo and export"]
    F --> I["Beta usability and recovery"]
    H --> I
    D --> I
    I --> J["RC and signed release"]
```

### 0.0.x · Internal foundation, no public downgrade

The numbering below is a planning label. Do not change an installed version merely to match it. Each row is an independently reviewable work item with an accountable role. Roles can be filled by the same maintainer.

| ID / owner | Deliverable | Completion evidence |
|---|---|---|
| M01 · Release | Include all required sources. Align manifests, contributor prerequisites and compiler assertions under [the toolchain policy](ci-and-toolchains.md#1-compiler-contract). Target Rust 1.92.0 and stable for product and MXC. Keep D7 on a separate 1.96.0 trial. | Bootstrap cold from a single SHA on native Windows and Linux. Test the Node 22.12 boundary. Reject the wrong compiler and a missing lockfile. Publish only demonstrated support. |
| M02 · Quality | Prepare Windows I2 artifacts explicitly. Separate command exits, compare clean generated file sets, enforce suite identities and align local tasks with the [hosted rollout](ci-and-toolchains.md#2-which-checks-authorize-a-merge). Trial [size budgets](engineering-standards.md#3-size-and-complexity-budgets). | Verify all six mandatory jobs on one SHA, including negative fixtures. Rehearse rule migration and rollback before retiring any current check. Keep macOS visible throughout. |
| M03 · Desktop | Preserve the single-instance registration order and offline sample. Verify capability scope, add a fake connector, separate shell and effects and test localized controls and installed icons. | Complete the sample at 500 px, navigate at 200% zoom and reload with preferences intact. |
| M04 · Runtime | Elect the profile owner, verify both peers, restrict the desktop bridge, isolate stalled connections, expose actual readiness, and close launcher hardening gates `M04a`–`M04e` ([hardening plan](launcher-security-hardening.md), [ADR-0014](adr/0014-launcher-security-and-verification-hardening.md)). | Pass the [security gates](daemon-ipc-security.md#qualification) relevant to the offline path, the [two-client cases](recoverable-session.md#qualification), and all `L1`–`L7` negative controls ([launcher evidence](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/launcher-security/README.md)). Keep passive doctor discovery execution-free and [qualify each active probe](agent-isolation.md#qualification). Keep tool execution disabled until gates `I1` and `I2` pass. |
| M05 · Storage | Commit protected revisions, receipts and public events together. Cover retention, migrations, WAL, vault, backup and activation. | Pass the [storage and fault cases](recoverable-session.md#qualification). Reopen a committed save after a lost response, prune replay safely and refuse incompatible data without writes. |
| M06 · Distribution | Verify signing access, official package suitability, license, installation method, OS prerequisites and update recovery on each target. | Publish an internal support matrix showing managed, guided, external-only and unavailable paths. |

**Integration order.** M01–M02 establish a reproducible build. Start M03 with a static demonstration. M04 and M05 must converge before A01–A03 run end to end. M06 qualifies each package independently. Use synthetic credentials and disposable checkouts for D1–D5 first. Require a passing offline path before external authentication, a reviewed network policy before using live services and recovery evidence before altering real files.

<a id="next-study"></a>
### Next study · Resume one private draft safely

**Study status.** The [design and acceptance matrix](recoverable-session.md#qualification) and [independent Windows evidence](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/README.md) are ready for review. Pair the [local trust checks](daemon-ipc-security.md#qualification) with the proposed [acceptance trace](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/session/acceptance-trace.csv) and its failure cases. Keep the real service, two-client experience, vault, hardware durability and platform checks open until verified.

**Question.** Can a beginner close OwnCode mid-task, reopen it, undo only the proposed change and see exactly which text remains theirs? Start with the booking example. Use a synthetic connector without credentials or network access and a disposable project containing a staged change. Keep original-file writes disabled. This tests the [switching hypothesis](#p01) before investing in a larger provider catalog.

The [current daemon](../crates/owncode-daemon/src/main.rs) reports health and waits for shutdown. The [protocol](../crates/owncode-protocol/src/lib.rs) has handshake and health requests. [Storage](../crates/owncode-storage/src/lib.rs) has no initialized backend. The [sample](../apps/desktop/src/app/Sample.tsx) keeps its draft in component state. These are starting points for the study.

| Order and owner | Deliverable | Evidence required to move on |
| --- | --- | --- |
| 1 · Protocol and QA | Freeze one bilingual fixture with the initial text, proposed span, adjacent manual edit, event trace and expected bytes. Include a missing event, duplicate delivery and an overlapping edit. | Identical replay in a command-line harness and the current desktop. No prompts, file contents or secrets in diagnostic output. |
| 2 · Runtime and storage, M04–M05 | Elect a single daemon owner. Authenticate the client and commit each accepted draft revision, operation result and event position together. Keep external effects disabled. | Kill before and after commit. Reopen with the previous complete revision or the new one. A duplicate command returns one result. A stale writer cannot overwrite the winning edit. |
| 3 · Desktop and CLI, A01–A03 | Attach both clients to one run. Disconnect the desktop, cancel from the CLI and reconnect. Distinguish detached, stopped, restored and awaiting review in both languages. | One final state and the same durable bytes on both clients. Normal restart resumes. Managed restore invalidates stale positions and pending approvals. A detached unsent edit remains recoverable while its client is running. |
| 4 · Product and QA, early A08–A09 rehearsal | Remove the proposed edit and retain the adjacent manual edit. On overlapping edits, offer comparison and keep both versions. | Compare bytes, staged entries and branch before and after. No original file or index changed. A participant can explain what was preserved and where the draft lives. |
| 5 · Desktop and performance, D7 in parallel | Replay the same synthetic session in the existing client and the separate Rune trial. Include mixed long prose, code, a changing draft and an approval interruption. | Record build identity, first usable paint, process-tree memory, dropped updates, actual input, displayed intervals and accessibility. Publish failures alongside successes. |

**Example acceptance case.** A recorded proposal changes the booking threshold from `seats > 1` to `seats > 0`. The user renames `canBook` to `canReserve` in the draft. After an acknowledged save and a daemon restart, undoing the proposal must leave `canReserve` and `seats > 1`. A manual edit of the same threshold instead must open a comparison without changing either side. Restore an older archive in a separate trial. A client with a position from the superseded history must refresh before it can approve anything. Explain any absent edits and never present a restored draft as the latest known work.

Keep the study independent of payment, login, renderer selection and release signing. Before adding live access, require no silent data loss, unauthorized write, duplicate effect or stale approval in the fixture matrix. If history is incomplete, fall back to a read-only comparison. After the technical rehearsal, run the existing [first-use study](#p12) with independent participants. Only later packaged release tests can certify live providers, export or Apply.

**Research comparison.** [OpenCode snapshots](https://opencode.ai/docs/snapshots/) document a risk to later edits on restored paths. [T3 Code's turn view](https://github.com/pingdotgg/t3code/blob/6f1fd4a076e999a07e5b21f5626122d33cac1a5a/docs/user/diffs.md) identifies files for a turn. Compare the same adjacent-edit task on recorded product versions. Score retained user edits, recovery time, manual interventions and incorrect assumptions about file writes. Do not advertise superiority from documentation or synthetic tests alone.

**Implementation order after the tests.**

1. **M02–M03 and A01** · Fail empty test runs, stabilize preferences and layout, then demonstrate the offline task. On a fresh install, show which features work without a connected account.
2. **M04–M05 before A07** · Commit permission, priced reservation and operation identity together. Verify interrupted dispatch, late receipts and restoration of an older snapshot. No unattended work while a relevant effect remains unresolved.
3. **A04–A10** · Validate real connectors separately and keep the first edit trial in a disposable copy. Repeat the concurrent save tests before granting any write to an original file.
4. **M06, B02 and R02** · Prepare signing and package ownership early. Release only after testing actual artifacts on the target OS, finishing independent participant trials and closing the relevant recovery gaps.

### 0.1.0 · One complete real task

| Stage | Work, in order | Exit test |
|---|---|---|
| Alpha 1 · Local session | A01 open restricted project. A02 create a draft and stream fixture events through the daemon. A03 attach from CLI, disconnect the UI, validate the history and resume the cursor and cancel. | Both clients see one run, one final state and an intact draft after restart. A restored history forces a fresh snapshot. No provider needed. |
| Alpha 2 · Connection | A04 verified installation, repair and guided fallback. A05 Codex restriction checks before login and again before each task. A06 OpenAI key, destination, redaction, billing disclosure and non-generative checks. | Connect, cancel, reconnect and change account in separate test profiles. Preserve drafts. No paid generation or leaked credential. |
| Alpha 3 · Real task | A07 verify separately approved CLI and capped direct requests. A08 review one draft change. A09 remove it after a neighboring user edit. A10 export a new copy on a verified target. | Verify draft revision and restored bytes. Preserve original, staged entries and existing exports. Test a stale source, missing event, name collision, crash and ambiguous receipt. |
| Beta · Independent use | B01 signed test builds. B02 run the studies, platform, restore and memory checks in section 12. B03 local diagnostics preview, troubleshooting and voluntary feedback. | Meet the separate task thresholds. Retest critical findings and disclose unsupported combinations. |
| RC · Distribution | R01 freeze scope. R02 upgrade within one channel, exercise repair and uninstall. R03 finalize notes, licenses, hashes, signatures and provenance. | Verify candidate artifacts against the signed manifest. Test a populated same-channel predecessor or a labeled synthetic predecessor for the first release. Never open beta data directly from stable. |
| Stable · 0.1.0 | Finalize Windows-first D2 apply-with-backup + export fallback contract. Build and retest final artifacts from the reviewed release commit. | On **Windows x64**, prove installation/upgrade, offline sample, Codex + OpenAI paths, recovery fixtures, and WCAG/memory budgets. Keep Linux and macOS labeled preview until physical hardware verification. |

**What to cut first if delivery slips.** Remove cosmetic presets, additional package formats, extra providers and convenience shortcuts. Never remove the recovery test, safe cancellation, signed distribution, truthful capability labels or browser-based onboarding. If no verified installer exists on a target, publish the guided path and label its limits. If a core promise cannot be verified, stay in preview.

<a id="p11"></a>
## 11 · Development from 0.2 to 1.0

Apply the same cycle to every minor release. Prototype behind an opt-in flag, test the end-to-end task in alpha, validate with users in beta, freeze the candidate, verify upgrades and publish only when its evidence is complete. Each numbered item below becomes a trackable issue with dependent tests, docs and migration notes. Patch releases correct defects in already supported behavior.

### 0.2.0 · Keep your work when changing agents

**Depends on** 0.1 session history, connection manager, approvals and request preview. **Owner** Providers and Storage.

- [ ] 201 · Implement provider conformance tests for streaming, tool fragments, authentication, cancellation, usage and unsupported features. Qualify Anthropic, Gemini and compatible direct APIs individually.
- [ ] 202 · Add [ACP][acp] negotiation, external CLI guides and Ollama setup. Show experimentally supported versions separately. Allow profile rename, default per project and connection repair. Qualify the provider process and all delegated operations separately. Never advertise unverified terminal or filesystem capabilities.
- [ ] 203 · Export a versioned record of goals, decisions, files, changes, tests and open questions. Preview, redact and deduplicate Markdown or structured imports. Parse patches as untrusted proposals against a fresh local base and require the same validation and approval as a new change.
- [ ] 204 · Handoff creates a linked run after the user reviews included and omitted context, new cost and recipient. Add opt-in daily update checks after key rotation tests.

**Exit.** Transfer a task between two supported providers. Use a recording endpoint to verify the outgoing direct request excludes removed material. Verify the observable inputs to any CLI and disclose its limits. Test local-only inference with outbound traffic denied. A failed handoff preserves the original conversation.

### 0.3.0 · From a reviewed change to a draft PR

**Depends on** recovery, identity, operation reconciliation and secure storage. **Owner** Git and Desktop.

- [ ] 301 · Create, name, resume and remove isolated worktrees. Detect branch conflicts, sparse checkouts, submodules, dirty state and orphaned directories. Introduce scoped automatic edits only after trust checks. Worktrees share repository resources. Use a disposable, independently authorized copy for untrusted execution.
- [ ] 302 · Connect GitHub, map repository identities, show issues, branch protection and checks on the exact commit. Include a disconnected mode and account switcher.
- [ ] 303 · Offer staged review, commit, push, draft PR, line comments and a user-controlled draft release manager with explicit previews. Separate drafting from publication.

**Exit.** Use a disposable fork. Change the head during review, interrupt a PR creation and reconnect. No duplicate publication, stale approval or deletion of a worktree with user changes.

Keep public release publication outside unattended workflows. Require a fresh human decision for each remote action. Record an unresolved result instead of declaring success when the server cannot confirm a change.

### 0.4.0 · Voice, terminal and faster navigation

**Depends on** lifecycle management, destination consent and performance budgets. **Owner** Voice and Runtime.

- [ ] 401 · Lazy-load a user-controlled PTY after explicit project trust. Bound scrollback, require confirmation for multiline paste, restrict external links and clipboard actions and reject model-generated terminal input without separate approval. Add keyboard navigation and command search. Keep user PTYs separate from model tool channels. A pasted command cannot inherit authority from the renderer.
- [ ] 402 · Push-to-talk and toggle recording with visible microphone state, permission recovery, maximum duration, loss-of-focus handling and draft review. Add supported cloud presets, bounded custom HTTP extraction and explicit audio passthrough.
- [ ] 403 · Offer signed local inference packages for supported x86 without AVX2, optimized x86 and ARM64 separately. Download models on request, check licensing, unload after inactivity and require consent before any fallback to a different recipient.

**Exit.** Record and edit a draft offline with no egress. Revoke microphone permission mid-session. Close terminal and voice, then verify no orphaned child or retained inference model.

### 0.5.0 · Compare results and control cost

**Depends on** consistent usage accounting, handoff and isolated changes. **Owner** Core and Providers.

- [ ] 501 · Compare selected official direct APIs in isolated copies. Approve each recipient and the common context, then reserve the combined upper bound before dispatch. Reject the batch if any bound is unknown. Separate outputs, test results, latency and actual usage. Do not share writable scratch, credentials or launch grants across recipients.
- [ ] 502 · Recommend a model from required capabilities, privacy, latency and cost. Show the rationale, allow override and require confirmation before a provider change. Never silently fall back to a paid destination.
- [ ] 503 · Add usage breakdowns, price history, cache accounting and export. Keep estimates distinct from provider-reported charges.

**Exit.** Unknown pricing prevents admission. A failure after admission preserves the other results and the unresolved reservation. A person chooses what to apply.

### 0.6.0 · Supervised automation

**Depends on** verified direct API profiles, worktrees, enforceable budgets and process cleanup. **Owner** Runtime and Security.

- [ ] 601 · Require a dry run and explicit enablement in the logged-in user session. Store timezone, chosen occurrence for repeated times and policy for missing times. Skip missed runs by default. Use one durable admission per schedule and UTC instant. A new lease invalidates the previous worker’s authority before further effects.
- [ ] 602 · Enforce worktree, official direct key, spending and turn limits in the daemon. Add duration, concurrency, shared child budgets, approved test gates, emergency stop, notifications and results. No autonomous remote publication. Refuse tool execution if required process, file or network restrictions cannot be enforced.
- [ ] 603 · Enable approved MCP servers and hooks per trusted project. Show exact process, working directory, environment scope and available tools. Require renewed consent after material configuration changes.

**Exit.** Reboot during a job, duplicate a timer and wake a stale worker. Verify one admission and no automatic replay of ambiguous effects. Do not promise exactly-once execution at a remote service. An untrusted checkout, locked vault, subscription CLI or unbounded cost prevents execution.

### 0.7.0 · Reusable workflows without a plugin runtime

**Depends on** configuration schemas, permission review and reliable automation. **Owner** Platform and Design.

- [ ] 701 · Add reusable profiles, prompt templates and declarative Markdown, JSON or TOML workflows. Show expanded instructions, parameters, source and requested capabilities before use.
- [ ] 702 · Validate schema, provenance and compatibility on import. Review changes before upgrades. Allow disable, export, uninstall and recovery of a previous configuration. Do not embed secrets or silently enable project hooks.

**Exit.** A shared template opens inert, cannot expand its own authority and exports without credentials or local absolute paths. An invalid template cannot break startup.

Templates never inject hidden system instructions into an official CLI. A workflow requiring a loop is eligible only for the official direct API path under the automation policy.

### 0.8.0 · Large repositories and long sessions

**Depends on** stable event storage, measurements and reproducible workloads. **Owner** Performance and Storage.

- [ ] 801 · Add incremental scans, ignore rules, cancellable indexing and filesystem watcher coalescing. Keep generated snapshots outside watched project roots. Handle slow disks and removable media.
- [ ] 802 · Optimize paginated history, virtualized diffs, local search, cache eviction, WAL checkpoints, large-file previews and backpressure. Bound parallel work based on hardware and user preference.
- [ ] 803 · Publish repeatable tests for 100,000 paths, 10,000 messages, 30,000 changed lines and an eight-hour session. Include cancellation latency, disk growth and memory after closing panels.

**Exit.** No unbounded event queue, scan loop or unexplained growth in repeated identical workloads. Document measured limits by OS. Keep normal small-project performance within the regression budget.

### 0.9.0 · Compatibility rehearsal

**Depends on** feature scope freeze. **Owner** Quality, Security and Release.

- [ ] 901 · Inventory public IPC, CLI, configuration, workflow and export contracts. Test old fixtures and document each supported upgrade path, removal, fallback and deprecation.
- [ ] 902 · Review permission boundaries, secrets, signing, dependency provenance, accessibility, translations and platform installers. Track external review findings through retest. Run key-loss, corrupted-backup and unavailable-provider drills.
- [ ] 903 · Publish candidate docs, offline troubleshooting, support policy, privacy statement, compatibility table and issue templates. Conduct a full rehearsal on an unmodified candidate.

**Exit.** All high-impact findings have been fixed and retested or the affected capability is removed. Recovery is independently reproducible. No undocumented breaking change remains.

### 1.0.0 · Stable commitments

- [ ] 1001 · Freeze public contracts and guarantee upgrade routes from supported releases. The current [policy][security] covers main and the latest minor. Propose 90 days of critical fixes for the previous stable minor only after staffing, branch CI, signing and published end dates are approved. Otherwise publish the actual maintained window before 1.0.
- [ ] 1002 · Verify the final release on all advertised targets with signed packages, restore fixtures, evidence of security review, accessibility results, performance reports and migration guides. Publish known limitations for each connector.
- [ ] 1003 · Repeat the switch study with current T3 Code and OpenCode versions. Confirm at least one measurable user benefit before claiming a competitive advantage. Plan subsequent versions from observed needs.

**Exit.** The release owner signs off on compatibility, user data recovery and operational support. A feature count or target date cannot substitute for these checks.

<a id="p12"></a>
## 12 · Quality, usability and performance evidence

### First-use pilot and 1.0 study

In `v0.1`, run a lean **Windows-first pilot** with **3–5 external or beginner users** across the offline sample, eligible CLI account, and direct API key paths before Beta/Stable release (recording unassisted completion, wrong turns, cost clarity, and recovery comprehension). Reserve the full **30-participant formal usability benchmark** (10 assigned participants per path, >= 5 terminal newcomers per path) and the comparative switch study (`T3 Code` / `OpenCode`) as **`v0.2–v1.0` gates** once the product surface stabilizes. Use disposable projects, controlled test billing and explicit consent. Keep voluntary records local and delete identifiers after analysis. A simulated provider cannot qualify a real path.

| Path | Success without assistance | Proposed time target |
|---|---|---|
| Offline | Complete the example, explain what was simulated, undo and reset with networking denied. | Median under 2 minutes from launch. |
| Eligible account | Connect on a clean system, get an answer and explain the limits of CLI review. | Median under 5 minutes from launch to answer. |
| Direct key | Identify the recipient, remove a sensitive fixture, review the bounded request, remove a suggestion while retaining a user edit in the draft and export a new copy. Identify which file the editor will open. | Median under 5 minutes to first answer. Report time to safe undo and handoff separately. |

**Beta acceptance.** Require at least 80% unassisted completion overall and among beginners in each path. Use everyone assigned to that path, including dropouts and failed setups. Report counts and percentages, time among completers, total time including installation, and download or authorization waits. Track people screened out by missing credentials separately. All senders must identify the recipient beforehand. Any unintended charge, disclosure or lost edit blocks the affected route. Retest after substantial changes. This pilot guides product decisions and cannot establish market share.

**Switch study before 0.2.** Include current T3 Code and OpenCode users. Fix tool versions, starting files, task and comparable model access. Alternate order and reset the repository. Measure safe undo after a second edit, unassisted completion, cost understanding and voluntary return after one week. Ask which tool they would keep. Record missing features and differences in access or price. Compare like tasks only. If no clear benefit emerges, address observed friction before expanding the catalog. Repeat before 1.0.

Score private draft undo and undo on a live checkout separately. Record completion through the first working file in the user’s normal editor. A safe exported copy does not prove that the project was updated. Test whether users find the extra handoff worthwhile.

**Adoption risk for the first release.** Subscription-only users may complete setup yet never reach the main benefit. Count how many invitees can try the full workflow with existing credentials. Separate interest in the simulation from choosing OwnCode for a real project. If subscription users hit this barrier, test manual review of a pasted suggestion on a local copy first. Never require credit purchases to participate, read another tool’s tokens or enable automatic replay.

### Proposed engineering budgets

The M0 Windows audit measured three empty desktop tree medians of 100.53, 92.35 and 94.04 MiB of private resident memory, including six WebView2 children. The separate daemon used about 0.9 MiB. These are baseline observations on an i7-3770 without AVX2 and 16 GB of installed RAM. No macOS or Linux measurement is implied.

| Scenario | Proposed 0.1 budget | Measurement |
|---|---|---|
| Empty desktop | Keep the repository target below 90 MB | Include the desktop process tree and report resident and private metrics separately. Sample seconds 30–70, one median per launch. |
| Idle daemon | <15 MiB | Measure alone and with clients. No active inference. |
| Idle product | <1% average machine CPU | Five quiet minutes after startup. Disclose background work. |
| Startup | CLI warm p50 <50 ms, desktop interactive p50 <2 s | Cold and warm runs separate. Record p95 and include actual interactive readiness. |
| 1,000 messages | Desktop tree ≤220 MiB on Windows | Fixed mix of Markdown and code, no terminal. Validate scrolling, selection and search. |
| Streaming | Frame p95 ≤16.6 ms at 60 Hz | Replay 30 and 100 deltas per second for 60 seconds each. Record dropped frames, peak queue depth and time until Stop is acknowledged locally. |

**Counter choice & WebView2 mitigation tactics.** Define Windows idle memory compliance using **Windows Private Working Set** (reporting USS alongside it), keeping the decimal `90 MB` (`~85.83 MiB`) target. Because the 5-minute idle observation reached `86.70 MiB` USS (`~90.9 MB`), `v0.1` mandates concrete WebView2 footprint reductions: (1) pass restrictive `additional_browser_args` on Windows to disable unused background browser features (translation, autofill, heavy spellcheck, background networking); (2) keep zero bundled web fonts or icon sprite bloat; (3) strictly lazy-load optional Diff viewers, `xterm.js` terminal, and syntax highlighters so they consume `0 MB` when closed; and (4) virtualize message timelines. Keep Windows private working set, Linux PSS and macOS physical footprint separate. Always show process scope and unit. Remove the previous 110 MiB allowance.

**Reproduction.** Pin commit, release build, runtime, hardware, power mode, display, profile and fixture. Repeat at least five launches for memory and 30 per startup scenario. Separate cold and warm distributions. Publish samples, median, p95, variance and failure counts. Use the same reference device and prior build. Investigate comparable regressions above 10% for timing or 15% for memory even when inside the absolute limit. Start bounded queues and streaming tests in 0.1. Large stress fixtures expand in 0.8.

<a id="d6"></a>
### D6 · Windows measurements and quality controls

**Test conditions.** Windows 11 x64 build 26300, NTFS, Intel Core i7-3770 (4 cores, 8 threads, no AVX2), 16 GB installed, Rust 1.100.1, Node 22.24.0 and WebView2 159.0.4402.55. The three local executables were built in release mode, locked and offline, using the existing compiled web assets. The shell displayed 1200 × 780 at 96 DPI in a native spot check. A fresh WebView2 user-data folder was requested for each launch. No DevTools were attached. This is a developer machine without a controlled power or cache state.

**Memory.** Seven short launches. The first two established the sampling method. The last five supplied complete paired series with nine observations at 30, 35, 40, 45, 50, 55, 60, 65 and 69 seconds each. Each includes the desktop and six WebView2 children. Compare [Windows private working set][memwin] and psutil 7.2.2 unique set size (USS) on the same tree. Exclude the separate daemon from this table. Values are medians per launch, in MiB.

| Measure | 1 | 2 | 3 | 4 | 5 | Median |
|---|---|---|---|---|---|---|
| Windows private | 87.203 | 84.227 | 84.285 | 84.598 | 84.254 | **84.285** |
| USS | 84.059 | 83.773 | 83.832 | 84.141 | 83.797 | **83.832** |
| Sum of resident sets | 346.172 | 343.188 | 343.328 | 343.598 | 345.309 | 343.598 |

The native median is 88.38 decimal MB. Four of five launch medians met the target. The highest was 91.44 MB and would be missed using USS alone. With five observations the nearest-rank p95 equals the maximum. Repeat with a released package and a populated profile. Do not infer an improvement from the earlier measurements with different conditions.

**Historical CLI baseline.** Hyperfine, five warmups and 30 measured executions per command, no shell, clean home and an empty tool search path. Wall time in milliseconds, nearest-rank p95, zero failures in 90 measured runs. All warm medians were under 50 ms. The doctor result measures missing-tool discovery in that build. Rebaseline passive discovery and the optional helper probe separately. Installed tools, cold launch and desktop interactivity require separate measurements.

| Command | p50 | p95 | Maximum |
|---|---|---|---|
| `owncode --version` | 22.73 | 24.49 | 24.53 |
| `owncode doctor` | 24.37 | 25.12 | 27.22 |
| `owncode providers list` | 22.96 | 23.93 | 24.53 |

**Longer idle observation.** In a separate eighth launch, the desktop tree and the separate daemon with its console consumed 2.50 CPU seconds in 300 elapsed seconds, from second 30 through 330. Across eight logical processors this is 0.104% of machine capacity, within the 1% target in this trial. The daemon and console reached 1.789 MiB USS. Desktop USS over 11 observations had a median of 86.699 MiB and a sampled maximum of 96.730 MiB. This median exceeds 90 decimal MB. Include the long window alongside short launches and investigate the WebView2 children before accepting the target. This series does not establish a leak.

**Test suite.** All six Rust tests passed, consisting of two policy checks and four type exports. Formatting, strict Clippy, TypeScript and Biome passed. The [web test script][webscript] returned success with zero files. Vitest without the empty-suite allowance returned exit 1. M02 must require real web tests and include desktop checks in CI. The current health response only reports the local runtime stub. It cannot prove IPC readiness.

**Usability control.** Synthetic counts exposed two false passes. Eight of ten overall with three of five beginners fails the beginner threshold. Seven of eight finishers looks like 87.5%, but two excluded dropouts reduce the actual result to 70%. Nine of eleven and five of six beginners clears both numerical thresholds only. No participants were recruited. See [desktop findings](#p04) for layout and theme tests. Real onboarding, 1,000 messages, live streaming, installed packages, Linux and macOS remain unverified.

### Release verification matrix

| Layer | On every PR | Before publishing |
|---|---|---|
| Core and IPC | Stable formatting and strict Clippy. Locked minimum and stable builds, workspace tests including desktop, policy and serialization fixtures and complete generated type comparison. | Cross-version reconnect, malformed frames, duplicate request, slow client, interrupted execution and process cleanup. |
| UI | Biome from lock, type checks, nonempty tests, production web build, locale parity and keyboard checks. | Actual packaged WebViews, theme and scale, clean install, restore geometry, screen readers and reduced motion. |
| Providers and storage | Mock services, no production keys, offline sample, migration and rollback fixtures. | Approved sandbox accounts, cancel login, expired credentials, no keyring, quota, network loss, disk failure and restore. |
| Platform | Build Windows and Linux with real frontend assets on the minimum and stable compilers. Track a separate macOS preview after the required-check migration. | Windows 11 x64 and declared Windows 10 compatibility, macOS ARM64 and Intel where advertised, Linux x64 under GNOME, Plasma, Ubuntu, Mint and COSMIC. Also test a tiling compositor and mixed DPI on real hardware, including a non-AVX2 baseline. |
| Supply chain | License policy, Rust and JS advisories, pinned actions, least privilege, no release secrets. | SBOM, provenance, signed packages, clean upgrade, failed update, uninstall, retained data and key rotation rehearsal. |

Mark each OS, architecture, display server, package and connector combination **verified**, **preview**, **unsupported** or **untested**. Publish versions, date and evidence. An infrastructure cancellation is untested. Do not label it passed. Cross-platform parity is a release criterion for the three core desktop families.

**Minimum proposed proof for 0.1 (Windows-first) vs 1.0 (Multi-OS).** For `v0.1`, certify **Windows 11 x64** (and declared **Windows 10 x64** build bounds) end-to-end: offline sample, Codex CLI + OpenAI direct connection, draft undo / apply-with-backup / export fallback, SQLite `BEGIN IMMEDIATE`, crash/recovery fixtures, WCAG/reduced-motion, single-instance daemon, `store: false`, and the 3–5 participant pilot. Linux x64 compilation stays green in CI while Linux (Wayland/X11, GNOME/Plasma/tiling) and macOS (Apple Silicon) physical certification, the 30-participant study, and full multi-key TUF rotation are **`v0.2–v1.0` gates** per amended [ADR 0004][adr4].

<a id="p13"></a>
## 13 · Governance, delivery and risks

### How to run the roadmap

1. Treat this plan as the proposed baseline. Before implementation reconcile the older README milestones, security support claims and measurement targets. Record decisions on managed installation, checkpoint scope, database engine, release keys and daemon update recovery as follow-up ADRs. No GitHub changes are part of this document.
2. Create one milestone per minor release and one parent issue per user outcome. Use IDs from sections 10 and 11. Each issue records user outcome, owner, dependencies, target OS, acceptance fixture, negative test, data migration, recovery plan, translation keys and evidence. Track proposed, ready, in progress, review, verification and released separately.
3. Work in small branches with Conventional Commits and squash merges. Keep branch protection and required checks aligned with actual CI names. Pin actions to full commit SHAs, set minimum permissions and disable checkout credential persistence. Assign an independent reviewer for changes to signing, auth, permission or recovery logic. If none is available, obtain external review before public release of that capability.
4. Review risks and blocked tasks each week. Demonstrate a usable increment before opening the next major workstream. Keep an evidence bundle per candidate with commit, lockfiles, toolchain, installer hashes, tests, known issues and approval. Publish release notes in plain language covering changes, limitations, migration and recovery.

### Conflicts to settle before promising dates

| Source | Proposed change or unresolved commitment | Decision point |
|---|---|---|
| [README][road] and [ADR 0002][adr2] | Start with one direct integration and one CLI. Complete the other direct adapters, ACP and handoff in 0.2. Move full worktrees to 0.3 and voice to 0.4. Defer automated loops to 0.6. | Product · confirm the narrower scope before M01. Retain unsupported items in a visible backlog. |
| [README][road] and [ADR 0003][adr3] | Terminal remains in 0.4. Routing, schedules and declarative workflows move to 0.5–0.7. Parallel subagents and a general skills browser lack a validated use case. Keep them uncommitted. | Product · compare the 0.2 switch study against the cost of these features before scheduling. |
| [ADR 0001][adr1] and [ADR 0004][adr4] | Verify detached sessions, native window choices, desktop memory and equal OS support. Remove unsupported comparisons from future launch copy. | Desktop and Quality · settle measurements and minimum matrix before beta. |
| [Security policy][security] | Additional download hosts, signed updates from 0.1 and a possible support extension need a traffic inventory, key owners and incident coverage. | Security and Release · settle before the respective feature goes live. |

**Evidence record for D1–D6.** Carry forward the qualified results in revision 3. For each repeat, record owner, exact build, environment, fixture, invariant, observed outcome, reviewed evidence, decision and retest trigger. Treat new components, provider versions, price changes, installer changes, schema changes or a different filesystem as reasons to repeat affected checks. A passing mechanism test cannot close a product-level gate.

**Release flow**

```mermaid
flowchart LR
    A["Issue and test"] --> B["PR and CI"] --> C["Candidate commit"]
    C --> D["Build and sign"] --> E["Clean install and upgrade"]
    E --> F{"Release criteria met?"}
    F -->|No| A
    F -->|Yes| G["Approve and publish draft"]
    G --> H["Enable update metadata"]
    H --> I["Support and incident review"]
```

Use a protected release environment. Build once per final target and promote those exact tested bytes. Attach artifacts, hashes, SBOM and [attestations][attest] before [immutable publication][immutable]. Verify public downloads before enabling the update feed. If a critical defect appears, pause distribution, revoke affected metadata, preserve diagnosis and issue a higher signed patch. Never replace a published binary under the same version.

### Release blockers and ownership

| Risk | Owner | Required response |
|---|---|---|
| Lost edits, changed index or invalid recovery | Git and Storage | Disable the affected write path. Reproduce with a disposable fixture and retest recovery before re-enabling. |
| Unauthorized transfer, charge or command | Security and Runtime | Suspend affected route, investigate redacted evidence, communicate privately and verify remediation. |
| Upstream CLI or package changes | Providers | Remove unsupported claims, quarantine a revoked artifact, offer a verified alternate path and update the support matrix. |
| Signing key or package trust incident | Release and Security | Halt feed activation. Follow tested key recovery. Communicate safe repair paths independently of the compromised channel. |
| Missing platform proof or severe regression | Quality | Keep that target in preview. A core platform without coverage prevents the cross-platform stable claim. |
| Too many options obscure first use | Product and Design | Remove low-value choices from the main path. Repeat the task with new participants before adding more controls. |

**Support.** Use the repository’s [private reporting route][security] for security issues. Keep the existing targets of acknowledgement within 48 hours and triage within five business days. Diagnostics are opt-in, generated locally, redacted and previewed before export. Include build, OS, architecture, WebView, package owner, connector version and error codes. Exclude project contents and credentials. No automatic submission.

### First planning meeting

- [ ] Confirm the two initial connectors and identify a verified installation route on every advertised target. If an official route is unavailable, record the fallback and remaining friction.
- [ ] Name owners for M01–M06 and staff independent release review. Secure Windows and Apple signing access and test machines. Verify legal distribution rights before mirroring any third-party component.
- [ ] Repeat the verified disposable fixture set against the future packaged app. Include duplicate blocks, partial staging, an adjacent user edit, a deliberate conflict, stale approvals, cross-client races and a missing export receipt. Compare bytes, index, branch and user-visible status.
- [ ] Choose a date for the first usability session only after the offline example works. Estimate milestones from the first completed slice and publish uncertainties rather than speculative dates.

- [ ] Hold a pre-build walkthrough with a beginner and a maintainer using the three first-use paths on paper. Ask what gets sent, what can cost money, when a file changes and how to recover. Revise any step they cannot explain before committing the UI flow.

<a id="p14"></a>
## 14 · Evidence and reference points

The baseline is pinned to the inspected OwnCode commit. External guides are living documents. Recheck vendor terms, signing requirements, package provenance, endpoints and supported versions before each connector or installer release. The following sources describe mechanisms. Capacity targets, release order and product choices are design proposals.

- **Product** · [T3 Code guide][t3] · [T3 Code permissions][t3perm] · [OpenCode snapshots][oc] · [OpenCode permissions][ocperm].
- **Platform** · [Tauri window customization][window] · [Single instance][single] · [Capabilities][caps] · [WebView2 processes][webview] · [WCAG label in name][label].
- **Delivery** · [Windows signing][winsign] · [macOS signing][macsign] · [Updater][updater] · [GitHub release API][releaseapi] · [GitHub API best practices][ghbest].
- **Implementation examples** · [Zed database migrations][zed] · [Zed window decoration][zedwindow] · [GitButler restoration][gb] · [T3 Code checkpoint store][t3cp].

[base]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/README.md
[road]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/README.md#L81-L87
[adr1]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/docs/adr/0001-rust-daemon-and-tauri-v2.md
[adr2]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/docs/adr/0002-acp-and-provider-tos-boundary.md
[adr3]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/docs/adr/0003-universal-voice-and-opt-in-local-stt.md
[adr4]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/docs/adr/0004-os-native-ui-parity.md
[security]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/SECURITY.md
[ci]: https://github.com/ownware-dev/owncode/actions/runs/49706027748
[t3]: https://t3.codes/docs
[t3diff]: https://github.com/pingdotgg/t3code/blob/6f1fd4a076e999a07e5b21f5626122d33cac1a5a/docs/user/diffs.md
[t3usage]: https://github.com/pingdotgg/t3code/blob/6f1fd4a076e999a07e5b21f5626122d33cac1a5a/docs/user/usage.md
[t3handoff]: https://github.com/pingdotgg/t3code/blob/6f1fd4a076e999a07e5b21f5626122d33cac1a5a/docs/user/portable-handoffs.md
[t3perm]: https://github.com/pingdotgg/t3code/blob/6f1fd4a076e999a07e5b21f5626122d33cac1a5a/docs/user/permission-modes.md
[t3cp]: https://github.com/pingdotgg/t3code/blob/6f1fd4a076e999a07e5b21f5626122d33cac1a5a/apps/server/src/checkpointing/CheckpointStore.ts
[oc]: https://opencode.ai/docs/snapshots/
[ocperm]: https://opencode.ai/docs/permissions/
[codex]: https://developers.openai.com/codex/cli/
[server]: https://developers.openai.com/codex/app-server/
[api]: https://developers.openai.com/api/docs/quickstart
[billing]: https://help.openai.com/en/articles/9039756-billing-settings-in-chatgpt-vs-platform
[claude]: https://code.claude.com/docs/en/setup
[gemini]: https://geminicli.com/docs/get-started/installation/
[ocacp]: https://opencode.ai/docs/cli/acp/
[ollama]: https://docs.ollama.com/api/introduction
[acp]: https://agentclientprotocol.com/protocol/initialization
[contrast]: https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
[label]: https://www.w3.org/WAI/WCAG22/Understanding/label-in-name.html
[snap]: https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-snap-layout-menu
[win10]: https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro
[glass]: https://developer.apple.com/documentation/technologyoverviews/liquid-glass
[wayland]: https://wayland.app/protocols/xdg-decoration-unstable-v1
[portal]: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html
[wal]: https://www.sqlite.org/wal.html#walreset
[backup]: https://www.sqlite.org/backup.html
[ghauth]: https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app
[gitwt]: https://git-scm.com/docs/git-worktree
[semver]: https://semver.org/
[msi]: https://learn.microsoft.com/en-us/windows/win32/msi/productversion
[wix]: https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-bundler/src/bundle/windows/msi/mod.rs#L309-L370
[appimage]: https://v2.tauri.app/distribute/appimage/
[updater]: https://v2.tauri.app/plugin/updater/
[tuf]: https://theupdateframework.github.io/specification/latest/
[attest]: https://docs.github.com/en/actions/concepts/security/artifact-attestations
[immutable]: https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases
[window]: https://v2.tauri.app/learn/window-customization/
[single]: https://v2.tauri.app/plugin/single-instance/
[caps]: https://tauri.app/security/capabilities/
[webview]: https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model
[winsign]: https://v2.tauri.app/distribute/sign/windows/
[macsign]: https://v2.tauri.app/distribute/sign/macos/
[releaseapi]: https://docs.github.com/en/rest/releases/releases
[ghbest]: https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api
[zed]: https://github.com/zed-industries/zed/blob/329ef4875474f3074993e546f7f64034836ef073/crates/db/src/db.rs#L43-L138
[zedwindow]: https://github.com/zed-industries/zed/blob/329ef4875474f3074993e546f7f64034836ef073/crates/platform_title_bar/src/platform_title_bar.rs#L136-L215
[shellbase]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/apps/desktop/src-tauri/tauri.conf.json#L16-L19
[cargobase]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/Cargo.toml#L16-L19
[nontext]: https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
[gb]: https://github.com/gitbutlerapp/gitbutler/blob/eb9b247f6e9bc889d5bf7943b1dfd4b0e8ec68d7/crates/gitbutler-oplog/src/oplog.rs#L1292-L1362
[coreevents]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/crates/owncode-core/src/lib.rs#L53-L114
[gittrust]: https://git-scm.com/docs/git#_security
[gitstatus]: https://git-scm.com/docs/git-status#_background_refresh
[retention]: https://developers.openai.com/api/docs/guides/your-data
[responses]: https://developers.openai.com/api/reference/resources/responses/methods/create/
[pricing]: https://developers.openai.com/api/docs/pricing/
[stream]: https://developers.openai.com/api/docs/guides/streaming-responses
[mergefile]: https://git-scm.com/docs/git-merge-file
[catalogbase]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/crates/owncode-providers/src/lib.rs#L25-L72
[webscript]: https://github.com/ownware-dev/owncode/blob/9c85c35015466a585bcfb55d71348659e97932ed/apps/desktop/package.json#L6-L12
[winshare]: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew
[winreplace]: https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew
[memwin]: https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2
[autocommit]: https://www.sqlite.org/c3ref/get_autocommit.html
[t3idx]: https://github.com/pingdotgg/t3code/blob/fe80ae4e53dc67618eed3158e3c95f7989cdbdd4/apps/server/src/vcs/checkpointCaptureIndex.ts#L13-L18
[t3restore]: https://github.com/pingdotgg/t3code/blob/fe80ae4e53dc67618eed3158e3c95f7989cdbdd4/apps/server/src/vcs/GitVcsDriver.ts#L2536-L2563
[t3indexproof]: https://github.com/pingdotgg/t3code/blob/fe80ae4e53dc67618eed3158e3c95f7989cdbdd4/apps/server/src/checkpointing/CheckpointStore.test.ts#L291-L385
[ocedits]: https://github.com/anomalyco/opencode/blob/42a9d6469963350eb9ffc5994b06d4e76bff5e26/packages/core/src/tool/plugin/edit.ts#L347-L387
[ocrestore]: https://github.com/anomalyco/opencode/blob/42a9d6469963350eb9ffc5994b06d4e76bff5e26/packages/core/src/snapshot.ts#L231-L248
[vsedit]: https://github.com/microsoft/vscode/blob/8791bb7b117c5cb6c4c7a55e51668ed14a0f6dc0/src/vs/workbench/contrib/bulkEdit/browser/bulkTextEdits.ts#L226-L250
[vssave]: https://github.com/microsoft/vscode/blob/8791bb7b117c5cb6c4c7a55e51668ed14a0f6dc0/src/vs/platform/files/common/fileService.ts#L505-L545
[zedbuf]: https://github.com/zed-industries/zed/blob/329ef4875474f3074993e546f7f64034836ef073/crates/language/src/buffer.rs#L2482-L2499
[zedatom]: https://github.com/zed-industries/zed/blob/329ef4875474f3074993e546f7f64034836ef073/crates/fs/src/fs.rs#L1099-L1143
[jjwrite]: https://github.com/jj-vcs/jj/blob/6149e407620b8495849b5fef231c9e37640c26f7/local-working-copy/src/local_working_copy.rs#L2231-L2239
[gitlock]: https://github.com/git/git/blob/2b8f67cf026274450a444a363100d33b45040298/lockfile.h#L8-L30
[temppubwin]: https://github.com/Stebalien/tempfile/blob/57a1a347d710c6a36f6abc1f355bdcc86b561e2e/src/file/imp/windows.rs#L92-L113
[temppubunix]: https://github.com/Stebalien/tempfile/blob/57a1a347d710c6a36f6abc1f355bdcc86b561e2e/src/file/imp/unix.rs#L94-L130
[cmd2]: https://github.com/codemirror/state/blob/9c801279cb83011e6f92af778f4443406e8f1200/src/change.ts#L105-L139
[pmhistory]: https://github.com/ProseMirror/prosemirror-history/blob/445409bc99c88550c2312f5610829ecb25105a5f/src/history.ts#L38-L95
[xnu]: https://github.com/apple-oss-distributions/xnu/blob/f6217f891ac0bb64f3d375211650a4c1ff8ca1ea/bsd/man/man2/rename.2#L128-L146
[gitapply]: https://git-scm.com/docs/git-apply
[gitcas]: https://git-scm.com/docs/git-update-ref
[winsfi]: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle
[winrename]: https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_rename_info
[linrename]: https://man7.org/linux/man-pages/man2/rename.2.html
[linfsync]: https://man7.org/linux/man-pages/man2/fsync.2.html
[sqltx]: https://www.sqlite.org/lang_transaction.html
