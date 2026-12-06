// What a page costs to download, measured on the built files (static/) without a browser: the gzipped size of the scripts and
// of the style a visit loads. Lighthouse only judges how the page behaves (its timings are noisy by nature); a size is exact, so
// it is checked here, in `npm test`, where it fails in a second with the file that grew. The budgets are in bundle-budget.json.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

/** The size of a file once gzipped (the server compresses its files; level 6 is within a percent of what it sends). */
export function gzipped(file: string): number {
  return gzipSync(readFileSync(file), { level: 6 }).length;
}

/** The modules a script imports at once: `import … from "./x.js"`, not the `import("./x.js")` that load a page later. */
export function staticImports(source: string): string[] {
  return [...source.matchAll(/\bfrom\s*["'`]\.\/([^"'`]+\.js)["'`]/g)].map((match) => `assets/${match[1]}`);
}

/** The script and every module it imports statically, each once. */
export function closure(dir: string, entry: string, seen = new Set<string>()): Set<string> {
  if (seen.has(entry)) return seen;
  seen.add(entry);
  for (const next of staticImports(readFileSync(join(dir, entry), "utf8"))) closure(dir, next, seen);
  return seen;
}

/** The script of index.html and the files it asks the browser to preload: what every visit loads before anything runs. */
export function initialScripts(dir: string): Set<string> {
  const html = readFileSync(join(dir, "index.html"), "utf8");
  const main = /<script[^>]*\ssrc="\/(assets\/[^"]+\.js)"/.exec(html)?.[1];
  if (!main) throw new Error("index.html names no script");
  const files = closure(dir, main);
  for (const [, preload] of html.matchAll(/<link rel="modulepreload"[^>]*\shref="\/(assets\/[^"]+\.js)"/g)) closure(dir, preload, files);
  return files;
}

/** The chunks a script loads on demand: `import("./x.js")`, but not the language files, which a visitor loads one of. */
export function lazyChunks(source: string): string[] {
  return [...source.matchAll(/\bimport\(\s*["'`]\.\/([^"'`]+\.js)["'`]\s*\)/g)].map((match) => `assets/${match[1]}`).filter((file) => !/assets\/[a-z]{2}\.js$/.test(file));
}

export type Measure = { initial: number; heaviest: number; style: number };

/**
 * `initial`: the scripts every page loads (the home page and the table are in them). `heaviest`: those plus the largest page that
 * loads on demand (the statistics, the settings...). `style`: the stylesheet. The language files are not counted.
 */
export function measure(dir: string): Measure {
  const initialFiles = initialScripts(dir);
  const total = (files: Set<string>) => [...files].reduce((sum, file) => sum + gzipped(join(dir, file)), 0);
  const initial = total(initialFiles);
  const lazy = new Set([...initialFiles].flatMap((file) => lazyChunks(readFileSync(join(dir, file), "utf8"))));
  const heaviest = Math.max(initial, ...[...lazy].map((chunk) => total(closure(dir, chunk, new Set(initialFiles)))));
  return { initial, heaviest, style: gzipped(join(dir, "assets/style.css")) };
}

/** What is over its budget, in words: empty when every number is within. */
export function overBudget(measured: Measure, budget: Measure): string[] {
  return (Object.keys(budget) as (keyof Measure)[])
    .filter((key) => measured[key] > budget[key])
    .map((key) => `${key}: ${measured[key]} bytes gzipped, ${measured[key] - budget[key]} over the budget of ${budget[key]}`);
}
