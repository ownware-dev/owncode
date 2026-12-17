import { invoke } from "@tauri-apps/api/core";
import { Clock, FolderOpen, Globe, Moon, PanelLeft, Plus, Settings, Sun } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { getMessages, type Locale } from "../lib/i18n";
import { detectPlatformOs } from "../lib/platform";
import {
  loadLocalePreference,
  loadThemePreference,
  type ResolvedTheme,
  resolveTheme,
  saveLocalePreference,
  saveThemePreference,
  type ThemePreference,
} from "../lib/preferences";
import { Sample } from "./Sample";

type NavSection = "newSession" | "projects" | "automations" | "settings";

function getBrowserStorage(): Storage | null {
  try {
    return typeof window !== "undefined" ? window.localStorage : null;
  } catch {
    return null;
  }
}

function getSystemPrefersLight(): boolean {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return false;
  }
  return window.matchMedia("(prefers-color-scheme: light)").matches;
}

function getInitialSidebarOpen(): boolean {
  if (typeof window === "undefined") {
    return true;
  }
  return window.innerWidth >= 760;
}

export function App() {
  const [themePreference, setThemePreference] = useState<ThemePreference>(() =>
    loadThemePreference(getBrowserStorage()),
  );
  const [systemPrefersLight, setSystemPrefersLight] = useState<boolean>(() =>
    getSystemPrefersLight(),
  );
  const [locale, setLocale] = useState<Locale>(() =>
    loadLocalePreference(
      getBrowserStorage(),
      typeof navigator !== "undefined" ? navigator.language : "en",
    ),
  );
  const [os] = useState(() => detectPlatformOs());
  const [appVersion, setAppVersion] = useState<string>(() =>
    typeof __APP_VERSION__ !== "undefined" ? __APP_VERSION__ : "0.1.0",
  );
  const [sidebarOpen, setSidebarOpen] = useState<boolean>(() => getInitialSidebarOpen());
  const [activeNav, setActiveNav] = useState<NavSection>("newSession");
  const [sampleOpen, setSampleOpen] = useState(false);
  const sampleButton = useRef<HTMLButtonElement>(null);
  function closeSample() {
    setSampleOpen(false);
    requestAnimationFrame(() => sampleButton.current?.focus());
  }

  const resolvedTheme: ResolvedTheme = resolveTheme(themePreference, systemPrefersLight);
  const t = getMessages(locale);

  useEffect(() => {
    if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
      return;
    }
    const media = window.matchMedia("(prefers-color-scheme: light)");
    setSystemPrefersLight(media.matches);
    const onChange = (event: MediaQueryListEvent) => {
      setSystemPrefersLight(event.matches);
    };
    media.addEventListener("change", onChange);
    return () => media.removeEventListener("change", onChange);
  }, []);

  useEffect(() => {
    if (typeof window === "undefined") {
      return;
    }
    const onResize = () => {
      if (window.innerWidth < 760) {
        setSidebarOpen(false);
      }
    };
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  useEffect(() => {
    if (typeof window === "undefined" || !("__TAURI_INTERNALS__" in window)) {
      return;
    }
    let cancelled = false;
    invoke<string>("app_version")
      .then((ver) => {
        if (!cancelled && ver) {
          setAppVersion(ver);
        }
      })
      .catch(() => {
        // Keep build-time package version if native command is unavailable.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = resolvedTheme;
    document.documentElement.dataset.os = os;
    document.documentElement.lang = locale;
  }, [resolvedTheme, os, locale]);

  const handleToggleTheme = () => {
    const next: ResolvedTheme = resolvedTheme === "dark" ? "light" : "dark";
    setThemePreference(next);
    saveThemePreference(next, getBrowserStorage());
  };

  const handleToggleLocale = () => {
    const next: Locale = locale === "en" ? "pt-BR" : "en";
    setLocale(next);
    saveLocalePreference(next, getBrowserStorage());
  };

  const navItems: ReadonlyArray<{
    id: NavSection;
    label: string;
    icon: typeof Plus;
    enabled: boolean;
  }> = [
    { id: "newSession", label: t.nav.newSession, icon: Plus, enabled: true },
    { id: "projects", label: t.nav.projects, icon: FolderOpen, enabled: false },
    { id: "automations", label: t.nav.automations, icon: Clock, enabled: false },
    { id: "settings", label: t.nav.settings, icon: Settings, enabled: false },
  ];

  return (
    <div className="flex h-full w-full min-w-0 flex-col">
      <header
        data-tauri-drag-region=""
        className="flex h-10 shrink-0 select-none items-center justify-between gap-2 border-b px-2.5 text-xs"
        style={{
          backgroundColor: "var(--bg-sidebar)",
          borderColor: "var(--border-subtle)",
          color: "var(--text-muted)",
        }}
      >
        <div
          className={os === "macos" ? "flex items-center gap-2 pl-16" : "flex items-center gap-2"}
        >
          <button
            type="button"
            onClick={() => setSidebarOpen((prev) => !prev)}
            aria-expanded={sidebarOpen}
            aria-controls="app-sidebar"
            aria-label={t.controls.toggleSidebar}
            className="inline-flex min-h-8 min-w-8 cursor-pointer items-center justify-center rounded-[var(--radius-sm)] border"
            style={{
              backgroundColor: "var(--bg-surface)",
              borderColor: "var(--border-subtle)",
              color: "var(--text-primary)",
            }}
          >
            <PanelLeft className="h-3.5 w-3.5" />
          </button>
          <span className="truncate font-semibold" style={{ color: "var(--text-primary)" }}>
            {t.app.name}
          </span>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            onClick={handleToggleLocale}
            className="inline-flex min-h-8 cursor-pointer items-center gap-1.5 rounded-[var(--radius-sm)] border px-2.5 text-xs font-medium"
            style={{
              backgroundColor: "var(--bg-surface)",
              borderColor: "var(--border-subtle)",
              color: "var(--text-primary)",
            }}
            aria-label={`${locale} — ${t.controls.toggleLanguage}`}
          >
            <Globe className="h-3.5 w-3.5" />
            <span>{locale}</span>
          </button>
          <button
            type="button"
            onClick={handleToggleTheme}
            className="inline-flex min-h-8 min-w-8 cursor-pointer items-center justify-center rounded-[var(--radius-sm)] border"
            style={{
              backgroundColor: "var(--bg-surface)",
              borderColor: "var(--border-subtle)",
              color: "var(--text-primary)",
            }}
            aria-label={resolvedTheme === "dark" ? t.controls.themeDark : t.controls.themeLight}
          >
            {resolvedTheme === "dark" ? (
              <Sun className="h-3.5 w-3.5" />
            ) : (
              <Moon className="h-3.5 w-3.5" />
            )}
          </button>
        </div>
      </header>

      <div className="flex min-h-0 min-w-0 flex-1">
        {sidebarOpen && (
          <aside
            id="app-sidebar"
            aria-label={t.app.name}
            className="flex w-56 shrink-0 select-none flex-col gap-1 border-r p-2.5 text-[13px]"
            style={{
              backgroundColor: "var(--bg-sidebar)",
              borderColor: "var(--border-subtle)",
              color: "var(--text-secondary)",
            }}
          >
            {navItems.map((item) => {
              const Icon = item.icon;
              const isActive = activeNav === item.id;
              const isSettings = item.id === "settings";
              return (
                <button
                  key={item.id}
                  type="button"
                  disabled={!item.enabled}
                  aria-current={isActive ? "page" : undefined}
                  onClick={() => {
                    if (item.enabled) {
                      setActiveNav(item.id);
                      if (sampleOpen) closeSample();
                    }
                  }}
                  className={
                    isSettings
                      ? "mt-auto flex min-h-8 w-full items-center justify-between gap-2 rounded-[var(--radius-sm)] px-2.5 text-left"
                      : "flex min-h-8 w-full items-center justify-between gap-2 rounded-[var(--radius-sm)] px-2.5 text-left"
                  }
                  style={{
                    backgroundColor: isActive ? "var(--bg-surface)" : "transparent",
                    color: isActive ? "var(--text-primary)" : "var(--text-muted)",
                    cursor: item.enabled ? "pointer" : "not-allowed",
                  }}
                >
                  <span className="flex min-w-0 items-center gap-2">
                    <Icon className="h-4 w-4 shrink-0" />
                    <span className="truncate">{item.label}</span>
                  </span>
                  {!item.enabled && (
                    <span className="shrink-0 font-mono text-[11px] opacity-80">
                      {t.nav.planned}
                    </span>
                  )}
                </button>
              );
            })}
          </aside>
        )}

        {sampleOpen ? (
          <Sample t={t.sample} close={closeSample} />
        ) : (
          <main className="flex min-w-0 flex-1 flex-col items-center justify-center-safe overflow-auto p-6 text-center sm:p-8">
            <div
              className="mb-3 inline-flex max-w-full flex-wrap items-center justify-center gap-2 rounded-[var(--radius-sm)] border px-3 py-1 text-xs font-medium"
              style={{
                backgroundColor: "var(--bg-surface)",
                borderColor: "var(--border-subtle)",
                color: "var(--text-secondary)",
              }}
            >
              <span
                className="inline-block h-2 w-2 shrink-0 rounded-full"
                style={{ backgroundColor: "var(--signature)" }}
                aria-hidden="true"
              />
              <span className="font-mono tabular-nums">v{appVersion}</span>
              <span>
                · {t.app.status} · {os}
              </span>
            </div>
            <h1 className="text-2xl font-semibold tracking-tight">{t.app.name}</h1>
            <p
              className="mt-2 max-w-[60ch] text-sm leading-[1.55]"
              style={{ color: "var(--text-secondary)" }}
            >
              {t.app.tagline} {t.app.subtitle}
            </p>
            <button
              type="button"
              ref={sampleButton}
              onClick={() => setSampleOpen(true)}
              className="mt-6 min-h-9 cursor-pointer rounded-[var(--radius-md)] border px-4 py-2 text-[13px] font-semibold"
              style={{
                backgroundColor: "var(--accent)",
                borderColor: "var(--border-strong)",
                color: "var(--accent-foreground)",
              }}
            >
              {t.sample.open}
            </button>
            <button
              type="button"
              disabled
              className="mt-3 cursor-not-allowed text-sm text-[var(--text-secondary)]"
            >
              {t.controls.openProject}
            </button>
          </main>
        )}
      </div>
    </div>
  );
}
