#!/usr/bin/env node
// Renders the navigation, breadcrumbs, pager, table of contents and search index of the docs site.
// The structure is pages/docs/structure.json; the output is committed, so the Pages and apt pipelines copy plain HTML.
// Usage: node tools/docs-site.mjs          (writes the files)
//        node tools/docs-site.mjs --check  (fails when a committed file is out of date)

import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const docsDir = join(root, "pages", "docs");
const check = process.argv.includes("--check");

const structure = JSON.parse(readFileSync(join(docsDir, "structure.json"), "utf8"));
const pages = structure.groups.flatMap((group) => group.pages.map((page) => ({ ...page, group: group.title })));

// The structure must name every page exactly once.
const files = readdirSync(docsDir).filter((name) => name.endsWith(".html")).sort();
const named = pages.map((page) => page.file);
const duplicates = named.filter((file, index) => named.indexOf(file) !== index);
const missing = files.filter((file) => !named.includes(file));
const unknown = named.filter((file) => !files.includes(file));
if (duplicates.length || missing.length || unknown.length) {
  console.error(`docs-site: structure.json needs each page once (duplicated: ${duplicates}, missing: ${missing}, unknown: ${unknown})`);
  process.exit(1);
}

const escape = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const decode = (text) =>
  text.replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#x27;/g, "'").replace(/&amp;/g, "&");
const plain = (html) => decode(html.replace(/<script[\s\S]*?<\/script>|<style[\s\S]*?<\/style>/g, "").replace(/<[^>]+>/g, "")).replace(/\s+/g, " ").trim();
const slug = (text) =>
  text.toLowerCase().normalize("NFKD").replace(/[\u0300-\u036f]/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");

// A generated block sits between markers, so a re-run replaces it in place.
const blockPattern = (name) => new RegExp(`<!--docs:${name}-->[\\s\\S]*?<!--/docs:${name}-->`);
const setBlock = (html, name, block, insert) => {
  if (blockPattern(name).test(html)) return html.replace(blockPattern(name), () => block);
  if (!block) return html;
  return insert(html, block);
};

// Gives every h2 of the article an id (unique in the page), and returns the headings.
function headings(html) {
  const ids = new Set([...html.matchAll(/\sid="([^"]+)"/g)].map((match) => match[1]));
  const found = [];
  const main = /<main id="main"[\s\S]*?<\/main>/.exec(html)[0];
  const withIds = main.replace(/<h2(?: id="([^"]*)")?>([\s\S]*?)<\/h2>/g, (match, id, inner) => {
    const text = plain(inner);
    let value = id || slug(text);
    if (!id) {
      let unique = value;
      for (let n = 2; ids.has(unique); n += 1) unique = `${value}-${n}`;
      value = unique;
      ids.add(value);
    }
    found.push({ id: value, text });
    return `<h2 id="${value}">${inner}</h2>`;
  });
  return { html: html.replace(main, () => withIds), found };
}

function navigation(current) {
  const groups = structure.groups.map((group) => {
    const items = group.pages
      .map((page) => {
        const label = escape(page.label);
        const now = page.file === current.file ? ' aria-current="page"' : "";
        return `<li><a href="${page.file}"${now}>${label}</a></li>`;
      })
      .join("\n      ");
    return `  <div class="doc-nav-group">
    <p class="doc-nav-title">${escape(group.title)}</p>
    <ul>
      ${items}
    </ul>
  </div>`;
  });
  return `<!--docs:nav--><nav class="doc-nav" aria-label="Documentation">
  <div class="doc-search" hidden>
    <label for="doc-search">Search the docs</label>
    <input id="doc-search" type="search" autocomplete="off" aria-controls="doc-search-results">
    <ul id="doc-search-results" class="doc-search-results" aria-live="polite"></ul>
  </div>
${groups.join("\n")}
</nav><!--/docs:nav-->`;
}

function crumbs(page) {
  if (page.file === "index.html") return "";
  return `<!--docs:crumbs--><nav class="crumbs" aria-label="Breadcrumb"><ol>
  <li><a href="index.html">Docs</a></li>
  <li>${escape(page.group)}</li>
  <li aria-current="page">${escape(page.label)}</li>
</ol></nav><!--/docs:crumbs-->`;
}

function pager(index) {
  const previous = pages[index - 1];
  const next = pages[index + 1];
  const prev = previous
    ? `<a class="pager-prev" href="${previous.file}"><span>Previous</span>${escape(previous.label)}</a>`
    : "<span></span>";
  const following = next
    ? `<a class="pager-next" href="${next.file}"><span>Next</span>${escape(next.label)}</a>`
    : "<span></span>";
  return `<!--docs:pager--><nav class="pager" aria-label="Previous and next pages">${prev}${following}</nav><!--/docs:pager-->`;
}

function toc(found) {
  if (!found.length) return "";
  const items = found.map((heading) => `<li><a href="#${heading.id}">${escape(heading.text)}</a></li>`).join("\n    ");
  return `<!--docs:toc--><nav class="toc" aria-labelledby="toc-title">
  <p id="toc-title">On this page</p>
  <ul>
    ${items}
  </ul>
</nav><!--/docs:toc-->`;
}

// The page's scripts: the site script runs the search, the copy buttons and the language switch.
function withScript(html) {
  if (html.includes('src="../site.js"')) return html;
  return html.replace("</head>", () => '<script src="../site.js" defer></script>\n</head>');
}

function render(page, index) {
  let html = readFileSync(join(docsDir, page.file), "utf8");
  // The first run replaces the hand-written sidebar, then the markers take over.
  if (!blockPattern("nav").test(html)) html = html.replace(/<nav class="doc-nav"[\s\S]*?<\/nav>/, () => navigation(page));
  html = setBlock(html, "nav", navigation(page), (text) => text);
  const withIds = headings(html);
  html = withIds.html;
  html = setBlock(html, "crumbs", crumbs(page), (text, block) => text.replace(/<main id="main" class="doc">/, (tag) => `${tag}\n    ${block}`));
  html = setBlock(html, "pager", pager(index), (text, block) => text.replace("</main>", () => `    ${block}\n  </main>`));
  html = setBlock(html, "toc", toc(withIds.found), (text, block) => text.replace("</main>", () => `</main>\n${block}`));
  return withScript(html);
}

function searchIndex() {
  return pages.map((page) => {
    const html = readFileSync(join(docsDir, page.file), "utf8");
    const main = /<main id="main"[\s\S]*?<\/main>/.exec(html)[0].replace(blockPattern("crumbs"), "").replace(blockPattern("pager"), "");
    const title = plain(/<h1[^>]*>([\s\S]*?)<\/h1>/.exec(main)[1]);
    const sections = [...main.matchAll(/<h2(?: id="[^"]*")?>([\s\S]*?)<\/h2>/g)].map((match) => plain(match[1]));
    return { url: page.file, group: page.group, title, headings: sections, text: plain(main) };
  });
}

const outputs = new Map();
pages.forEach((page, index) => outputs.set(join(docsDir, page.file), render(page, index)));
outputs.set(join(docsDir, "search-index.json"), `${JSON.stringify(searchIndex(), null, 1)}\n`);

const stale = [];
for (const [file, text] of outputs) {
  if (existsSync(file) && readFileSync(file, "utf8") === text) continue;
  if (check) stale.push(file);
  else writeFileSync(file, text);
}
if (check && stale.length) {
  console.error(`docs-site: out of date, run node tools/docs-site.mjs: ${stale.map((file) => file.replace(`${root}/`, "")).join(", ")}`);
  process.exit(1);
}
if (!check) console.log(`docs-site: ${pages.length} pages rendered`);
