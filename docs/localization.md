# OwnCode 100% AI-Driven Localization & Internationalization Architecture

**Status:** Accepted Planning Specification (`v0.1` · Windows-first rollout; linked from [Master Plan Revision 7](owncode-master-plan.md#p04) and [Design System](design-system.md))

OwnCode delivers a full multilingual desktop and CLI interface using an **automated 100% AI-driven translation pipeline** backed by deterministic schema validation, a machine-readable glossary, and automated layout verification—avoiding manual translation bottlenecks while preventing unverified LLM mistakes from breaking runtime formatting or UI layouts.

---

## 1. Architecture & Single Canonical Source

1. **Canonical Source (`en.json`):** `apps/desktop/src/locales/en.json` is the single authoritative catalog. Developers never manually author translations across dozens of language files when adding features; every PR adding UI strings updates `en.json` only (until the automated pipeline runs).
2. **Incremental Hash-Based AI Pipeline:**
   * A build/release tool hashes each source entry (`sha256(key + source_text + context_note)`).
   * Only **new or modified keys** are sent to a direct official LLM API at low deterministic temperature (`<= 0.1`) with strict **Structured JSON Output**, reducing translation cost and churn by `> 90%` per release.
   * Each key in `en.json` (or companion metadata `locales/context.json`) can carry a brief UI context hint (e.g., `"max_chars": 18, "surface": "header_button"` or `"noun vs. verb"`) so the model distinguishes `"Stop"` (cancel button) from `"Stop"` (noun).
3. **Zero Idle Memory Footprint (Lazy Loading):**
   * Non-active locale JSON catalogs are **never** bundled eagerly into the initial React chunk.
   * Only `en` (fallback) and the active user locale load via dynamic `import()`, keeping unused languages at **0 MB** in WebView2 memory.

---

## 2. Phased Language Rollout

| Tier | Release Target | Locale Codes | Engineering Rationale |
| :--- | :--- | :--- | :--- |
| **Tier 1** | `v0.1` | `en`, `pt-BR`, `es`, `fr`, `de`, `ja`, `zh-CN`, `ko` | Covers primary global developer communities plus immediate stress coverage for European label expansion (`de`, `pt-BR`, `fr`) and CJK character metrics (`ja`, `zh-CN`, `ko`). |
| **Tier 2** | `v0.2+` | `zh-TW`, `it`, `pl`, `tr`, `uk`, `ru`, `hi`, `id` | Expands coverage after core workflows stabilize, using identical automated CI gates. |
| **RTL Gate** | Future (`v0.3+`) | `ar`, `he` | Enabled strictly after migrating directional utilities (`ml-`, `mr-`, `border-l`) to CSS logical properties (`ms-`, `me-`, `border-s`) and adding automated RTL Headless Chrome overflow checks. |

---

## 3. Domain Glossary & Do-Not-Translate (DNT) Contract

Every AI translation request injects `locales/glossary.json` into the system prompt and validates compliance post-generation:

* **Strict Do-Not-Translate (DNT) Identifiers:** `OwnCode`, `Ownware`, `Git`, `Worktree`, `Diff`, `Commit`, `Pull Request`, `Daemon`, `MCP`, `CLI`, `SQLite`, `API key`, `OAuth`, `WebView2`, `Ctrl`, `Alt`, `Shift`, `Cmd`, `Enter`, `Esc`.
* **Canonical Term Mapping:** Technical terms with established target equivalents (e.g., `"branch"`, `"staging"`, `"checkpoint"`, `"sandbox"`) map consistently per language across all screens, menus, and error dialogs—eliminating inconsistent terminology across releases.

---

## 4. Six Mandatory Automated CI Quality Gates

Because translations are 100% AI-generated, **no generated locale file can merge without passing all six programmatic gates**:

1. **Gate 1 · Exact Recursive Key Parity:** Every target locale contains the exact same recursive key tree as `en.json` (zero missing keys, zero orphaned keys).
2. **Gate 2 · Placeholder & ICU Plural Integrity:** Every `{variable}`, `{count, plural, ...}`, and numbered token in `en.json` must match byte-for-byte in variable name and syntax across every generated locale—eliminating runtime interpolation crashes.
3. **Gate 3 · Length Expansion & UI Fit Budget:** Chrome-constrained keys (`header`, `sidebar`, `button`, `tab`) fail CI if their translated character width exceeds the per-slot budget (`<= 1.45x` `en.json` length by default, tightened for narrow labels), verified visually in Headless Chrome across `en`, `pt-BR`, `de` (worst-case European expansion), and `ja` (CJK) at `500 px` and `330 px` viewports.
4. **Gate 4 · Hygiene & Injection Safety:** Rejects empty strings, untranslated placeholder markers (`TODO`, `TBD`), hardcoded semver literals (`/\bv?\d+\.\d+\.\d+\b/`), raw HTML tags (`<script`, `<a `, `onclick=`), and accidental credential prefixes (`sk-`, `ghp_`, `AIza`).
5. **Gate 5 · Locale-Aware Number & Date Formatting:** Token counts, latency, USD budgets, and timestamps use native `Intl.NumberFormat` and `Intl.DateTimeFormat` paired with `.tabular-nums`, never string-concatenated English formatting.
6. **Gate 6 · Incremental Hash Lock & Community Override Protection:** A companion lock manifest (`locales/.lock.json`) records the source hash of each translated entry and supports `"locked": true` flags. If a native speaker submits a community correction PR for an idiom, future AI translation runs **preserve the human-locked string** unless the underlying `en.json` source text changes.

---

## 5. Locale Resolution, Pre-Paint Detection & Accessibility

* **Resolution Chain:**
  1. Explicit persisted user preference (`owncode.locale` in local settings / pre-paint storage)
  2. Exact OS/browser locale match (e.g., `pt-BR`, `zh-CN`)
  3. Primary language prefix fallback (`pt` -> `pt-BR`, `es-419` -> `es`, `zh-Hans` -> `zh-CN`)
  4. Canonical fallback (`en`)
* **Pre-Paint Application:** Apply resolved `<html lang="...">` before React's first paint via `init-theme.js` to ensure screen readers announce the correct language immediately and CJK font fallback selects cleanly.
* **Accessibility Parity:** Every language switcher control must expose both the visible locale code/name and its localized accessible name (`WCAG 2.2 Label-in-Name`), e.g. `aria-label="pt-BR — Idioma"`.
