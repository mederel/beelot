// The weight of the built page, checked on the committed build (static/, which CI proves is the build of the sources): the scripts
// every page loads, the heaviest page and the style stay within build/bundle-budget.json. Lighthouse used to judge
// these sizes and, being a browser run, took minutes to say what a sum says at once.
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, test } from "vitest";
import budget from "../build/bundle-budget.json" with { type: "json" };
import { closure, initialScripts, lazyChunks, measure, overBudget, staticImports } from "../build/bundle-size.ts";

const built = resolve(process.cwd(), "../static");

describe("the built page's weight", () => {
  test("every page stays within its budget", () => {
    const measured = measure(built);
    assert.deepEqual(overBudget(measured, budget), [], `measured ${JSON.stringify(measured)}`);
  });

  test("the other pages are chunks: opening one adds to the first scripts, which do not hold them", () => {
    const { initial, heaviest } = measure(built);
    assert.ok(heaviest > initial, `a page loads on demand (${initial} then ${heaviest} bytes)`);
  });
});

describe("the measure", () => {
  let dir = "";
  afterEach(() => rmSync(dir, { recursive: true, force: true }));

  function site(files: Record<string, string>) {
    dir = mkdtempSync(join(tmpdir(), "bundle-"));
    mkdirSync(join(dir, "assets"));
    for (const [name, content] of Object.entries(files)) writeFileSync(join(dir, name), content);
  }

  const html = '<script type="module" crossorigin src="/assets/app.js"></script><link rel="modulepreload" crossorigin href="/assets/shared.js">';

  test("static imports are followed and dynamic ones are not", () => {
    assert.deepEqual(staticImports('import{a}from"./shared.js";import {b} from "./other.js";const c=()=>import("./lazy.js");'), ["assets/shared.js", "assets/other.js"]);
  });

  test("the initial scripts are the main script, the preloads and what they import", () => {
    site({
      "index.html": html,
      "assets/app.js": 'import{a}from"./shared.js";import("./TableView.js")',
      "assets/shared.js": 'import{b}from"./deep.js"',
      "assets/deep.js": "",
      "assets/TableView.js": ""
    });
    assert.deepEqual([...initialScripts(dir)].sort(), ["assets/app.js", "assets/deep.js", "assets/shared.js"]);
  });

  test("lazy chunks are the dynamic imports, but not the language files", () => {
    assert.deepEqual(lazyChunks('x=()=>import("./Stats.js");y=import("./fr.js");z=import( "./Crew.js" );w=import(`./Tutorial.js`)'), [
      "assets/Stats.js",
      "assets/Crew.js",
      "assets/Tutorial.js"
    ]);
  });

  test("the heaviest page is the first scripts plus the largest chunk, and a file already loaded is not counted twice", () => {
    site({
      "index.html": html,
      "assets/app.js": 'import{a}from"./shared.js";import("./Small.js");import("./Big.js");import("./fr.js")',
      "assets/shared.js": "x".repeat(2000),
      "assets/Small.js": 'import{a}from"./shared.js"',
      "assets/Big.js": 'import{a}from"./shared.js";import{c}from"./cards.js"',
      "assets/cards.js": "y".repeat(5000),
      "assets/fr.js": "z".repeat(50000),
      "assets/style.css": "z"
    });
    const measured = measure(dir);
    assert.ok(measured.heaviest > measured.initial);
    assert.deepEqual([...closure(dir, "assets/Big.js", new Set(initialScripts(dir)))].sort(), ["assets/Big.js", "assets/app.js", "assets/cards.js", "assets/shared.js"]);
    assert.ok(measured.heaviest < measured.initial + 1000, "the language file is not a page");
  });

  test("a page over its budget is refused, naming it and by how much", () => {
    assert.deepEqual(overBudget({ initial: 145000, heaviest: 100, style: 100 }, { initial: 140000, heaviest: 148000, style: 26000 }), [
      "initial: 145000 bytes gzipped, 5000 over the budget of 140000"
    ]);
    assert.deepEqual(overBudget({ initial: 1, heaviest: 1, style: 1 }, { initial: 140000, heaviest: 148000, style: 26000 }), []);
  });
});
