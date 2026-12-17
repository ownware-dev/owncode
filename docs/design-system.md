# OwnCode Design System

**Status:** Experimental Baseline (`v0.1` · Windows-first rollout per [ADR-0004](adr/0004-os-native-ui-parity.md))

## 1. Design Philosophy: *Calm Precision*

OwnCode is engineered as a high-clarity desktop instrument rather than a noisy AI chat wrapper:

* **Progressive Disclosure (Hick-Hyman Law):** Keep only primary actions visible in the main chrome; move secondary actions to hover/context menus and expose everything via the Command Palette (`Ctrl/Cmd+K`).
* **Ergonomic Targets (Fitts's Law):** Desktop interactive controls enforce a minimum **32x32 px** hit target (`min-h-8 min-w-8`), with critical controls anchored cleanly at edges.
* **Tonal Hierarchy (Gestalt & Cognitive Load):** Separate layout regions using **three subtle tonal surface tiers** (`Canvas` -> `Sidebar` -> `Elevated Surface`) on a **4 px / 8 px** spacing grid instead of heavy boxes or drop shadows.
* **Anti-Halation Dark Surfaces:** Avoid pure `#000000` canvas defaults, which increase halation/blurring for astigmatic readers during long sessions. Provide `OLED Pure Black` strictly as an opt-in theme later.
* **Accessibility Floor:** Enforce WCAG 2.2 AA contrast (`>= 7.0:1` primary text, `>= 4.5:1` secondary/muted text and semantic status, `>= 3.0:1` UI borders/indicators), `prefers-reduced-motion: reduce`, visible `:focus-visible` outlines, and `tabular-nums` on live counters.

---

## 2. Experimental Color Palette: *Monolith Editorial*

> **Note:** *Monolith Editorial* is the experimental default palette for early `v0.1` development. Brand logos (**OWNWARE** and **OwnCode**) are intentionally deferred until post-`v0.1` polish. Additional themes (`OLED`, `Catppuccin`, `Nord`) and OKLCH custom accents follow after the core foundation stabilizes.

Avoid generic blue/purple "AI magic" gradients. Reasoning/thinking blocks and tool calls use **neutral typographic structure** with subtle borders, reserving color strictly for status and surgical brand highlights.

| Semantic Token | Dark (`[data-theme="dark"]`) | Light (`[data-theme="light"]`) | Role |
| :--- | :--- | :--- | :--- |
| `--bg-canvas` | `#101010` | `#F5F4F0` | Primary conversation and reading canvas |
| `--bg-sidebar` | `#161616` | `#EAE8E2` | Sidebar and integrated titlebar |
| `--bg-surface` | `#1E1E1E` | `#FFFFFF` | Cards, composer, tool/code headers |
| `--bg-surface-hover` | `#262626` | `#E2DFD7` | Hover and subtle selection state |
| `--border-subtle` | `#2B2B2B` | `#D8D5CC` | 1 px structural dividers |
| `--border-strong` | `#3D3D3D` | `#B8B4A9` | High-emphasis control borders |
| `--text-primary` | `#F5F5F3` | `#101010` | Body prose and primary labels (`> 14:1`) |
| `--text-secondary` | `#A8A8A4` | `#4A4843` | Secondary descriptions (`> 6.5:1`) |
| `--text-muted` | `#8E8E8A` | `#5C5952` | Metadata, timestamps, placeholders (`> 5.0:1`) |
| `--accent` | `#F5F5F3` | `#101010` | Primary action fill |
| `--accent-hover` | `#E2E2DE` | `#262626` | Primary action hover |
| `--accent-foreground` | `#101010` | `#FFFFFF` | Primary action text (`> 14:1`) |
| `--signature` | `#F05252` | `#B91C1C` | Surgical crimson status/recording/brand dot (`> 4.7:1`) |
| `--status-success` | `#22C55E` | `#166534` | Passing checks, diff additions, online daemon (`> 5.8:1`) |
| `--status-warning` | `#F59E0B` | `#8A4B00` | Pending approval, attention (`> 5.5:1`) |
| `--status-danger` | `#F05252` | `#B91C1C` | Errors, diff deletions, destructive actions (`> 4.7:1`) |

---

## 3. Geometry & Typography

* **Architectural Corners:** Firm radii (`--radius-sm: 4px`, `--radius-md: 6px`) across inputs, cards, and buttons—no soft SaaS pill bloat.
* **Desktop Density:**
  * Balanced default: `13px` UI/sidebar labels, `14px` (`1.55` line-height) agent prose, `13px` (`1.4` line-height) code/diffs.
  * **Readable Measure:** Cap agent prose at `72ch` while letting code blocks and diffs expand to full column width.
  * Planned optional **Compact** density setting (`12px` UI / `13px` chat).
* **Zero-Bundle OS Fonts:**
  * **Windows:** `"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif` + `"Cascadia Code", "JetBrains Mono", Consolas, monospace`
  * **macOS:** `-apple-system, BlinkMacSystemFont, "SF Pro Text", sans-serif` + `"SF Mono", "JetBrains Mono", Menlo, monospace`
  * **Linux:** `"Adwaita Sans", "Inter", "Cantarell", system-ui, sans-serif` + `"JetBrains Mono", "Adwaita Mono", ui-monospace, monospace`
* **Numeric Stability:** Apply `font-variant-numeric: tabular-nums` on token counts, latency timers, cost figures, and diff line numbers.

---

## 4. Platform Window Chrome (Phased Rollout)

* **Windows 10/11 (v0.1 Certified Target):**
  * Baseline uses verified native window frames (`decorations: true`, `minWidth: 500`, `minHeight: 540`) until the custom Win32 chrome PR (`DwmExtendFrameIntoClientArea` + `WM_NCHITTEST` + `DWMWCP_ROUND` + Win11 Snap Layouts) is verified across DPI scales, with an explicit fallback toggle to native decorations.
  * Solid high-contrast surfaces by default; optional Mica/Mica Alt on Windows 11.
* **macOS (Deferred until physical test hardware):**
  * `titleBarStyle: "Overlay"` preserving native traffic lights, shadows, and fullscreen/Spaces; native Vibrancy / Liquid Glass strictly on the sidebar and titlebar (opaque main canvas + solid toggle + automatic `Reduce Transparency` support).
* **Linux (Deferred until physical test hardware):**
  * Auto-detected 3-profile behavior via `XDG_CURRENT_DESKTOP` with manual override: GNOME clean CSD, KDE/XFCE/Cinnamon CSD or native SSD, and borderless mode for tiling WMs (Hyprland, Sway, i3, Niri).

---

## 5. Spatial Architecture & Core UX Flows

* **3-Column On-Demand Shell:**
  1. **Unified Titlebar:** Tab-free chrome with workspace/branch indicator, centered `Ctrl/Cmd+K` trigger, daemon health, and OS window controls.
  2. **Tower-of-Control Sidebar:** Collapsible (`Ctrl/Cmd+B`, auto-collapsed below `760px`), showing active parallel sessions with live status badges (running, awaiting approval, done, error).
  3. **Main Stage + Collapsible Right Panel:** Conversation thread + fixed bottom Composer (`Manual` / `Auto-Edit` / `Full-Auto` selector) + lazy-loaded right Diff/Terminal drawer (**0 MB** RAM when closed).
* **Responsive Targets:** `>= 1180px` (3 panes), `760–1179px` (1 sidebar + stage), `500–759px` (single column, compact header), `330–499px` (snapped stress test without horizontal overflow).
* **Git Sessions & Checkpoints:** Sessions start flexibly on the active folder/branch with 1-click Git Worktree isolation (`0.3`). Each turn records an invisible checkpoint (`refs/owncode/checkpoints/*`) surfaced as a clickable turn pill (`N files · #sha`) opening the diff and offering 1-click revert.
* **Human Approval:** Read-only tool calls collapse into a compact single line; file writes and shell commands render inline approval cards (`Enter` approve / `Esc` deny).
* **Voice Input (`0.4`):** Discrete Composer microphone trigger + slim waveform HUD visible **only** while recording, transcribing into the input for review before send (with opt-in auto-send toggle).
* **Zero-Friction Onboarding:** Auto-detect supported CLIs on `PATH` or accept a direct API key in one clean card alongside recent projects and a pre-focused Composer (never force a multi-step wizard or account wall).

---

## 6. Frontend Accessibility & Performance Invariants

1. **Pre-Paint Initialization:** Apply persisted theme (`system` | `dark` | `light`), OS tag, and locale before React mounts via a CSP-compliant local script (`public/init-theme.js`)—never hardcode `data-theme="dark"` blindly on `<html>` or use inline `<script>` tags blocked by `default-src 'self'`.
2. **No Theme-Switch Contrast Interpolation:** Never put `transition-colors` on theme-reactive buttons/surfaces; theme switches must apply foreground and background tokens atomically.
3. **Selective Text Protection:** Apply `select-none` strictly to chrome (`<header>`, `<aside>`), never to `<main>` conversation or code content.
4. **WCAG 2.2 Label-in-Name:** Any `aria-label` on a button with visible text (such as the language switcher) must include the exact visible string.
5. **Memory Discipline:** Batch streaming text deltas with `requestAnimationFrame`, virtualize long threads/diffs, and strictly lazy-load optional viewers (`xterm.js`, full syntax highlighters) to stay under the `< 90 MB` idle budget.
