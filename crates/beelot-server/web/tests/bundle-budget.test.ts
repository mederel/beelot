// The weight of the built page, checked on the committed build (static/, which CI proves is the build of the sources): the scripts
// every page loads, the table (the heaviest page) and the style stay within build/bundle-budget.json. Lighthouse used to judge
// these sizes and, being a browser run, took minutes to say what a sum says at once.
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, test } from "vitest";
import budget from "../build/bundle-budget.json" with { type: "json" };
import { closure, initialScripts, measure, overBudget, staticImports } from "../build/bundle-size.ts";

const built = resolve(process.cwd(), "../static");

describe("the built page's weight", () => {
  test("every page stays within its budget", () => {
    const measured = measure(built);
    assert.deepEqual(overBudget(measured, budget), [], `measured ${JSON.stringify(measured)}`);
  });

  test("the first script is small: the other pages and the table load when they are opened", () => {
    const { initial, table } = measure(built);
    assert.ok(initial < table * 0.7, `the table adds a real chunk (${initial} then ${table} bytes)`);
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

  test("the table adds its own chunk and a file already loaded is not counted twice", () => {
    site({
      "index.html": html,
      "assets/app.js": 'import{a}from"./shared.js";import("./TableView.js")',
      "assets/shared.js": "x".repeat(2000),
      "assets/TableView.js": 'import{a}from"./shared.js";import{c}from"./cards.js"',
      "assets/cards.js": "y".repeat(5000),
      "assets/style.css": "z"
    });
    const measured = measure(dir);
    assert.ok(measured.table > measured.initial);
    assert.deepEqual([...closure(dir, "assets/TableView.js", new Set(initialScripts(dir)))].sort(), [
      "assets/TableView.js",
      "assets/app.js",
      "assets/cards.js",
      "assets/shared.js"
    ]);
  });

  test("a page over its budget is refused, naming it and by how much", () => {
    assert.deepEqual(overBudget({ initial: 90000, table: 100, style: 100 }, { initial: 85000, table: 143000, style: 26000 }), [
      "initial: 90000 bytes gzipped, 5000 over the budget of 85000"
    ]);
    assert.deepEqual(overBudget({ initial: 1, table: 1, style: 1 }, { initial: 85000, table: 143000, style: 26000 }), []);
  });
});
