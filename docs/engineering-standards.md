# OwnCode engineering standard

**Proposed for review · 17 December 2026 · [ADR-0012](adr/0012-code-organization-and-review.md) · [Measured baseline](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/README.md)**

This is a design for the next implementation changes. Existing checks and proposed checks are listed separately. It does not approve a renderer migration, a new dependency, an executable connector or a public release.

## 1. What a reviewer must be able to answer

For any operation, identify the caller, the decision, the only side effect, its budget, the observable result and how to recover when the result is lost. If two functions decide whether the same action is allowed, find one owner before optimizing either. A short function that quietly turns an error into success fails review.

**Example.** A user saves a private draft. The CLI and desktop independently display pending state. The daemon authenticates the caller. Runtime asks the domain if the base revision is current. Storage checks it again within the write transaction and commits the revision, operation receipt and public event together. If the reply vanishes, the next authenticated request looks up the same operation. A later cancellation can stop the run while preserving the save. The launcher has no role in this flow. The [session contract](recoverable-session.md) defines the durable semantics.

## 2. Dependency direction

The diagram shows the proposed call path. Arrows describe use at runtime. The table below defines source imports. Today the CLI can construct a launcher, the runtime returns protocol health and the demo uses a WebView. [The inventory](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/README.md) records those differences.

```mermaid
flowchart TD
    Web["React shell or future native view"] --> Host["Native desktop client"]
    Host --> Wire["Versioned local IPC"]
    Cli["CLI client"] --> Wire
    Wire --> Daemon["Daemon checks caller and scope"]
    Daemon --> Run["Runtime use case"]
    Run --> Policy["Core decision"]
    Run --> Store["Storage transaction"]
    Run --> API["Trusted API adapter"]
    Run --> Launch["Approved external action"]
    Launch --> Native["OS launcher"]
    Native --> MXC["Optional Windows helper"]
```

| Owner | Allowed dependencies and exports | Reject in review |
| --- | --- | --- |
| `owncode-core` | Pure values, immutable input, domain events, validation and deterministic transitions. Accept timestamps and IDs as inputs. | Files, clocks, random generation, environment, IPC types, SDK flags, Tokio, platform handles and unsafe code. |
| `owncode-protocol` | Versioned request, event and error DTOs, compatibility fixtures and generated client types. Convert to domain values at the service edge. | Authorization decisions, DB rows, worker request bodies and raw credentials. |
| `owncode-daemon` | Composition root. Own startup, peer authentication, service lifetime, concrete adapter construction and protocol mapping. | Business decisions in transport handlers. No second daemon in the desktop. |
| `owncode-runtime` | Use cases depend on core. Own cancellation, sequencing, resource limits and narrow interfaces for effects. Inject a concrete adapter at startup. | Client DTOs as state, provider SDK calls, raw SQL, UI labels or OS process handles. |
| Storage, providers, Git and voice | Depend on core and their own libraries. Export typed operations. Bind to runtime interfaces with a small adapter at composition when substitution is needed. | Cross-adapter calls, UI imports or a provider issuing its own grant. |
| `owncode-launcher` | Consume a validated grant. Own staging, OS containment, receipts and cleanup. Keep the Win32 API private. | Constructing user consent, selecting a different entitlement on failure or importing the MXC SDK directly. |
| `owncode-mxc` | Separate Windows build. Accept the private helper contract and return a bounded, versioned result. | Public IPC, desktop, persistent session store, ambient login data and general-purpose commands. |
| CLI and desktop | Depend on the public protocol and a native transport. Local build metadata and passive installation discovery can run offline. | Direct storage, unrestricted shell, direct agent execution or a second policy engine. |
| `tools/d7` | Benchmark fixtures and external comparison builds. Only product-to-lab data exported for testing is replayable. | Any production import of the lab, its SDK fork or timing hooks. |

**How to avoid cycles.** Keep consuming interfaces beside the use case. In Rust, implement the interface on a local wrapper in the composition crate when both the trait and concrete adapter are external. A single concrete dependency with no substitution need can stay a private module. Require a documented second consumer, an independent build/security boundary or a measured build benefit before adding a crate. Check normal, build and development edges separately using Cargo metadata for each target and workspace. Ban client imports of internal feature folders and direct host calls outside the bridge. Add a negative fixture for each forbidden direction.

**Where files go.** Paths below illustrate a vertical slice. Create a file only when it owns behavior. Do not scaffold empty directories for the rest of the roadmap.

```text
crates/
  owncode-core/src/draft/              revision, conflicts, domain tests
  owncode-protocol/src/draft/          requests, results, compatibility
  owncode-daemon/src/                  startup, transport, mapping
  owncode-runtime/src/draft/           save, resume, effect interfaces
  owncode-storage/src/draft/           queries, write transaction, receipts
  owncode-launcher/src/                grants, staging, ledger, supervision
    windows/                           handle owners, profiles, jobs, tokens
  owncode-mxc/src/                     SDK probe, request mapping, execution
apps/desktop/src/
  app/                                 composition, navigation, error boundary
  features/draft/                      view, state, actions, nearby tests
  platform/                            typed host bridge, preferences, OS signals
  ui/                                  accessible primitives with a second use
  lib/generated/                       protocol exports only
tools/d7/                              experiments with a separate test matrix
```

One feature exposes a small entry point. Keep internal modules private, use explicit exports and import another feature through its public surface. Put shared code under its real responsibility, such as `revision`, `deadline` or `output_capture`. Reject generic dumping grounds named `utils`, `common`, `helpers` or `manager`. Co-locate a small test. Move long fixtures and multi-scenario tests into named suites. One integration test binary can load several scenario modules to avoid repeating link costs.

## 3. Size and complexity budgets

These are OwnCode policy proposals derived from the [68-file baseline](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/source-inventory.csv). There is no universal safe file length. Start with these values, record review time and exceptions, then reassess after 20 merged changes. Length prompts a design question. Correctness, clarity and a coherent lifetime take precedence.

| Measured item | Review above | Block above |
| --- | ---: | ---: |
| Handwritten product source, examples, native lab source and CSS, lines per file | 250 | 350 |
| Dedicated test file, including fixtures written as code | 300 | 450 |
| Script or task file, including Python, plain JS, shell, CMD and Just | 120 | 200 |
| Shell or CMD entry wrapper, lines per file | 20 | 40 |
| Function, method, closure, React component, hook or test body, lines | 40 | 80 |
| Nested control-flow decisions per function | 3 | 4 |
| Independently meaningful positional inputs to one call | 4 | 6 |
| JS/TS cognitive complexity per function, using Biome's metric | 10 | 15 |
| Handwritten added plus removed lines in a PR | 300 | 600 |

**Counting rules**

- Count physical lines after formatting, including blank lines, comments and inline tests. LF and CRLF count equally. Use the strictest applicable file category. A Rust executable is a native source file even when launched by a script. An inline test does not turn a production file into a dedicated test file.
- Parse a function from its declaration through its last line inclusive. Count nested functions independently even though the parent spans them. For Python use the syntax tree. For Rust, TS, TSX, JS and C++ use pinned grammars. Track parse errors explicitly. Macro expansions, callbacks hidden inside macro token trees and shell control flow require human review. Measure scripts and task recipes by file and inspect every nontrivial recipe.
- Count nested branches, loops and matches inside a function. Sibling arms, guard returns and sequential checks do not add depth. Treat `else if` as a sibling. Exclude the method receiver from the positional count. A named parameter object must describe one concept. Do not hide dependencies in a global context. JSX depth and SQL complexity need semantic review.
- Count PR churn from the merge base using rename detection. Include tests. Report documentation, generated artifacts, lockfile changes, binary assets, immutable migration history and imported datasets separately. Require provenance, size, compatibility or regeneration checks for each exclusion. New migrations still require a focused review. A generated marker alone grants no exclusion.
- The [long-unit list](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/long-units.csv) measures source spans only. It does not claim a cognitive complexity score, depth, branch coverage or maintainability rating. Clippy's line count and these spans differ. Do not compare a Clippy complexity score with a Biome score.
- Trigger a review when a threshold is exceeded. Record the reason to keep a cohesive state transition, split independent decisions, or move effects out of pure logic. Never compress whitespace, strip explanations, chain opaque calls or split into `part1` and `part2` to pass a threshold.

**Existing debt and exceptions.** Report for five PRs with no size-only failures. Then block new violations of the hard ceilings and any increase to existing above-limit files or functions. Compare by path and qualified symbol against the merge base, including renames. Review unmatched or anonymous units manually. Existing violations may shrink in steps. A safety fix can proceed with a recorded exception covering symbol, owner, rationale, maximum, tests, reviewer, issue and expiry within 30 days. The next PR touching an expired exception must resolve or renew it. A waiver cannot authorize missing security evidence, broken builds or a policy bypass.

## 4. Writing code

### Rust 2024

- Follow [rustfmt and the Rust style guide](https://doc.rust-lang.org/style-guide/). Use `snake_case` for modules and operations, `UpperCamelCase` for types and `SCREAMING_SNAKE_CASE` for constants. Prefer verb names that distinguish `inspect`, `plan`, `authorize` and `execute`. Use `pub(crate)` or narrower unless an external caller needs the type. Avoid re-exporting whole modules.
- Make illegal combinations hard to express. Use different types for an untrusted request, a validated plan and a grant issued by the daemon. Use distinct IDs, typed durations, byte limits and explicit units. Model lifecycle with enums and exhaustive matches. Deserialize into bounded input, validate, then construct the trusted value. A digest alone cannot grant authority.
- Return typed errors from libraries. Preserve the cause and a stable public code. Add context at process boundaries and redact paths, prompts, secrets and output. Never use `unwrap()` or `expect()` in libraries. Propagate failures from test helpers with `Result` or use an assertion with a meaningful diagnostic. No silent empty value for a failed read. Record partial output, truncation, timeout, cancellation and cleanup separately.
- Keep normal Rust safe. Confine FFI to OS-specific modules. Each unsafe block needs a nearby `// SAFETY:` comment identifying pointer validity, ownership, lifetime and thread constraints. Keep one owner per handle and release exactly once. Review all early returns, partially initialized values and cleanup failures. No duplicated handle-close logic in two branches.
- Use structured task ownership. Bound bytes, message count, parallelism and wall time. Every background task has an owner, a shutdown path and a join result. Do not hold a lock, writer transaction or borrowed UI state across `.await`. Isolate blocking I/O from Tokio workers. A deadline must cover reads, process exit and final draining. Track incomplete cleanup durably.
- For a public API, describe invariants, side effects, failure, cancellation and a minimal example where it clarifies usage. Follow the [Rust API checklist](https://rust-lang.github.io/api-guidelines/checklist.html). For exceptions use the narrowest lint scope with a reason and a test. Prefer checked `#[expect(...)]` when supported. Remove broad exemptions as the file is split.
- Verify workspace lint inheritance for every member, then repeat for the helper. Keep the SDK and heavy native dependencies out of the main build. Check locked dependency metadata and run the claimed compiler, stable compiler and ordinary hardware target. Do not publish a compiler floor established from metadata alone.

### React, TypeScript and the desktop host

- Keep `App` responsible for composition. Extract preferences and OS synchronization into hooks, isolate native calls in a typed bridge, and place navigation, sample review and settings in their respective features. Rendering is pure. A click initiates an action. Effects synchronize an external subscription and clean it up. Compute derived state during render. Cancel obsolete work and reject stale results by generation.
- Keep `strict`, `noUncheckedIndexedAccess`, `noImplicitOverride` and unused checks. Adopt `exactOptionalPropertyTypes`, `noImplicitReturns` and `noUncheckedSideEffectImports` after confirming the current trial in CI. Use `unknown` at the boundary, validate runtime shapes and narrow discriminated unions exhaustively. Distinguish absent, null, redacted and unknown. No casts to bypass validation, blanket `any` or ignored promise rejections.
- Keep Biome formatting at two spaces, 100 columns, double quotes and semicolons. Name React components in PascalCase and hooks `useSomething`. Export named operations. Keep JSX declarative. No inline parsing of an IPC event or provider stream. Include public initialization JS and configuration files in explicit checks, since the current Biome and TypeScript globs differ.
- Keep only the latest local interaction state in the UI. The authoritative draft, execution status and recovery history belong to the daemon. Limit rendered history, batch stream updates and unsubscribe on close. Measure typing, scrolling, startup and process-tree memory before adding memoization. Check the [product budgets](owncode-master-plan.md#12--quality-usability-and-performance-evidence) on the baseline hardware.
- Use [Tauri capabilities](https://v2.tauri.app/security/capabilities/) per window plus a command manifest, typed arguments and service authorization. No broad native shell, file or network pass-through. Keep generated bindings read-only. A future native renderer must consume the same application contract, replay the same accessibility scenarios and keep its event loop out of runtime.

### Design, localization and assets

One semantic token owns each visual role. Keep contrast, focus, surface and elevation tokens separate from OS material effects. Use the [design system](design-system.md) and [localization plan](localization.md). All visible copy and accessibility names have matching English and Brazilian Portuguese keys, placeholder types and plural behavior. Keep document language, focus order, screen-reader labels and keyboard shortcuts correct through live changes. Never encode state solely with color.

Keep native frame behavior as the fallback. Verify minimize, maximize, restore, snapping, drag, resize, scale change and keyboard navigation on the named OS build. Use a shared layout and platform adapters. Opt into system materials only with supported APIs and accessible fallbacks. Windows high contrast and reduced motion, macOS reduced transparency and Linux compositor/theme differences each need an explicit test. Keep experimental renderers and uncertified systems labeled.

Asset changes include source, license, deterministic export recipe, pixel dimensions and bundle references. Validate PNG integrity and transparency, every ICO and ICNS frame, SVG structure and external-resource policy, generated references, dark and light backgrounds and installed icons. Inspect actual title bar, task switcher, launcher and installer at supported scales. A build cannot replace that inspection.

### SQLite, protocols and external processes

- Use explicit columns and bound parameters. Keep one owner for migrations and the writer. Version immutable migration files. Test upgrade from the oldest supported database, interrupted migration, failed integrity check and restore. Keep transactions short, inspect query plans with representative data and paginate by a stable key. No network or agent operation in a write transaction.
- Test the same operation twice, a duplicated operation with different contents, concurrent stale revisions and a lost acknowledgment. Inspect receipts before retrying an ambiguous effect. Separate transient retryable errors from terminal denials. See [local security](daemon-ipc-security.md) and [recovery](recoverable-session.md).
- Bound frames before allocation, authenticate the caller, authorize the operation and reject unsupported versions. Separate public errors from diagnostics. Audit actions with correlation IDs and sizes. Keep secrets, private drafts, raw command output and stable machine identifiers out of logs.
- Discover passively. Require verified identity, a fresh environment, a neutral directory, fixed arguments, bounded I/O and explicit containment for executable probes. No vendor credential scraping, hidden prompts, hidden telemetry or automated replay through a vendor CLI. Treat tool output as untrusted data. A missing prerequisite produces a distinct blocked or inconclusive result. Consult [worker qualification](agent-isolation.md#qualification).

### Automation, Python, C++ and CI

Use one short recipe per task. Resolve paths relative to the tool root and pass arguments as an array. Never interpolate user input into a shell command. Preserve the failing exit status and support paths containing spaces and Unicode. Keep build products, reports in progress and interpreter caches out of the index. Reuse the same tasks locally and on CI, with OS-specific entry points where necessary.

For Python use [PEP 8](https://peps.python.org/pep-0008/), type hints at module boundaries, `pathlib`, explicit encoding, context managers and time-limited subprocesses. Separate capture, validation, statistics and report formatting. Include workload, versions, units, warmups, sample counts, percentile method and missing observations. Never present two different timing boundaries as interchangeable. In the optional C++ observer use RAII and small typed functions per [C++ Core Guidelines F.2 and F.3](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#Rf-single). Avoid adding native build requirements to the app.

Pin Actions to full commit SHAs with minimal permissions. No secrets for untrusted builds. Generate artifacts from the tested revision and bind version, platform, digest, provenance and dependency inventory together. Code review includes the lockfile delta, source provenance and reason for any new dependency. Keep support claims consistent with the [release policy](versioning-and-releases.md).

## 5. First changes in order

| Order and owner | Change to plan as a separate PR | Acceptance |
| --- | --- | --- |
| 1 · Release and Quality, M01–M02 | Implement the [CI and compiler contract](ci-and-toolchains.md) in stages. Include required sources, exclude caches and separate helper preparation from the portable build. | A fresh clone passes on the proposed floor and stable. Both clients build. Empty, skipped or missing mandatory evidence blocks qualification. |
| 2 · Runtime and Platform, M04 | Add regression tests for the [review findings](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/README.md#what-still-blocks-confidence) and [launcher security evidence](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/launcher-security/README.md). Implement the staged [launcher hardening plan](launcher-security-hardening.md) ([ADR-0014](adr/0014-launcher-security-and-verification-hardening.md)) covering ownership/ACLs (`M04a`), lock-guarded cleanup (`M04b`), passive diagnostics & scrubbed env (`M04c`), typed stream capture (`M04d`), and positive-controlled clipboard verification (`M04e`). | For every fault (`L1`–`L7`), reproduce an explicit negative outcome and a positive control. Block executable integrations while unresolved. |
| 3 · Platform, M04–M05 | Split `gate_i2.rs` into a harness, fixtures and scenarios by property. Share expectations across backends with named differences. Split `i2_probe.rs` by operation. | Preserve the twelve existing scenarios and add the missing controls. Each failure reports backend, property, setup status and failed invariant without user data. |
| 4 · Core and Runtime | Split `isolation.rs` into grant, validation, outcome, tests and internal helper contract. Split `launcher.rs` into selection and orchestration. Separate input materialization, identity checks and cleanup in `staging.rs`. | Cross-build fixtures for request and response versions. Same decisions on the same input. No public helper fields exported to the UI. |
| 5 · Platform | Move profile and attribute lifetimes out of `appcontainer.rs`. Separate command preparation, suspended launch, verification and supervision. Split `mxc_bridge.rs` and MXC `lib.rs` by probe, mapping, transport and execution. | One explicit owner per live resource. Inject a fault after each acquisition. The next run cannot inherit any previous input, handle or identity. |
| 6 · Desktop and CLI, M03–M04 | Extract `App.tsx` into shell, navigation, preferences and platform bridge. Split sample actions from rendering. Separate CLI parsing, doctor, catalog and presentation. | UI behavior and keyboard tests, two locales, one command contract, zero external execution during passive discovery. |
| 7 · Runtime and Storage, M04–M05 | Implement one recoverable draft slice under the new boundaries. Keep all external agents off. | [Two-client recovery proof](recoverable-session.md#qualification) including stale revisions, cancellation and a lost reply. |
| Independent · D7 | Separate the native lab view, input and measurement from its entry point. Resolve source policy independently. | Reproduce the same workload and timings on a qualified foreground run before changing the renderer decision. |

Use focused Conventional Commits in English. Each PR should own one behavior or mechanical move. Record motivation, affected boundary, assumptions, alternatives, failure behavior, tests, sizes, platform coverage, migration and rollback. Keep dependency updates and mechanical moves apart from policy changes. Ask a second reviewer familiar with the affected boundary for changes to unsafe lifetimes, grants, schema compatibility, secret handling or release provenance. If a required review is pending, document it explicitly.

## 6. Verification contract

**Current tools.** The [working-tree review](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/README.md) and [compiler trials](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ci/README.md) distinguish product, helper, web and lab checks. The current `just verify` cannot establish all four. [ADR-0013](adr/0013-ci-and-toolchain-contract.md) specifies the proposed minimum, hosted jobs and safe migration of required checks.

| Job | Required evidence |
| --- | --- |
| Static and architecture | Check formatting, Clippy with warnings denied for every relevant target, Biome, strict TS, module directions, size deltas and exception expiry. Check generated files including additions and removals after clean regeneration. |
| Product tests | Core decisions, protocol compatibility, storage fault injection, runtime concurrency, CLI and daemon diagnostics, desktop library and frontend tests. Assert nonzero counts for required suites and reject newly ignored tests without an issue and expiry. |
| Windows isolation | Build the release helper from its own workspace with its intended local configuration, then explicitly build the debug example and pass verified artifact paths. Run the same test plan on a qualified Windows host with a fixed concurrency policy. Surface unsupported hosts as blocked. No implicit search of stale artifacts. |
| Independent builds | Check MXC and D7 lockfiles, formats, tests and dependency policies separately. A D7 source rejection blocks promoting that experiment. A missing MXC prerequisite blocks claiming I2. |
| Security and release | Audit Cargo and pnpm inputs, report maintenance notices separately, review licenses, test upgrade and rollback, and check artifacts against the exact release manifest. |
| Experience | Build the real frontend before packaging. Exercise launch, focus, keyboard, zoom, offline recovery, installed icons and accessibility on each advertised build. Record physical hardware, renderer, sample size, traces and memory boundaries. |

**Before merge**, attach an expected and an observed result. Include at least the ordinary path, a denied or invalid path and a recovery path when an effect can partially succeed. For a bug, demonstrate that the regression test fails for the old behavior and passes after the fix. For a performance claim, specify the workload and baseline before running it. A passing unit suite cannot substitute for an unrun operating-system or usability test.

## 7. Why these conventions

- [rust-analyzer's architecture](https://rust-analyzer.github.io/book/contributing/architecture.html) describes invariants per component. [VS Code's ESLint configuration](https://github.com/microsoft/vscode/blob/main/eslint.config.js) encodes allowed layer imports. OwnCode should publish each boundary and test one prohibited edge.
- [Google's small-change guidance](https://google.github.io/eng-practices/review/developer/small-cls.html) focuses on a coherent review. The numerical ceilings in section 3 are local proposals. [Biome's complexity rule](https://biomejs.dev/linter/rules/no-excessive-cognitive-complexity/javascript/) supplies the JS/TS ceiling of 15. [Clippy configuration](https://doc.rust-lang.org/clippy/lint_configuration.html) exposes different measurements.
- [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), [Rust version requirements](https://doc.rust-lang.org/cargo/reference/rust-version.html) and [Cargo test target selection](https://doc.rust-lang.org/cargo/commands/cargo-test.html) inform independent build checks and explicit prerequisites.
- [Thinking in React](https://react.dev/learn/thinking-in-react), [effect guidance](https://react.dev/learn/you-might-not-need-an-effect) and [TypeScript optional properties](https://www.typescriptlang.org/tsconfig/exactOptionalPropertyTypes.html) inform the UI state and boundary rules.
