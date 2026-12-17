# ADR-0001: Local Rust Daemon + Tauri v2 Desktop Architecture

* **Date:** 2026-12-15
* **Status:** Accepted (Amended 2026-12-16 — UI frontend subject to Gate D7 spike)

## Context
OwnCode targets developers running on modest hardware (e.g., 16 GB RAM, 4-core CPUs) across Windows, Linux, and macOS. Electron-based control planes routinely consume 500 MB to 2+ GB of RAM and risk killing active agent sessions when the UI window restarts or closes. At the same time, OwnCode requires rich, accessible UI primitives: selectable Markdown, Portuguese/international IME dead-key input, syntax-highlighted code and side-by-side diffs, `/` and `@` menus, custom OS-native titlebars, and signed auto-updates.

## Decision
1. Build the entire engine (`core`, `protocol`, `providers`, `storage`, `git`, `voice`, `runtime`, `daemon`, `cli`) in **Rust** using **Tokio**.
2. Run a decoupled local daemon (`owncode-daemon`) communicating with both the desktop UI and the public CLI (`owncode`) over authenticated local IPC (Named Pipe on Windows, Unix Domain Socket on macOS/Linux).
3. Start desktop shell exploration with **Tauri v2** (using each OS's native WebView) and a lean **React + TypeScript + Tailwind CSS v4** frontend, with **Biome** for linting/formatting and **`ts-rs`** for generating TypeScript IPC contracts directly from Rust.
4. Keep the UI lightweight via `requestAnimationFrame` delta batching, list virtualization, CodeMirror 6 (instead of Monaco), and lazy-loaded optional surfaces (`xterm.js`).
5. **Gate D7 Spike Amendment (2026-12-16):** The decoupled `owncode-daemon` + authenticated local IPC boundary is locked and strictly UI-agnostic. Before locking the `v0.1` desktop rendering layer, the frontend must clear the empirical [Gate D7 Comparative Spike](../owncode-master-plan.md#d7) benchmarking tuned Tauri v2/WebView2 against native Rust GPU UI options (`anomalyco/rune`, `Slint`, or a custom `wgpu` + `taffy` + `cosmic-text` + `accesskit` engine) across Windows idle memory (`< 70 MB` target / `< 90 MB` hard cap), modest-GPU compatibility, `pt-BR` IME dead keys, UIA accessibility, and `v0.1` delivery schedule.

## Consequences
* **Positive:** Target idle RAM of `< 90 MB` (4x–6x below Electron); active agents survive window closure; CLI and GUI share live session state; native IME/selection/accessibility work reliably out of the box; official Tauri v2 updater provides Ed25519 signature verification.
* **Negative:** Requires managing IPC protocol versioning (`PROTOCOL_VERSION`) and handling WebKitGTK quirks on Linux (such as `WEBKIT_DISABLE_DMABUF_RENDERER=1` on certain NVIDIA/Wayland setups).
* **Mitigation:** Include a version handshake on IPC connect and handle Linux WebKitGTK workarounds explicitly in the desktop launcher.

## Alternatives Considered
* **Electron:** Rejected due to high baseline RAM and renderer memory-leak exposure on 16 GB machines.
* **Iced (pure Rust GUI):** Rejected for `v0.1` due to lack of native Markdown text selection, manual Win32/Cocoa/Wayland window chrome FFI, and 4x–6x higher engineering effort to reach the required UI richness. Because all business logic lives in the Rust daemon, an alternative native frontend remains feasible later without rewriting the backend.
* **Single-process app (no daemon):** Rejected because closing the window would interrupt running agents and prevent the CLI and GUI from sharing live sessions.
