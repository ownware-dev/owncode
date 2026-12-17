# ADR-0013: Test the minimum compiler and require explicit CI results

- **Date** 2026-12-17
- **Status** Proposed

## Context

The root and the independently resolved Windows helper advertise Rust 1.88. The current root lockfile rejects 1.91.1 for the desktop. The helper alone rejects 1.88. The separate Rune comparison rejects 1.95.0. The repository selects stable and currently has no exact minimum-version job. The [local and hosted investigation](https://github.com/ownware-dev/owncode-labs/blob/main/docs/evidence/ci/README.md) covers different revisions and must be read accordingly.

The hosted baseline lost the macOS job before a runner was assigned. The branch rules require this job. The local workflow can hide an early Cargo failure on Windows and does not supply the release helper needed for four I2 cases. A valid YAML file and a successful final command cannot establish complete execution.

## Decision

Adopt the [CI and toolchain contract](../ci-and-toolchains.md) in stages. Select 1.92.0 for the product and helper floor jobs. Retain current stable for formatting, Clippy, integration and routine development. Track 1.96.0 separately for the optional D7 experiment. Publish the support promise only after matching cold builds run on the relevant native targets. Keep the product's lockfiles and update the stated minimum together with any intentional dependency change.

Use six mandatory results covering Windows and Linux on both compiler tracks, the frontend and supply-chain checks. A single, stable final check must reject incomplete evidence. Keep macOS visible in a separate preview workflow after migrating the existing ruleset. Keep release qualification separate from merge checks. Require actual I2 preparation and execution on Windows.

## Consequences

Builds take longer than a single stable lane. Reuse only validated dependency caches, monitor cold and warm costs and keep release credentials out of all PR jobs. An independent helper build needs its own compiler assertion and lockfile review. A status-check migration requires a repository administrator and a hosted rehearsal. Keep existing producers and protections until replacement checks work.

This proposal changes documentation only. It grants no new worker capability, changes no GitHub rule and makes no platform certification claim.

## Alternatives Considered

- **Retain 1.88 and downgrade the graph.** This needs a separate compatibility and security assessment for the desktop stack and shared dependencies. The locked graph already rejects that toolchain.
- **Use one rolling stable compiler.** A dependency update can silently make the documented minimum unusable.
- **Raise every crate to the lab's minimum.** The experimental renderer would dictate requirements for unrelated product builds.
- **Mark macOS optional solely in YAML.** The existing ruleset still expects its status. A job that never acquires a runner cannot demonstrate successful execution.
- **Skip I2 outside a prepared workstation.** That would remove the only meaningful negative control for missing helper artifacts. Keep the prerequisite visible and require a qualified runner.
