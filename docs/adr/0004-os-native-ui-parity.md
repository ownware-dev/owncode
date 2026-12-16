# ADR-0004: Equal First-Class OS-Native UI Parity

* **Date:** 2026-12-15
* **Status:** Accepted

## Context
Many desktop AI coding tools prioritize macOS and ship degraded, unintegrated, or visually mismatched builds on Windows and Linux (for example, forcing macOS Liquid Glass translucency or left-aligned traffic lights onto Windows/Linux).

## Decision
1. Treat **Windows 10/11**, **Linux (Wayland/X11)**, and **macOS** as equal first-class targets in both design and CI.
2. Adapt window chrome, typography, shortcuts, and surface defaults per OS via `[data-os="windows"|"macos"|"linux"]`:
   * **Windows:** Fluent 2-aligned typography (`Segoe UI Variable`), right-aligned window controls, native Win11 rounded corners and Snap Layouts support (`WM_NCHITTEST`), solid high-contrast minimalist surfaces by default.
   * **Linux:** Respect system UI font, provide clean CSD (GNOME/Wayland) **and** a toggle for native system server-side decorations (KDE / tiling WMs like Hyprland and Sway).
   * **macOS:** `titleBarStyle: "Overlay"` preserving native traffic lights, drop shadows, and fullscreen behavior, using `SF Pro` and `Cmd` shortcuts.
3. Keep all UI colors driven by semantic JSON/CSS tokens (Dark, Light, System, OLED, Catppuccin, Nord) with configurable accent color, fonts, and conversation width.

## Consequences
* **Positive:** Users feel immediately at home on their chosen operating system without visual gimmicks or GPU translucency bugs.
* **Negative:** Requires testing three platform chrome configurations rather than one uniform frameless shell.

## Alternatives Considered
* **Uniform macOS-styled frameless shell across all OSes:** Rejected — directly violates OwnCode's core product philosophy.
