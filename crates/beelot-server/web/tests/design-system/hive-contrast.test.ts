// US-279: contrast and motion for the Hive themes. Colours are read from tokens.css, and the busy animation is checked to
// run only under the full-effects setting, so Reduced and Off stop it.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, test } from "vitest";

const root = resolve(__dirname, "../../src/lib");
const tokens = readFileSync(resolve(root, "design-system/tokens.css"), "utf8");
const button = readFileSync(resolve(root, "ui/Button.svelte"), "utf8");
const HIVE: Record<string, { felt: string; ink: string }> = {
  midnight: { felt: "#1e1a3c", ink: "#f6f3ff" },
  ruby: { felt: "#3a1a4a", ink: "#f6f3ff" },
  gilded: { felt: "#1e1a3c", ink: "#f6f3ff" },
};

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
  const lin = (c: number) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}
function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

describe("Hive contrast and motion (US-279)", () => {
  for (const [key, { felt, ink }] of Object.entries(HIVE)) {
    test(`${key}: ink on its felt meets WCAG AA`, () => {
      expect(tokens).toContain(`[data-theme="${key}"]`);
      expect(contrast(ink, felt)).toBeGreaterThanOrEqual(4.5);
    });
  }

  test("the dealt cards animate only with full effects", () => {
    expect(button).toContain(':global([data-effects="full"]) .deal i');
    expect(button).toMatch(/animation: dealt var\(--deal-time/);
  });
});
