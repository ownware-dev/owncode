import { describe, expect, it } from "vitest";
import tokensCss from "../../styles/tokens.css?raw";

function expandHex(hex: string): string {
  const clean = hex.toLowerCase();
  if (clean.length === 4) {
    const [, r = "0", g = "0", b = "0"] = clean;
    return `#${r}${r}${g}${g}${b}${b}`;
  }
  return clean;
}

function parseThemeVars(css: string, theme: "dark" | "light"): Record<string, string> {
  const markerRegex = new RegExp(`\\[data-theme=["']?${theme}["']?\\]`);
  const match = markerRegex.exec(css);
  if (!match) {
    throw new Error(
      `Missing CSS block for [data-theme="${theme}"]; len=${css.length}; sample=${JSON.stringify(css.slice(0, 160))}`,
    );
  }
  const openBrace = css.indexOf("{", match.index);
  const closeBrace = css.indexOf("}", openBrace);
  const block = css.slice(openBrace + 1, closeBrace);
  const vars: Record<string, string> = {};
  for (const prop of block.matchAll(
    /(--[a-z0-9-]+)\s*:\s*(#[0-9a-fA-F]{6}|#[0-9a-fA-F]{3})\s*(?:;|(?=\}))/g,
  )) {
    const name = prop[1];
    const hex = prop[2];
    if (name && hex) {
      vars[name] = expandHex(hex);
    }
  }
  return vars;
}

function relativeLuminance(hex: string): number {
  const clean = hex.replace("#", "");
  const channels = [0, 2, 4].map((offset) => {
    const srgb = Number.parseInt(clean.slice(offset, offset + 2), 16) / 255;
    return srgb <= 0.04045 ? srgb / 12.92 : ((srgb + 0.055) / 1.055) ** 2.4;
  });
  const [r = 0, g = 0, b = 0] = channels;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrastRatio(fg: string | undefined, bg: string | undefined): number {
  if (!fg || !bg) {
    throw new Error(`Missing color token for contrast check: fg=${fg}, bg=${bg}`);
  }
  const l1 = relativeLuminance(fg);
  const l2 = relativeLuminance(bg);
  const lighter = Math.max(l1, l2);
  const darker = Math.min(l1, l2);
  return (lighter + 0.05) / (darker + 0.05);
}

describe("Monolith Editorial tokens WCAG contrast", () => {
  const dark = parseThemeVars(tokensCss, "dark");
  const light = parseThemeVars(tokensCss, "light");

  for (const [themeName, tokens] of [
    ["dark", dark],
    ["light", light],
  ] as const) {
    it(`meets WCAG 2.2 AA/AAA contrast ratios in ${themeName} mode`, () => {
      const surfaces = ["--bg-canvas", "--bg-sidebar", "--bg-surface"] as const;

      for (const surface of surfaces) {
        expect(
          contrastRatio(tokens["--text-primary"], tokens[surface]),
          `${themeName} --text-primary on ${surface}`,
        ).toBeGreaterThanOrEqual(7.0);

        expect(
          contrastRatio(tokens["--text-secondary"], tokens[surface]),
          `${themeName} --text-secondary on ${surface}`,
        ).toBeGreaterThanOrEqual(4.5);

        expect(
          contrastRatio(tokens["--text-muted"], tokens[surface]),
          `${themeName} --text-muted on ${surface}`,
        ).toBeGreaterThanOrEqual(4.5);

        expect(
          contrastRatio(tokens["--signature"], tokens[surface]),
          `${themeName} --signature on ${surface}`,
        ).toBeGreaterThanOrEqual(4.5);

        expect(
          contrastRatio(tokens["--status-success"], tokens[surface]),
          `${themeName} --status-success on ${surface}`,
        ).toBeGreaterThanOrEqual(4.5);

        expect(
          contrastRatio(tokens["--status-warning"], tokens[surface]),
          `${themeName} --status-warning on ${surface}`,
        ).toBeGreaterThanOrEqual(4.5);

        expect(
          contrastRatio(tokens["--status-danger"], tokens[surface]),
          `${themeName} --status-danger on ${surface}`,
        ).toBeGreaterThanOrEqual(4.5);
      }

      expect(
        contrastRatio(tokens["--accent-foreground"], tokens["--accent"]),
        `${themeName} --accent-foreground on --accent`,
      ).toBeGreaterThanOrEqual(7.0);
    });
  }

  it("includes color-scheme, focus-visible, and prefers-reduced-motion rules", () => {
    expect(tokensCss).toMatch(/color-scheme\s*:\s*dark/);
    expect(tokensCss).toMatch(/color-scheme\s*:\s*light/);
    expect(tokensCss).toContain(":focus-visible");
    expect(tokensCss).toMatch(/@media\s*\(\s*prefers-reduced-motion\s*:\s*reduce\s*\)/);
  });
});
