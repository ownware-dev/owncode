import { Clock, FolderOpen, Globe, Moon, Plus, Settings, Sun } from "lucide-react";
import { useEffect, useState } from "react";
import { detectInitialLocale, getMessages, type Locale } from "../lib/i18n";
import { detectPlatformOs } from "../lib/platform";

type Theme = "dark" | "light";

export function App() {
  const [theme, setTheme] = useState<Theme>("dark");
  const [locale, setLocale] = useState<Locale>(() => detectInitialLocale());
  const [os] = useState(() => detectPlatformOs());
  const t = getMessages(locale);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    document.documentElement.dataset.os = os;
    document.documentElement.lang = locale;
  }, [theme, os, locale]);

  return (
    <div className="flex h-full w-full flex-col select-none">
      <header
        data-tauri-drag-region=""
        className="flex h-10 shrink-0 items-center justify-between border-b px-3 text-xs"
        style={{
          backgroundColor: "var(--bg-sidebar)",
          borderColor: "var(--border-subtle)",
          color: "var(--text-muted)",
        }}
      >
        <div
          className={os === "macos" ? "pl-16 font-medium" : "font-medium"}
          style={{ color: "var(--text-primary)" }}
        >
          {t.app.name}
        </div>
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => setLocale((prev) => (prev === "en" ? "pt-BR" : "en"))}
            className="flex items-center gap-1 rounded px-2 py-1 text-xs transition-colors hover:opacity-80"
            style={{ backgroundColor: "var(--bg-surface)", color: "var(--text-primary)" }}
            aria-label={t.controls.toggleLanguage}
          >
            <Globe className="h-3.5 w-3.5" />
            {locale}
          </button>
          <button
            type="button"
            onClick={() => setTheme((prev) => (prev === "dark" ? "light" : "dark"))}
            className="rounded p-1.5 transition-colors hover:opacity-80"
            style={{ backgroundColor: "var(--bg-surface)", color: "var(--text-primary)" }}
            aria-label={t.controls.toggleTheme}
          >
            {theme === "dark" ? <Sun className="h-3.5 w-3.5" /> : <Moon className="h-3.5 w-3.5" />}
          </button>
        </div>
      </header>

      <div className="flex min-h-0 flex-1">
        <aside
          className="flex w-56 shrink-0 flex-col gap-1 border-r p-2.5 text-sm"
          style={{
            backgroundColor: "var(--bg-sidebar)",
            borderColor: "var(--border-subtle)",
            color: "var(--text-muted)",
          }}
        >
          <div
            className="flex items-center gap-2 rounded px-2.5 py-1.5"
            style={{ backgroundColor: "var(--bg-surface)", color: "var(--text-primary)" }}
          >
            <Plus className="h-4 w-4" />
            <span>{t.nav.newSession}</span>
          </div>
          <div className="flex items-center gap-2 rounded px-2.5 py-1.5">
            <FolderOpen className="h-4 w-4" />
            <span>{t.nav.projects}</span>
          </div>
          <div className="flex items-center gap-2 rounded px-2.5 py-1.5">
            <Clock className="h-4 w-4" />
            <span>{t.nav.automations}</span>
          </div>
          <div className="mt-auto flex items-center gap-2 rounded px-2.5 py-1.5">
            <Settings className="h-4 w-4" />
            <span>{t.nav.settings}</span>
          </div>
        </aside>

        <main className="flex flex-1 flex-col items-center justify-center p-8 text-center">
          <span
            className="mb-3 rounded-full border px-3 py-1 text-xs font-medium"
            style={{
              backgroundColor: "var(--bg-surface)",
              borderColor: "var(--border-subtle)",
              color: "var(--text-muted)",
            }}
          >
            {t.app.status} · {os}
          </span>
          <h1 className="text-2xl font-semibold tracking-tight">{t.app.name}</h1>
          <p className="mt-2 max-w-md text-sm" style={{ color: "var(--text-muted)" }}>
            {t.app.tagline} {t.app.subtitle}
          </p>
          <button
            type="button"
            disabled
            className="mt-6 rounded-md px-4 py-2 text-sm font-medium opacity-70"
            style={{
              backgroundColor: "var(--accent)",
              color: "var(--accent-foreground)",
            }}
          >
            {t.controls.openProject}
          </button>
        </main>
      </div>
    </div>
  );
}
