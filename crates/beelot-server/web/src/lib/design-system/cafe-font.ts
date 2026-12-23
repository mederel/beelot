// The Café look's font (US-280). The stylesheet is a dynamic import, so Fraunces is fetched only once Dusk or Grove is applied.
const CAFE_THEMES = ["sunset", "forest"];

let loading: Promise<unknown> | null = null;

/** Whether a theme key is one of the Café themes. */
export function isCafeTheme(theme: string): boolean {
  return CAFE_THEMES.includes(theme);
}

/** Loads Fraunces the first time a Café theme is applied; later calls reuse the same load. */
export function loadCafeFont(theme: string): Promise<unknown> | null {
  if (!isCafeTheme(theme)) return null;
  loading ??= import("./cafe-font.css");
  return loading;
}
