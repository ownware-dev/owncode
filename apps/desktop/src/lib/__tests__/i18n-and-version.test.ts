import { describe, expect, it } from "vitest";
import cargoTomlRaw from "../../../../../Cargo.toml?raw";
import desktopPkg from "../../../package.json";
import tauriConf from "../../../src-tauri/tauri.conf.json";
import en from "../../locales/en.json";
import ptBr from "../../locales/pt-BR.json";

function collectLeafEntries(obj: Record<string, unknown>, prefix = ""): Array<[string, string]> {
  const entries: Array<[string, string]> = [];
  for (const [key, value] of Object.entries(obj)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (typeof value === "object" && value !== null && !Array.isArray(value)) {
      entries.push(...collectLeafEntries(value as Record<string, unknown>, path));
    } else {
      entries.push([path, String(value)]);
    }
  }
  return entries.sort(([a], [b]) => a.localeCompare(b));
}

function extractWorkspaceVersion(toml: string): string {
  const sectionMatch = toml.match(/\[workspace\.package\]([\s\S]*?)(?:\n\[|$)/);
  const section = sectionMatch?.[1] ?? "";
  const versionMatch = section.match(/^\s*version\s*=\s*"([^"]+)"/m);
  return versionMatch?.[1] ?? "";
}

describe("i18n catalogs", () => {
  it("keeps exact key parity between en and pt-BR", () => {
    const enKeys = collectLeafEntries(en).map(([k]) => k);
    const ptKeys = collectLeafEntries(ptBr).map(([k]) => k);
    expect(ptKeys).toEqual(enKeys);
  });

  it("contains no empty strings or hardcoded semver strings", () => {
    const semverPattern = /\bv?\d+\.\d+\.\d+\b/;
    for (const [key, value] of [...collectLeafEntries(en), ...collectLeafEntries(ptBr)]) {
      expect(value.trim().length, `empty translation for ${key}`).toBeGreaterThan(0);
      expect(semverPattern.test(value), `hardcoded version in ${key}: ${value}`).toBe(false);
    }
  });
});

describe("single version source of truth", () => {
  it("matches Cargo workspace version across desktop package.json, tauri.conf.json, and define", () => {
    const workspaceVersion = extractWorkspaceVersion(cargoTomlRaw);
    expect(workspaceVersion).toMatch(/^\d+\.\d+\.\d+/);
    expect(desktopPkg.version).toBe(workspaceVersion);
    expect(tauriConf.version).toBe(workspaceVersion);
    expect(__APP_VERSION__).toBe(workspaceVersion);
  });
});
