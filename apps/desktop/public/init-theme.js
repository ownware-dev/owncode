(() => {
  try {
    const root = document.documentElement;
    const savedTheme = window.localStorage.getItem("owncode.theme");
    const prefersLight =
      typeof window.matchMedia === "function" &&
      window.matchMedia("(prefers-color-scheme: light)").matches;
    const resolvedTheme =
      savedTheme === "dark" || savedTheme === "light"
        ? savedTheme
        : prefersLight
          ? "light"
          : "dark";
    root.dataset.theme = resolvedTheme;

    const ua = (navigator.userAgent || "").toLowerCase();
    root.dataset.os = ua.includes("win") ? "windows" : ua.includes("mac") ? "macos" : "linux";

    const savedLocale = window.localStorage.getItem("owncode.locale");
    const locale =
      savedLocale === "en" || savedLocale === "pt-BR"
        ? savedLocale
        : (navigator.language || "").toLowerCase().startsWith("pt")
          ? "pt-BR"
          : "en";
    root.lang = locale;
  } catch {
    // Fall back safely to CSS defaults if storage or DOM APIs are restricted.
  }
})();
