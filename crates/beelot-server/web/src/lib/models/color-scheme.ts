// Light or dark (US-255): what the player chose, and what that means on this system.
import { KEYS, type Store } from "$lib/storage";

export const COLOR_SCHEMES = ["system", "light", "dark"] as const;
export type ColorScheme = (typeof COLOR_SCHEMES)[number];

export function readColorScheme(storage: Store): ColorScheme {
  const stored = storage.getItem(KEYS.colorScheme);
  return (COLOR_SCHEMES as readonly string[]).includes(stored ?? "") ? (stored as ColorScheme) : "system";
}

export const writeColorScheme = (storage: Store, scheme: ColorScheme): boolean => storage.setItem(KEYS.colorScheme, scheme) === true;

export function effectiveScheme(scheme: ColorScheme, systemDark: boolean): "light" | "dark" {
  if (scheme !== "system") return scheme;
  return systemDark ? "dark" : "light";
}
