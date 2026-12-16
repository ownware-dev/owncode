---
trigger: model_decision
description: Apply when creating or editing files under apps/desktop/src, Tailwind styles, i18n locales, Biome config, or Vite/TypeScript configs.
---

# React / TypeScript Frontend Guidelines

* Use React 19, strict TypeScript (`noUncheckedIndexedAccess`), Tailwind CSS v4, and Biome (never add ESLint or Prettier).
* Organize code under `src/app/`, `src/features/<feature>/`, `src/components/ui/`, `src/lib/`, `src/stores/`, and `src/locales/`.
* Use semantic CSS variables from `src/styles/tokens.css` (never hardcode hex colors inside feature components).
* Respect `[data-os="windows"|"macos"|"linux"]` so each platform renders its own native visual language and window controls.
* Never hardcode user-facing copy; add keys to `src/locales/en.json` (canonical) and keep `src/locales/pt-BR.json` in sync.
* Batch high-frequency streaming text deltas with `requestAnimationFrame` and virtualize long timelines/diffs to stay under 16.6 ms/frame (60 FPS) and `< 90 MB` idle RSS.
* Lazy-load heavy optional surfaces (such as the embedded terminal `xterm.js` and code viewer bundles) so they consume 0 MB when closed.
