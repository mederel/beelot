#!/usr/bin/env node
// Compares the contract files of a pull request with the ones of its base (US-256), and checks that the pull request's title
// says what the difference is, as semantic versioning asks (see next-version.sh, which reads the title):
//
//   a removed or retyped field, a removed file, a removed or changed configuration variable  -> breaking: a "!" title
//   an added field, file or configuration variable                                          -> additive: "feat" or a "!" title
//   nothing                                                                                  -> any title
//
// The files are crates/beelot-server/tests/contract/*.json. config.json lists the configuration variables with their kind and
// their default (tests/config_contract.rs); every other file is an example snapshot the server answers with
// (tests/api_contract.rs), compared by shape: the keys and the types of the values, not the values, which depend on the
// example's deal. A null stands for "unknown": it says nothing about the type.
//
// What this cannot see: a value whose meaning changes and whose shape does not (an enum value renamed, a number now in other
// units), and a field the examples never show. The label `contract-ok` is for a person who read the report and judged it
// harmless (an example changed, not the contract).
//
// Usage: contract-diff.mjs OLD_DIR NEW_DIR [--title TITLE] [--labels "A\nB"]   (exit 1 when the title is not enough)
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

// A shape: the types seen at a place (without null), its keys, and the shape of its array items.
function shapeOf(value, node = { types: new Set(), props: new Map(), items: null }) {
  if (value === null) return node;
  if (Array.isArray(value)) {
    node.types.add("array");
    for (const item of value) node.items = shapeOf(item, node.items ?? emptyShape());
  } else if (typeof value === "object") {
    node.types.add("object");
    for (const [key, child] of Object.entries(value)) node.props.set(key, shapeOf(child, node.props.get(key) ?? emptyShape()));
  } else {
    node.types.add(typeof value);
  }
  return node;
}
const emptyShape = () => ({ types: new Set(), props: new Map(), items: null });

function compareShapes(old, now, path, report) {
  const oldTypes = [...old.types].sort().join("|");
  const newTypes = [...now.types].sort().join("|");
  if (!oldTypes || !newTypes) return; // only nulls were seen on one side: nothing to compare
  if (oldTypes !== newTypes) {
    report.breaking.push(`${path}: type ${oldTypes} became ${newTypes}`);
    return;
  }
  for (const key of old.props.keys()) {
    if (!now.props.has(key)) report.breaking.push(`${path}.${key}: removed`);
    else compareShapes(old.props.get(key), now.props.get(key), `${path}.${key}`, report);
  }
  for (const key of now.props.keys()) if (!old.props.has(key)) report.additive.push(`${path}.${key}: added`);
  if (old.items && now.items) compareShapes(old.items, now.items, `${path}[]`, report);
}

export function compareSnapshot(old, now, name) {
  const report = { breaking: [], additive: [] };
  compareShapes(shapeOf(old), shapeOf(now), name, report);
  return report;
}

export function compareConfig(old, now) {
  const report = { breaking: [], additive: [] };
  const was = old.variables ?? {};
  const is = now.variables ?? {};
  for (const [name, before] of Object.entries(was)) {
    const after = is[name];
    if (!after) report.breaking.push(`${name}: removed`);
    else if (before.kind !== after.kind) report.breaking.push(`${name}: kind ${before.kind} became ${after.kind}`);
    else if (JSON.stringify(before.default) !== JSON.stringify(after.default)) {
      report.breaking.push(`${name}: default ${JSON.stringify(before.default)} became ${JSON.stringify(after.default)}`);
    }
  }
  for (const name of Object.keys(is)) if (!(name in was)) report.additive.push(`${name}: added`);
  return report;
}

function jsonFiles(dir) {
  try {
    return readdirSync(dir).filter((file) => file.endsWith(".json")).sort();
  } catch {
    return [];
  }
}

export function compareDirs(oldDir, newDir) {
  const report = { breaking: [], additive: [] };
  const olds = jsonFiles(oldDir);
  const news = jsonFiles(newDir);
  for (const file of new Set([...olds, ...news])) {
    if (!news.includes(file)) {
      report.breaking.push(`${file}: removed`);
      continue;
    }
    if (!olds.includes(file)) {
      report.additive.push(`${file}: added`);
      continue;
    }
    const old = JSON.parse(readFileSync(join(oldDir, file), "utf8"));
    const now = JSON.parse(readFileSync(join(newDir, file), "utf8"));
    const found = file === "config.json" ? compareConfig(old, now) : compareSnapshot(old, now, file.replace(/\.json$/, ""));
    report.breaking.push(...found.breaking.map((line) => (file === "config.json" ? `config: ${line}` : line)));
    report.additive.push(...found.additive.map((line) => (file === "config.json" ? `config: ${line}` : line)));
  }
  return report;
}

// What the title says: "major" for a "!", "minor" for feat, "patch" for the rest (the rules of next-version.sh).
export function bumpOf(title) {
  if (/^[a-z]+(\([^)]*\))?!:/.test(title)) return "major";
  if (/^feat(\([^)]*\))?:/.test(title)) return "minor";
  return "patch";
}

// The problems of the title, empty when it is enough for the report.
export function judge(report, title, labels = []) {
  if (labels.includes("contract-ok")) return [];
  const bump = bumpOf(title);
  const problems = [];
  if (report.breaking.length > 0 && bump !== "major") {
    problems.push(`the contract has a breaking change, which releases a major version: the title must have a "!" (and the pull request the label "breaking"), but it is "${title}"`);
  } else if (report.additive.length > 0 && report.breaking.length === 0 && bump === "patch") {
    problems.push(`the contract grew, which releases a minor version: the title must start with "feat", but it is "${title}"`);
  }
  return problems;
}

function main(argv) {
  const [oldDir, newDir, ...rest] = argv;
  if (!oldDir || !newDir) {
    console.error('usage: contract-diff.mjs OLD_DIR NEW_DIR [--title TITLE] [--labels "A\\nB"]');
    return 2;
  }
  const option = (name) => {
    const at = rest.indexOf(name);
    return at >= 0 ? (rest[at + 1] ?? "") : undefined;
  };
  const title = option("--title");
  const labels = (option("--labels") ?? "").split(/\\n|\n/).filter(Boolean);
  const report = compareDirs(oldDir, newDir);
  for (const line of report.breaking) console.log(`breaking: ${line}`);
  for (const line of report.additive) console.log(`additive: ${line}`);
  if (report.breaking.length + report.additive.length === 0) console.log("the contract is unchanged");
  if (title === undefined) return 0;
  const problems = judge(report, title, labels);
  for (const problem of problems) console.log(`::error title=Contract::${problem}`);
  if (labels.includes("contract-ok") && report.breaking.length + report.additive.length > 0) {
    console.log("::notice title=Contract::the label contract-ok says a person judged this difference harmless");
  }
  return problems.length > 0 ? 1 : 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exit(main(process.argv.slice(2)));
