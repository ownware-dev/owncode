# ADR-0006: Keep the renderer replaceable through the Windows pilot

* **Date:** 2026-12-16
* **Status:** Proposed

## Context

[ADR-0001](0001-rust-daemon-and-tauri-v2.md) leaves [D7](../owncode-master-plan.md#d7) open. The [Windows experiments](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-windows.md) compare the same synthetic thread in the current shell and a pinned version of Rune. Windows selected a software DX12 adapter for Rune on the Intel HD Graphics 4000 machine. This makes graphics compatibility and CPU cost as important as process memory.

## Decision

Keep the current desktop available for the offline pilot. Prioritize Rune for the next Windows comparison. Defer the production renderer choice until the selected candidate passes the existing D7 limits in a representative foreground workload. No new WebView2 flags enter the shipping configuration.

Keep review state, permissions, cancellation, spending and persistence behind typed domain and protocol boundaries. Implement authenticated daemon IPC independently. Both clients must be able to consume the same recorded session events. Keep Rune in a separate Cargo workspace throughout the trial. Require a measured result on a supported physical DX12 GPU and a fallback machine before authorizing a port.

## Consequences

The [foreground results](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-foreground.md) supersede the inactive measurements for desktop timing. [ADR-0007](0007-owning-the-rune-trial.md) proposes how to maintain local scheduling and input fixes without committing the product to a renderer.

* Trial the [direct CPU path](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-rune-performance.md) on software adapters. It reduced the wheel test's median p95 from 40.53 ms to 14.74 ms on the host. Keep the diagnostic override local to the example. A production policy requires supported adapter selection, correct rendering of complex scenes, a tested handover and measured foreground presentation.
* M0 sample work can proceed. Freeze renderer-specific feature expansion while the decision is open. Share fixtures and expected outcomes across clients.
* A second prototype costs maintenance. Pin the Rune revision and all matching platform patches together. Audit the separate lockfile, including licenses, and rerun the checks on each update.
* Carry forward the existing minimum window size, locale and theme persistence, native decorations, CSP or equivalent capability boundary, packaging, signed-update policy and accessibility criteria. A different UI must not reroute credentials or execute project commands.
* If neither client passes, keep the preview scope and publish the failed checks. A threshold change needs a new recorded decision.

## Alternatives Considered

* **Unconditional Tauri adoption.** Existing product work lowers the delivery cost. Process-tree memory still needs work.
* **Immediate Rune migration.** Promising private memory. Windows graphics, accessibility and integration work remain open. The upstream OpenCode application and its backend are outside the proposed dependency boundary.
* **Custom engine.** Defer under the schedule criterion. Building text input, selection, UIA and driver recovery in-house would delay the first working provider. No performance result is attributed to an unbuilt renderer.
* **Slint.** Keep as a reserve if Rune fails an essential check. Candidate B explicitly allowed either framework. A separate evaluation must review its licensing options and backend choice.
