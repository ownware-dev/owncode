# ADR-0007: Own the Windows scheduling and input changes in the Rune trial

* **Date:** 2026-12-16
* **Status:** Proposed

## Context

[D7](../owncode-master-plan.md#d7) requires a repeatable Windows fallback, accessibility and measured presentation. [ADR-0006](0006-renderer-evaluation.md) keeps the pilot replaceable. The [foreground tests](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-foreground.md) exposed a timer floor, intermittent wheel stalls and a failure in a Windows dead-key handler. Ownware needs to be able to fix these locally without waiting for a remote project to accept patches.

## Decision

Use a pinned, editable Rune source tree in the isolated Windows example. Keep the application clock in OwnCode and a minimal patch to the bundled winit in [the preparation tool](https://github.com/ownware-dev/owncode-labs/blob/main/tools/d7/fork.py). Keep the original Git revision and license files intact in the source archive. Retain the unmodified build for paired checks. Leave Tauri in the product until foreground interaction, software and physical GPU behavior, recovery and maintenance cost have all been reviewed.

Use a bounded compositor wait on a worker for active animation on Windows 11. Resolve it dynamically. On failure or unsupported Windows versions use absolute deadlines, skip expired ticks and stop as soon as the animation ends. Keep the render loop asleep when there is no pending work. Before expanding beyond the fixture, make cancellation explicit on window close, hide and suspend. Recalculate the deadline when the active display changes. Keep text editing, permission prompts and pointer events independent of the animation clock.

## Consequences

* The [later engine retest](https://github.com/ownware-dev/owncode-labs/blob/main/docs/d7-engine-retest.md) found six additional files only in the ignored build tree. The [reconstruction instructions](https://github.com/ownware-dev/owncode-labs/blob/main/tools/d7/patches/README.md) and patch preserve those edits outside the build tree. Include them in a clean CI reconstruction before relying on the fork for release.

* The local build can run without a live Git service once its inputs are prepared. It still contains third-party code. The current fork is a reproducible local experiment. The generated tree under `target` is disposable. Retain the patch in version control and back up the verified source archive before removing upstream access.
* An owned release needs an Ownware-maintained source mirror or reviewed import, dependency inventory, complete license notices, security updates, and a repeatable offline build with empty caches. Preserve upstream copyright, font and vendor licenses. Review each update as a diff against the pinned base and rerun the full matrix before changing it.
* Do not present the upstream MIT license as covering every transitive component. Do not put the unreviewed source archive or binaries in a release. Record the build identity and rollback version, keep the daemon protocol unchanged, and avoid silently switching users between rendering modes.
* A requirement to exclude all third-party implementation code would rule out a Rune-derived build. A clean reimplementation would require a separate engineering decision and cost estimate.

## Alternatives Considered

* **Maintain only an upstream dependency.** Pinned source is reproducible but the keyboard bug still affects this revision.
* **Replace the runtime's global timing constant.** A universal period would affect inactive windows and other platforms and drift from the active display.
* **Start a full graphics and text stack now.** No implementation has demonstrated accessibility parity or a competitive delivery schedule.
