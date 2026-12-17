import { describe, expect, it } from "vitest";
import {
  LOCALE_STORAGE_KEY,
  loadLocalePreference,
  loadThemePreference,
  parseLocalePreference,
  parseThemePreference,
  resolveLocale,
  resolveTheme,
  type StorageLike,
  saveLocalePreference,
  saveThemePreference,
  THEME_STORAGE_KEY,
} from "../preferences";

function createMemoryStorage(initial: Record<string, string> = {}): StorageLike {
  const map = new Map<string, string>(Object.entries(initial));
  return {
    getItem(key) {
      return map.get(key) ?? null;
    },
    setItem(key, value) {
      map.set(key, value);
    },
  };
}

describe("theme preferences", () => {
  it("parses valid values and defaults unknown values to system", () => {
    expect(parseThemePreference("dark")).toBe("dark");
    expect(parseThemePreference("light")).toBe("light");
    expect(parseThemePreference("system")).toBe("system");
    expect(parseThemePreference("unexpected")).toBe("system");
    expect(parseThemePreference(null)).toBe("system");
  });

  it("resolves system theme from OS prefers-color-scheme", () => {
    expect(resolveTheme("system", true)).toBe("light");
    expect(resolveTheme("system", false)).toBe("dark");
    expect(resolveTheme("dark", true)).toBe("dark");
    expect(resolveTheme("light", false)).toBe("light");
  });

  it("persists and reloads theme preferences safely", () => {
    const storage = createMemoryStorage();
    expect(loadThemePreference(storage)).toBe("system");
    saveThemePreference("light", storage);
    expect(storage.getItem(THEME_STORAGE_KEY)).toBe("light");
    expect(loadThemePreference(storage)).toBe("light");
  });

  it("survives restricted storage errors", () => {
    const brokenStorage: StorageLike = {
      getItem() {
        throw new Error("denied");
      },
      setItem() {
        throw new Error("quota");
      },
    };
    expect(loadThemePreference(brokenStorage)).toBe("system");
    expect(() => saveThemePreference("dark", brokenStorage)).not.toThrow();
  });
});

describe("locale preferences", () => {
  it("parses stored locale strictly", () => {
    expect(parseLocalePreference("en")).toBe("en");
    expect(parseLocalePreference("pt-BR")).toBe("pt-BR");
    expect(parseLocalePreference("fr")).toBeNull();
    expect(parseLocalePreference(null)).toBeNull();
  });

  it("prefers persisted locale over navigator.language", () => {
    expect(resolveLocale("en", "pt-BR")).toBe("en");
    expect(resolveLocale("pt-BR", "en-US")).toBe("pt-BR");
    expect(resolveLocale(null, "pt-BR")).toBe("pt-BR");
    expect(resolveLocale(null, "es-ES")).toBe("en");
  });

  it("persists and loads locale safely", () => {
    const storage = createMemoryStorage();
    saveLocalePreference("pt-BR", storage);
    expect(storage.getItem(LOCALE_STORAGE_KEY)).toBe("pt-BR");
    expect(loadLocalePreference(storage, "en-US")).toBe("pt-BR");
  });
});
