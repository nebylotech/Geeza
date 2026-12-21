export function readBoolStorage(key: string, defaultValue = false): boolean {
  try {
    const val = localStorage.getItem(key);
    if (val === null) return defaultValue;
    return val === "1";
  } catch {
    return defaultValue;
  }
}

export function writeBoolStorage(key: string, val: boolean) {
  try {
    localStorage.setItem(key, val ? "1" : "0");
  } catch {}
}

export type ThemePreference = "system" | "dark" | "light";

export function readThemePreference(): ThemePreference {
  try {
    const val = localStorage.getItem("geeza_theme");
    if (val === "dark" || val === "light" || val === "system") return val;
  } catch {}
  return "system";
}

export function writeThemePreference(pref: ThemePreference) {
  try {
    localStorage.setItem("geeza_theme", pref);
  } catch {}
}

export function applyThemePreference(pref: ThemePreference) {
  const isLight =
    pref === "light" ||
    (pref === "system" &&
      typeof window !== "undefined" &&
      window.matchMedia?.("(prefers-color-scheme: light)").matches);
  const root = document.documentElement;
  root.classList.remove("dark", "light");
  root.classList.add(isLight ? "light" : "dark");
  root.style.colorScheme = isLight ? "light" : "dark";
}
