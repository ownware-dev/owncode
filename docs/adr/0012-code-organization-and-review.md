# ADR-0012: Keep policy pure and enforce reviewable changes

- **Date** 2026-12-17
- **Status** Proposed

## Context

OwnCode has one product workspace, a separately resolved Windows helper and an experimental renderer. Cargo's root checks cover only part of this tree. The [working-tree review](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/engineering/README.md) found a clean Windows test failure, helper wire types alongside domain policy and a 282-line root component. A file can be short and still give the wrong layer authority. The first recoverable draft needs one implementation of its rules across two clients.

## Decision

1. Organize by use case inside existing crates. The daemon assembles dependencies. Runtime coordinates operations. Core owns deterministic decisions. Storage, launcher, providers and Git implement bounded operations. Only the daemon side can authorize a mutation. The renderer and CLI submit intentions over the versioned contract.
2. Keep the desktop IPC contract distinct from the internal launcher-to-MXC contract. Move shared helper DTOs behind a narrow, independently tested interface, initially a clearly named module. Extract a small Rust crate when the two builds can consume the same fixtures without acquiring each other's SDKs. Keep the MXC SDK in its separate build. The Rune lab stays outside the product graph.
3. Adopt the proposed [engineering standard](../engineering-standards.md). Review dependency direction, failure semantics and tests first. Measure physical file lines and parsed function spans separately. For ordinary new code, request review above 250 file lines or 40 function lines and block above 350 or 80 respectively, subject to the documented narrower script limits, test-file allowance and time-limited exceptions.
4. Record existing outliers. Block growth incrementally after a reporting period. Require independently runnable verification from clean outputs for each applicable workspace. A missing qualified Windows runner leaves the isolation gate outstanding.

## Consequences

A renderer experiment can reuse the same application behavior. Reviewers can identify the owner of a decision, test an adapter independently and trace an operation through recovery. Smaller modules add navigation and a helper contract adds compatibility work. Keep helpers private until a second consumer needs them. Require round-trip and version-skew fixtures before extraction. Do not split an OS lifetime or transaction solely to hit a number.

Adoption requires a later implementation change to contributor guidance, CI and lint configuration. This proposal changes no active repository rule, toolchain, dependency or runtime behavior. It leaves [session authority](0009-local-session-authority.md), [IPC trust](0010-local-ipc-trust.md) and [worker isolation](0011-agent-execution-boundaries.md) in force.

## Alternatives Considered

- **A crate per feature.** Small features would pay for public API commitments, extra manifests and dependency rules before their boundaries settle.
- **One shared protocol for UI, daemon and helper.** It exposes internal launch details to the public contract and couples independent release checks.
- **Immediate global size enforcement.** It would make unrelated fixes depend on broad refactors. Ratchet existing measurements and block new debt first.
- **Formatting alone.** Formatters cannot establish task ownership, crash recovery or the authority of a dependency.
