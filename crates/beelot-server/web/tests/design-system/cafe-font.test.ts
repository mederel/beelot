// US-280: Fraunces is loaded only for Café, through a dynamic import, so it is never in the initial script.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, test, vi } from "vitest";

const src = resolve(__dirname, "../../src/lib");
const cafe = readFileSync(resolve(src, "design-system/cafe-font.ts"), "utf8");
const settings = readFileSync(resolve(src, "stores/settings.svelte.ts"), "utf8");

describe("Café font gate (US-280)", () => {
  test("the stylesheet is a dynamic import, not a static one", () => {
    expect(cafe).toContain('import("./cafe-font.css")');
    expect(settings).not.toMatch(/^import .*cafe-font\.css/m);
  });

  test("applySettings asks for it with the current theme", () => {
    expect(settings).toContain("void loadCafeFont(settings.theme)");
  });

  test("only Dusk and Grove count as Café", async () => {
    vi.resetModules();
    const { isCafeTheme, loadCafeFont } = await import("../../src/lib/design-system/cafe-font");
    expect(isCafeTheme("sunset")).toBe(true);
    expect(isCafeTheme("forest")).toBe(true);
    expect(isCafeTheme("midnight")).toBe(false);
    expect(isCafeTheme("comic")).toBe(false);
    expect(loadCafeFont("midnight")).toBeNull();
  });
});
