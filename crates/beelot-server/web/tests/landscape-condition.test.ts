// US-263: the landscape table is one layout, switched on by one media condition. A second spelling (another height, another order)
// would leave a band of screens where two rules disagree, so every rule that mentions the orientation uses exactly this one.
import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { test } from "vitest";

const SRC = join(__dirname, "../src");
/** The one condition of the landscape layout (the spec, docs/superpowers/specs/2026-12-16-landscape-table-design.md). */
const LANDSCAPE = "(max-height: 640px) and (orientation: landscape)";

const sources = (dir: string): string[] =>
  readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? sources(path) : /\.(ts|svelte|css)$/.test(name) ? [path] : [];
  });

/** The conditions of the `@media` rules of a text that mention `orientation: landscape`. */
const landscapeQueries = (text: string): string[] =>
  [...text.matchAll(/@media\s+([^{]+)\{/g)].map((match) => match[1].trim()).filter((query) => /orientation\s*:\s*landscape/.test(query));

test("every landscape rule uses the one landscape condition", () => {
  let found = 0;
  for (const file of sources(SRC)) {
    for (const query of landscapeQueries(readFileSync(file, "utf8"))) {
      found++;
      assert.equal(query, LANDSCAPE, `${relative(SRC, file)} uses another landscape condition`);
    }
  }
  assert.ok(found >= 3, "the scan finds the landscape rules of the table, the prediction panel and the Differenzler result");
});

test("the guard catches another condition", () => {
  assert.notEqual(landscapeQueries("@media (orientation: landscape) and (max-height: 500px) {")[0], LANDSCAPE);
  assert.notEqual(landscapeQueries("@media (max-height: 640px) and (orientation:landscape) and (min-width: 1px) {")[0], LANDSCAPE);
  assert.deepEqual(landscapeQueries("@media (max-height: 640px) {"), []);
});
