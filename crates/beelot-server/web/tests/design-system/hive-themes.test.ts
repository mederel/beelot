// US-279: the Hive look for Neon (midnight), Ruby (ruby) and Gold (gilded). Checks the token and material blocks by reading the
// stylesheets, so a change to one of the three keys shows up here.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, test } from "vitest";

const root = resolve(__dirname, "../../src/lib/design-system");
const tokens = readFileSync(resolve(root, "tokens.css"), "utf8");
const materials = readFileSync(resolve(root, "materials.css"), "utf8");
const HIVE_KEYS = ["midnight", "ruby", "gilded"];

function block(css: string, selector: string): string {
  const start = css.indexOf(`${selector} {`);
  expect(start, `${selector} block`).toBeGreaterThanOrEqual(0);
  return css.slice(start, css.indexOf("}", start));
}

describe("Hive themes (US-279)", () => {
  for (const key of HIVE_KEYS) {
    test(`${key} has its own felt, ring, card back and accent`, () => {
      const b = block(tokens, `[data-theme="${key}"]`);
      for (const token of ["--felt-a", "--felt-b", "--ring", "--back-a", "--back-b", "--table-accent"]) {
        expect(b, token).toContain(token);
      }
    });
  }

  test("the three keys share the Hive action materials and a 20-26px corner", () => {
    for (const key of HIVE_KEYS) {
      expect(materials).toContain(`[data-theme="${key}"]`);
    }
    const radius = Number(/--btn-radius:\s*([\d.]+)rem/.exec(materials)?.[1]);
    expect(radius * 16).toBeGreaterThanOrEqual(20);
    expect(radius * 16).toBeLessThanOrEqual(26);
  });

  test("the Hive primary glows in both schemes", () => {
    expect(materials).toContain("--primary-glow");
    expect(tokens).toContain('[data-scheme="light"]:is([data-theme="midnight"], [data-theme="ruby"], [data-theme="gilded"])');
  });
});
