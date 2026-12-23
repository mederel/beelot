// US-280: the Café look for Dusk (sunset) and Grove (forest). Reads the stylesheets, so a change to either key shows up here.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, test } from "vitest";

const root = resolve(__dirname, "../../src/lib");
const tokens = readFileSync(resolve(root, "design-system/tokens.css"), "utf8");
const materials = readFileSync(resolve(root, "design-system/materials.css"), "utf8");
const app = readFileSync(resolve(root, "../app.css"), "utf8");
const CAFE_KEYS = ["sunset", "forest"];

function block(css: string, selector: string): string {
  const start = css.indexOf(`${selector} {`);
  expect(start, `${selector} block`).toBeGreaterThanOrEqual(0);
  return css.slice(start, css.indexOf("}", start));
}

describe("Café themes (US-280)", () => {
  for (const key of CAFE_KEYS) {
    test(`${key} has its own felt, ring, card back and accent`, () => {
      const b = block(tokens, `[data-theme="${key}"]`);
      for (const token of ["--felt-a", "--felt-b", "--ring", "--back-a", "--back-b", "--table-accent"]) {
        expect(b, token).toContain(token);
      }
    });
  }

  test("the two keys share the Café chrome by night and by day", () => {
    expect(tokens).toContain('[data-theme="sunset"], [data-theme="forest"]');
    expect(tokens).toContain("@media (prefers-color-scheme: light)");
    expect(tokens).toContain('[data-scheme="light"]:is([data-theme="sunset"], [data-theme="forest"])');
  });

  test("Café shapes and motion: 6-10px corners, 120-180ms fade, no bounce", () => {
    const radius = Number(/--btn-radius:\s*([\d.]+)rem/.exec(materials.slice(materials.indexOf('[data-theme="sunset"]')))?.[1]);
    expect(radius * 16).toBeGreaterThanOrEqual(6);
    expect(radius * 16).toBeLessThanOrEqual(10);
    const fade = Number(/--cafe-fade:\s*(\d+)ms/.exec(tokens)?.[1]);
    expect(fade).toBeGreaterThanOrEqual(120);
    expect(fade).toBeLessThanOrEqual(180);
    expect(materials.slice(materials.indexOf('[data-theme="sunset"]'))).not.toMatch(/--primary-glow:\s*0 0 \d+px/);
  });

  test("the primary is burgundy lacquer, not honey", () => {
    const cafe = materials.slice(materials.indexOf('[data-theme="sunset"]'));
    expect(cafe).toContain("--primary-mid: #7a2638");
    expect(cafe).not.toContain("#ffc22e");
  });
});

describe("Café font (US-280)", () => {
  test("Fraunces is not in the global stylesheet: it loads only for Café", () => {
    expect(app).not.toContain('"Fraunces"');
  });

  test("headings read --font-heading, which only Café changes", () => {
    expect(app).toMatch(/h1, h2, h3 \{\s*font-family: var\(--font-heading\)/);
    expect(app).toMatch(/\.page-title \{\s*font-family: var\(--font-heading\)/);
    expect(tokens).toContain('--font-heading: "Fraunces", var(--font-display)');
  });
});
