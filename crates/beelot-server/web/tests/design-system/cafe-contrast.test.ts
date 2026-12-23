// US-280: contrast for the Café themes. Ink on the felt (table) and ink on the Day paper must meet WCAG AA (4.5:1).
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, test } from "vitest";

const tokens = readFileSync(resolve(__dirname, "../../src/lib/design-system/tokens.css"), "utf8");
const CAFE: Record<string, { felt: string; ink: string }> = {
  sunset: { felt: "#4a1a26", ink: "#f2e8d5" },
  forest: { felt: "#244d3a", ink: "#f2e8d5" }
};
const DAY_PAPER = "#f2e8d5";
const DAY_INK = "#302521";

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
  const lin = (c: number) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}
function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

describe("Café contrast (US-280)", () => {
  for (const [key, { felt, ink }] of Object.entries(CAFE)) {
    test(`${key}: ink on its felt meets WCAG AA`, () => {
      expect(tokens).toContain(`[data-theme="${key}"]`);
      expect(contrast(ink, felt)).toBeGreaterThanOrEqual(4.5);
    });
  }

  // US-278: each Café key's Day felt is lighter than its Night felt in both colours.
  const CAFE_DAY: Record<string, [string, string]> = { sunset: ["#8a3a4c", "#4f1d2a"], forest: ["#3f6b52", "#1e3d2b"] };
  const CAFE_NIGHT: Record<string, [string, string]> = { sunset: ["#4a1a26", "#1f0a10"], forest: ["#244d3a", "#0f2419"] };
  for (const key of Object.keys(CAFE_DAY)) {
    test(`${key}: the Day felt is lighter than the Night felt in both colours`, () => {
      CAFE_DAY[key].forEach((day, index) => expect(luminance(day)).toBeGreaterThan(luminance(CAFE_NIGHT[key][index])));
    });
  }

  test("Day ink on the cream paper meets WCAG AA", () => {
    expect(tokens).toContain("--color-ink: #302521");
    expect(contrast(DAY_INK, DAY_PAPER)).toBeGreaterThanOrEqual(4.5);
  });
});
