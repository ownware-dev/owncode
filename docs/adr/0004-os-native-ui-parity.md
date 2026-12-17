# ADR-0004: Equal First-Class OS-Native UI Parity (Phased Windows-First Rollout)

* **Date:** 2026-12-15
* **Status:** Accepted (Amended 2026-12-16 — Windows-first v0.1 rollout)

## Context
Many desktop AI coding tools prioritize macOS and ship degraded, unintegrated, or visually mismatched builds on Windows and Linux (for example, forcing macOS Liquid Glass translucency or left-aligned traffic lights onto Windows/Linux).

While OwnCode's long-term goal remains full first-class parity across **Windows**, **Linux**, and **macOS**, certifying three operating systems without physical test hardware risks shipping unverified builds or blocking initial delivery.

## Decision
1. Keep the architecture cleanly cross-platform across **Windows 10/11**, **Linux (Wayland/X11)**, and **macOS** (`owncode-core`, `owncode-protocol`, `owncode-storage`, and `[data-os="windows"|"macos"|"linux"]`), keeping Linux compilation green in CI.
2. **Phased Certification:**
   * **v0.1 (Certified Tier-1):** **Windows x64** (Windows 11 primary; Windows 10 within explicit tested build bounds) is the first officially certified target.
   * **Linux & macOS (Deferred / Experimental Preview):** Architecture-ready in code and design, but **not** advertised as certified and **not** release blockers for v0.1 until physical hardware is available for end-to-end verification.
3. Adapt window chrome, typography, shortcuts, and surface defaults per OS via `[data-os="windows"|"macos"|"linux"]`:
   * **Windows:** Verified native window frame (`decorations: true`) as the baseline, transitioning to a custom Win32 chrome (`DwmExtendFrameIntoClientArea`, `WM_NCHITTEST`, `DWMWCP_ROUND`, Snap Layouts, right-aligned Fluent 2 controls) with an explicit native-frame fallback toggle; Fluent 2-aligned typography (`Segoe UI Variable`), solid high-contrast minimalist surfaces by default, and optional Mica/Mica Alt on Windows 11.
   * **Linux (when promoted):** Respect system UI font, provide clean CSD (GNOME/Wayland), a toggle for native system server-side decorations (KDE/XFCE/Cinnamon), and a borderless mode for tiling WMs (Hyprland, Sway, i3, Niri).
   * **macOS (when promoted):** `titleBarStyle: "Overlay"` preserving native traffic lights, drop shadows, and fullscreen behavior, using `SF Pro`, `Cmd` shortcuts, and native Vibrancy/Liquid Glass strictly on the sidebar and titlebar (opaque main canvas + solid fallback toggle).
4. Keep all UI colors driven by semantic JSON/CSS tokens (`Monolith Editorial` experimental default, plus Dark, Light, System, OLED, Catppuccin, Nord) with configurable accent color (OKLCH), fonts, and conversation width. See [Design System](../design-system.md).

## Consequences
* **Positive:** Users feel at home on their OS without visual gimmicks; Windows users get a thoroughly tested v0.1 without blocking on unavailable macOS/Linux hardware.
* **Negative:** Requires testing three platform chrome configurations once all three targets reach certified status; Linux and macOS users wait for physical-hardware validation before stable support claims.

## Alternatives Considered
* **Uniform macOS-styled frameless shell across all OSes:** Rejected — directly violates OwnCode's core product philosophy.
