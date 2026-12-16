export type PlatformOs = "windows" | "macos" | "linux";

export function detectPlatformOs(): PlatformOs {
  const ua = navigator.userAgent.toLowerCase();
  if (ua.includes("win")) {
    return "windows";
  }
  if (ua.includes("mac")) {
    return "macos";
  }
  return "linux";
}
