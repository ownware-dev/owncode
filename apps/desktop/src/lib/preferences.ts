import type { Locale } from "./i18n";

export const THEME_STORAGE_KEY = "owncode.theme";
export const LOCALE_STORAGE_KEY = "owncode.locale";

export type ThemePreference = "system" | "dark" | "light";
export type ResolvedTheme = "dark" | "light";

export interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

export function parseThemePreference(raw: string | null): ThemePreference {
  if (raw === "dark" || raw === "light" || raw === "system") {
    return raw;
  }
  return "system";
}

export function resolveTheme(pref: ThemePreference, prefersLight: boolean): ResolvedTheme {
  if (pref === "dark" || pref === "light") {
    return pref;
  }
  return prefersLight ? "light" : "dark";
}

export function loadThemePreference(storage?: StorageLike | null): ThemePreference {
  try {
    return parseThemePreference(storage?.getItem(THEME_STORAGE_KEY) ?? null);
  } catch {
    return "system";
  }
}

export function saveThemePreference(pref: ThemePreference, storage?: StorageLike | null): void {
  try {
    storage?.setItem(THEME_STORAGE_KEY, pref);
  } catch {
    // Ignore storage quota or private-browsing failures.
  }
}

export function parseLocalePreference(raw: string | null): Locale | null {
  if (raw === "en" || raw === "pt-BR") {
    return raw;
  }
  return null;
}

export function resolveLocale(stored: string | null, navigatorLanguage?: string): Locale {
  const parsed = parseLocalePreference(stored);
  if (parsed) {
    return parsed;
  }
  return (navigatorLanguage ?? "").toLowerCase().startsWith("pt") ? "pt-BR" : "en";
}

export function loadLocalePreference(
  storage?: StorageLike | null,
  navigatorLanguage?: string,
): Locale {
  try {
    const stored = storage?.getItem(LOCALE_STORAGE_KEY) ?? null;
    return resolveLocale(stored, navigatorLanguage);
  } catch {
    return resolveLocale(null, navigatorLanguage);
  }
}

export function saveLocalePreference(locale: Locale, storage?: StorageLike | null): void {
  try {
    storage?.setItem(LOCALE_STORAGE_KEY, locale);
  } catch {
    // Ignore storage quota or private-browsing failures.
  }
}
