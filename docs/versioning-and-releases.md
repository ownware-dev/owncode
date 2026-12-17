# OwnCode Formal Versioning, Channels, and Release Governance

**Status:** Accepted Specification (normative via [ADR-0005](adr/0005-versioning-channels-and-release-governance.md) and [Master Plan Revision 6](owncode-master-plan.md#p09))

This specification defines how **OwnCode** formats, isolates, verifies, signs, and distributes releases across channels and operating systems. All rules apply uniformly to the bundled product triad (`owncode-desktop`, `owncode-daemon`, and `owncode` CLI) without duplicating version sources.

---

## 1. Real-World Industry Benchmarks

OwnCode's release model synthesizes proven patterns from leading AI coding tools and developer platforms:

| Reference | Observed Pattern | Adopted into OwnCode |
| :--- | :--- | :--- |
| **Anthropic · Claude Code** | Strict `MAJOR.MINOR.PATCH` SemVer; `latest` vs. `stable` track with ~1-week soak lag to filter critical regressions before broad rollout. | Separate rapid pre-release tracks from `stable` with a mandatory `>= 7-day` Beta/RC soak gate before promotion. |
| **OpenAI · Codex** | Coordinated CLI + Desktop App distribution; weekly Stable releases vs. daily Alpha/pre-release dist-tags, explicitly discouraging CI pinning on alpha. | Lockstep product triad (`desktop` + `daemon` + `cli`), distinct channel feeds, and explicit channel warnings against automation on unpinned pre-releases. |
| **Google · Antigravity** | Separate semantic compatibility tracks across App/IDE (`2.x`) vs. CLI (`1.x`) where needed; offline cached `/changelog` and headless `--print` release notes; enterprise/MDM rollout controls. | Decouple internal contract versions (IPC, DB schema, catalog) from product version; ship offline `owncode changelog [--print]` + *What's New* viewer. |
| **Microsoft · VS Code** | Side-by-side installable `Stable` and `Insiders` channels with isolated icons, settings, and directories; full 40-char Git commit SHA, ISO timestamp, and runtime versions embedded in every build. | Full side-by-side channel isolation (App ID, data dir, vault, Named Pipe, mutex) and structured immutable build metadata in every binary. |
| **Zed** | Dual `Stable` / `Preview` channels installable side-by-side with public GitHub release notes and explicit channel selection (`ZED_CHANNEL`). | Transparent channel switch/opt-in rules, never silently migrating production user profiles onto unstable channels. |

---

## 2. Canonical Product Version Grammar (SemVer 2.0)

OwnCode adheres strictly to [Semantic Versioning 2.0.0](https://semver.org/):

```text
MAJOR.MINOR.PATCH[-PRERELEASE][+BUILD]
```

### 2.1 Precedence Chain

Every release tag and binary string follows strict SemVer ordering:

```text
X.Y.Z-dev.<YYYYMMDD>.<run>  <  X.Y.Z-alpha.<N>  <  X.Y.Z-beta.<N>  <  X.Y.Z-rc.<N>  <  X.Y.Z
```

Examples:
* Nightly/Dev CI artifact: `0.1.0-dev.20261216.42`
* Alpha preview: `0.1.0-alpha.1` -> `0.1.0-alpha.2`
* Pilot Beta: `0.1.0-beta.1` -> `0.1.0-beta.2`
* Release Candidate: `0.1.0-rc.1` -> `0.1.0-rc.2`
* Production Stable: `0.1.0` -> `0.1.1` (patch) -> `0.2.0` (minor)

### 2.2 Single Source of Truth & Tag Immutability

1. **Canonical Version Source:** `[workspace.package].version` in root `Cargo.toml` is the sole product version source. Build/CI verification rejects any drift against `apps/desktop/package.json` and `apps/desktop/src-tauri/tauri.conf.json`.
2. **Immutable Git Tags:** Public tags use `v<MAJOR.MINOR.PATCH[-PRERELEASE]>` (for example `v0.1.0-alpha.1`, `v0.1.0`). Never embed `+BUILD` metadata in Git tags, never move or re-tag an existing version, and never publish `0.1.0-alpha.1` after `v0.1.0` exists.
3. **Pre-1.0 vs. Post-1.0 Semantics:**
   * **`0.MINOR.PATCH` (Pre-1.0):** `MINOR` increments for milestone deliveries and breaking internal/contract changes (with documented migration notes); `PATCH` increments strictly for backwards-compatible fixes.
   * **`MAJOR.MINOR.PATCH` (`>= 1.0.0`):** `MAJOR` increments for breaking public IPC, CLI JSON, or config contracts; `MINOR` adds backwards-compatible features; `PATCH` delivers bug and security fixes only.

---

## 3. Side-by-Side Isolated Release Channels

Modeled on **VS Code Insiders**, **Zed Preview**, and **Claude Code Stable**, every channel is physically isolated so users can install `Stable` alongside `Beta` or `Alpha` on the same Windows machine without corrupting databases, credentials, or running daemons:

| Channel | SemVer Format | Cadence & Audience | App ID (`APP_IDENTIFIER`) | IPC / Mutex / Data Isolation | Promotion Gate |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`dev`** | `X.Y.Z-dev.<YYYYMMDD>.<run>` | Automated CI/nightly; maintainers only, internal fixtures. | `dev.ownware.owncode.dev` | Separate profile dir, keyring service, Named Pipe (`\\.\pipe\owncode-dev-*`), single-instance mutex. | Passing `just verify` + nightly smoke build. |
| **`alpha`** | `X.Y.Z-alpha.<N>` | Weekly or milestone snapshots; early adopters testing preview features. | `dev.ownware.owncode.alpha` | Isolated from `beta` and `stable`; separate profile dir, keyring service, pipe, mutex, and icon badge. | Clean `main` commit, passing browser/CLI checks, SHA-256 + GitHub Artifact Attestations. |
| **`beta`** (`rc`) | `X.Y.Z-beta.<N>` / `X.Y.Z-rc.<N>` | Feature-frozen candidates; opt-in pilot testers. | `dev.ownware.owncode.beta` | Isolated from `alpha` and `stable`; separate profile dir, keyring service, pipe, mutex, and icon badge. | Signed builds (SignPath.io / Trusted Signing), migration + recovery drills, pilot completion. |
| **`stable`** | `X.Y.Z` | General production channel; default for end users. | `dev.ownware.owncode` | Production profile dir, keyring service, pipe, mutex. | **Mandatory `>= 7-day` soak** on latest `rc`/`beta` with zero critical regressions, rollback, or data-loss bugs. |

**Cross-Channel Downgrade Rule:** Production databases are **never** opened directly by `dev`/`alpha`/`beta` builds, and switching channels never downgrades a live database schema. Cross-channel data transfer happens strictly through verified, inert exports.

---

## 4. Deterministic OS Numeric Version Mapping

Windows PE resources, MSI (`WiX`), and OS bundlers reject alphanumeric SemVer prerelease suffixes (`-alpha.1`, `-beta.2`) or sort them incorrectly. OwnCode uses an explicit, reversible deterministic mapping generated by CI without altering the canonical SemVer string:

### 4.1 Windows PE `FileVersion` / `ProductVersion` & NSIS (`u16.u16.u16.u16`)

Windows PE binaries and NSIS installers derive a strictly monotonic 4-part numeric tuple `MAJOR.MINOR.PATCH.BUILDREV` (where `MAJOR <= 255`, `MINOR <= 255`, `PATCH <= 255`, `BUILDREV <= 65535`):

| Channel | `BUILDREV` Formula | Numeric Range | Example SemVer -> Windows Numeric |
| :--- | :--- | :--- | :--- |
| **`dev`** | `min(999, run_seq)` | `1 ..= 999` | `0.1.0-dev.20261216.42` -> `0.1.0.42` |
| **`alpha`** | `1000 + N` | `1001 ..= 1999` | `0.1.0-alpha.3` -> `0.1.0.1003` |
| **`beta`** | `2000 + N` | `2001 ..= 2999` | `0.1.0-beta.2` -> `0.1.0.2002` |
| **`rc`** | `3000 + N` | `3001 ..= 3999` | `0.1.0-rc.1` -> `0.1.0.3001` |
| **`stable`** | `4000` (exact release) | `4000 ..= 4999` | `0.1.0` -> `0.1.0.4000` |

*Invariant:* For any fixed `MAJOR.MINOR.PATCH`, `dev < alpha < beta < rc < stable` holds identically in both SemVer 2.0 ordering and 4-part Windows numeric comparison (`0.1.0.42 < 0.1.0.1003 < 0.1.0.2002 < 0.1.0.3001 < 0.1.0.4000`).

### 4.2 Windows MSI (`WiX`) Mapping

Windows Installer (`.msi`) ignores the 4th segment during `MajorUpgrade` comparisons and limits `ProductVersion` to three integers (`Major.Minor.Build`, with `Major <= 255`, `Minor <= 255`, `Build <= 65535`):

* Each isolated channel assigns its own fixed `UpgradeCode` GUID so `Alpha`, `Beta`, and `Stable` coexist without colliding in `MajorUpgrade`.
* Within a channel, CI maps `MAJOR.MINOR.(PATCH * 10000 + stage_offset)` only if MSI prerequisites require within-patch prerelease upgrades, or reserves MSI packaging exclusively for `stable` `MAJOR.MINOR.PATCH` releases while `dev`/`alpha`/`beta` ship via per-user NSIS installers.

### 4.3 Future macOS & Linux Mapping (Architecture-Ready)

* **macOS (when certified):** `CFBundleShortVersionString = "MAJOR.MINOR.PATCH"` (strict numeric triad); `CFBundleVersion` = strictly increasing integer CI build counter (never prerelease letters); full SemVer + channel stored in embedded `Info.plist` / build metadata.
* **Linux DEB / AppImage (when certified):** Debian packages map SemVer hyphen prereleases to tilde syntax (`0.1.0-beta.1` -> `0.1.0~beta.1`) so `dpkg` guarantees `0.1.0~beta.1 < 0.1.0`. AppImage filenames and update metadata preserve full SemVer (`OwnCode-0.1.0-beta.1-x86_64.AppImage`).

---

## 5. Immutable Embedded Build Metadata & Offline Changelog

Modeled on **VS Code (`code --version`)** and **Google Antigravity (`/changelog`)**, every compiled OwnCode binary embeds immutable compile-time provenance and surfaces it identically in `owncode --version --verbose`, `owncode --version --json`, redacted support bundles, and the desktop *About* view:

```json
{
  "product_version": "0.1.0-beta.1",
  "windows_numeric_version": "0.1.0.2001",
  "channel": "beta",
  "build_number": 2001,
  "git_commit": "9c85c35015466a585bcfb55d71348659e97932ed",
  "git_dirty": false,
  "build_timestamp_utc": "2026-12-16T14:30:00Z",
  "target_triple": "x86_64-pc-windows-msvc",
  "ipc_protocol_version": 1,
  "db_schema_version": 1,
  "os_runtime": {
    "windows_build": "26300",
    "webview2_version": "159.0.4402.55"
  }
}
```

### Rules
1. **Zero Dirty Releases:** Release CI forbids `git_dirty: true` (`-dirty` suffix). If the working tree has uncommitted changes during a release tag build, the pipeline aborts immediately.
2. **Offline Changelog Contract:** Every release tag requires an explicit `CHANGELOG.md` section following [Keep a Changelog](https://keepachangelog.com/) (`Added`, `Changed`, `Fixed`, `Security`, `Migration & Recovery`). Both `owncode changelog [--print]` and the desktop *What's New* surface read bundled release notes offline without hitting the network.

---

## 6. Independent Surface & Contract Versioning Matrix

One monolithic app version is insufficient when contracts evolve at different speeds. OwnCode versions six distinct boundaries independently:

| Surface | Versioning Scheme | Compatibility & Upgrade Rule |
| :--- | :--- | :--- |
| **Product Triad** (`desktop`, `daemon`, `cli`) | SemVer 2.0 (`Cargo.toml` lockstep) | Always built and shipped as one matched set per channel release. |
| **Daemon IPC Protocol** | Monotonic `u32` (`PROTOCOL_VERSION`) | Client and daemon negotiate overlapping min/max range and frame limit on handshake; reject mismatches with clear upgrade guidance. |
| **CLI Machine Output (`--json`)** | Explicit `schema_version` integer | Additive fields are non-breaking; field removal/renames increment `schema_version` (only after `1.0.0`, keep prior version for the documented support window). |
| **SQLite Local Storage** | Monotonic `u32` migration ID + SHA-256 checksums | Forward-only migrations inside per-profile write barrier; automatic staged backup before migration; reject opening newer schema from older binary. |
| **Signed Catalog & Pricing Data** | Monotonic `catalog_seq` + `expires_at_utc` | Updated independently from app binaries; validated against Ed25519 signature and monotonic anti-rollback counter. |
| **Portable Export & Backup Format** | Explicit `format_version` integer | Restores/imports validate schema, digest, and path confinement before hydrating records into a fresh database. |

---

## 7. Three-Gate Enterprise Release Verification ("Release Checks")

No build is promoted or tagged without clearing all three gates in sequence:

### Gate A · Pre-Tag Source Verification
* Clean Git working tree (`git_dirty: false`) and single-source version match across `Cargo.toml`, `package.json`, and `tauri.conf.json`.
* Matching `CHANGELOG.md` entry verified by CI script (no placeholder `Unreleased` header on a tagged release).
* Require the [M01–M02 verification contract](ci-and-toolchains.md) on the exact source revision. Record actual Rust and Cargo versions, runner images, lockfile hashes, test counts and verified helper and probe artifacts. A local `just verify` result is supporting evidence. Verify that required checks ran for the candidate SHA before tagging.
* Regenerate `ts-rs` bindings into an empty isolated tree and compare the full file set and bytes. Require separate product and MXC lockfile checks, JS and Rust advisory reviews, license and source checks and documentation link integrity. Any proposed lab component must pass its independent qualification before inclusion.

### Gate B · Protected Build, Signing & Provenance
* Built once per target inside a protected, tag-triggered release environment (signing credentials never exposed to PR workflows).
* Exact tested bytes promoted without recompilation; emit `SHA256SUMS.txt`, CycloneDX/SPDX SBOM, and GitHub Artifact Attestations (SLSA build provenance).
* Windows Authenticode signature policy: Alpha/Preview via SHA-256 + Build Attestations with transparent SmartScreen notice; Beta/Stable signed via SignPath.io (OSS) or Azure Trusted Signing.
* Signed Ed25519 update manifest pinning `product_version`, `channel`, `release_seq`, `windows_numeric_version`, `min_app_version`, `min_db_schema`, `max_db_schema`, `sha256`, `size_bytes`, and `expires_at_utc`.

### Gate C · Anti-Rollback, Soak & Recovery Checks
* **Anti-Rollback Storage:** Highest observed `release_seq`, `trusted_utc_floor`, and key-rotation history live outside restorable user-profile snapshots so restoring an old backup cannot re-enable downgraded or revoked releases.
* **Time & Key Safety:** Verifier rejects backwards system clocks relative to `trusted_utc_floor`, expired manifests, non-monotonic `release_seq` or `windows_numeric_version`, and revoked versions listed in `revoked_versions`.
* **Immutable Artifacts:** Never overwrite or delete-and-reupload binaries under an existing version tag. Any defect in `rc.1` ships as `rc.2`; any defect in `0.1.0` ships as `0.1.1`.
* **Upgrade & Repair Rehearsal:** Every `beta` and `stable` candidate must pass clean install, in-channel upgrade from the prior release, intentional migration failure recovery (leaving existing user data intact), and clean uninstall leaving user history unless explicitly purged.

---

<a id="update-channel-switching"></a>
## 8. Update Mechanism & Release Channel Switching

### 8.1 Update State Machine

OwnCode isolates network update checks, verification, staging, and maintenance-mode installation into explicit, recoverable states:

```text
Idle -> Checking -> Available -> Downloading -> Verifying -> Staged -> MaintenanceApply -> Healthy
                                                                        └─ (failure) ──> Recovered
```

1. **Cadence & Network Consent:**
   * **`v0.1`:** Strictly **manual** *Check for updates* (zero unsolicited background update requests).
   * **`v0.2+`:** Optional opt-in daily check; never downloads or installs binaries silently without showing release notes, exact byte size, schema migration notice, package owner, and restart impact.
   * **Active-Run Guard:** Never interrupt an active agent run, pending approval, or unsaved export. Defer application (`Busy -> Defer`) until all channel clients idle cleanly.
2. **Pre-Stage Cryptographic Verification Order:**
   * Verify Ed25519 signature of the update manifest against the pinned public key (plus explicit key-rotation successor chain).
   * Reject expired manifests (`now > expires_at_utc`) and backwards host clocks (`now < trusted_utc_floor`).
   * Enforce strictly monotonic `release_seq` and `windows_numeric_version` for the target channel (or verified `revoked_versions` non-match).
   * Verify artifact SHA-256 digest, exact `size_bytes`, and OS Authenticode signature (`SignPath.io` / `Azure Trusted Signing` on Beta/Stable) before allowing `MaintenanceApply`.
3. **Maintenance-Mode Apply & Atomic Recovery:**
   * Acquire global installation lock before profile locks -> drain desktop/CLI clients -> stop channel daemon -> stage recoverable SQLite + profile snapshots -> run installer/swap -> start daemon in maintenance mode -> run forward-only migrations and synthetic health read -> resume clients (or restore prior compatible binaries + generation pointer on failure without reopening new writes against broken data).

### 8.2 Release Channel Switching Policy

Because each channel (`dev`, `alpha`, `beta`, `stable`) uses an isolated `APP_IDENTIFIER`, data directory, keyring namespace, Named Pipe, and single-instance mutex, switching channels never corrupts user data:

* **Side-by-Side First (Default):** Selecting *Settings -> Updates -> Release Channel* (or `owncode channel install <alpha|beta|stable>`) installs the target channel side-by-side in its own isolated container rather than mutating the production `stable` profile in place.
* **Verified One-Way Seed (Optional):** When launching a newly installed `beta` or `alpha` channel, the user may optionally seed settings or history from an existing `stable` profile via an inert, checksum-verified export copy—leaving `stable` untouched and without copying live jobs or secrets automatically.
* **Safe Graduation (`beta` / `alpha` -> `stable`):** OwnCode strictly forbids downgrading a live database (`db_schema_version` must never decrease). Returning to `stable` either keeps using the `stable` isolated profile directly, waits until `stable` reaches `>=` the prerelease schema version, or imports history via verified inert export.
* **CLI Parity:** Provide identical scriptable inspection and switching through `owncode update check [--json]`, `owncode update apply`, `owncode channel status [--json]`, and `owncode channel install <alpha|beta|stable>`.

