import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import indexHtml from "../../../index.html?raw";
import { App } from "../../app/App";

const originalNavigator = Object.getOwnPropertyDescriptor(globalThis, "navigator");

beforeEach(() => {
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: {
      userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64)",
      language: "en-US",
    },
  });
});

afterEach(() => {
  if (originalNavigator) {
    Object.defineProperty(globalThis, "navigator", originalNavigator);
  }
});

describe("App shell accessibility and layout invariants", () => {
  it("renders accessible controls, selectable main content, and no theme transition flicker", () => {
    const html = renderToStaticMarkup(<App />);

    // Root container must not block text selection inside <main>.
    expect(html).not.toMatch(/^<div[^>]*select-none/);
    expect(html).toMatch(/<header[^>]*select-none/);

    // Prevent transient contrast collapse when switching themes.
    expect(html).not.toContain("transition-colors");

    // WCAG 2.2 Label-in-Name: language button aria-label includes visible "en".
    expect(html).toMatch(/aria-label="en — Language"[^>]*>.*?<span>en<\/span>/);

    // Sidebar toggle and semantic <button> navigation items.
    expect(html).toContain('aria-controls="app-sidebar"');
    expect(html).toMatch(/<aside[^>]*id="app-sidebar"[^>]*>.*?<button/);

    // Version comes from build/workspace metadata rather than hardcoded locale text.
    expect(html).toContain(`v${__APP_VERSION__}`);
  });

  it("loads CSP-safe pre-paint theme script without hardcoded dark attribute", () => {
    expect(indexHtml).toContain('<script src="/init-theme.js"></script>');
    expect(indexHtml).not.toContain('data-theme="dark"');
  });
});
