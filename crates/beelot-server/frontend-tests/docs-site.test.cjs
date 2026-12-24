const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");

const root = path.join(__dirname, "../../..");
const docsDir = path.join(root, "pages/docs");
const structure = JSON.parse(fs.readFileSync(path.join(docsDir, "structure.json"), "utf8"));
const files = fs
  .readdirSync(docsDir)
  .filter((name) => name.endsWith(".html"))
  .sort();
const pages = structure.groups.flatMap((group) => group.pages.map((page) => ({ ...page, group: group.title })));
const read = (file) => fs.readFileSync(path.join(docsDir, file), "utf8");

test("the five groups name each of the 25 pages exactly once", () => {
  assert.equal(structure.groups.length, 5);
  assert.deepEqual(
    structure.groups.map((group) => group.title),
    ["Get started", "Operate", "Games and rules", "Build and verify", "Tools and benchmarks"]
  );
  assert.equal(pages.length, 25);
  assert.deepEqual(pages.map((page) => page.file).sort(), files);
});

test("the committed navigation, breadcrumbs, pagers, contents and search index are up to date", () => {
  // The renderer exits with an error when a file would change.
  execFileSync(process.execPath, [path.join(root, "tools/docs-site.mjs"), "--check"], { stdio: "pipe" });
});

test("every page lists the same navigation and marks only itself as current", () => {
  for (const [index, page] of pages.entries()) {
    const html = read(page.file);
    const nav = /<!--docs:nav-->([\s\S]*?)<!--\/docs:nav-->/.exec(html);
    assert.ok(nav, `${page.file} has no navigation`);
    const links = [...nav[1].matchAll(/<a href="([^"]+)"( aria-current="page")?>/g)];
    assert.deepEqual(links.map((match) => match[1]).sort(), files, `${page.file}: navigation links`);
    const current = links.filter((match) => match[2]).map((match) => match[1]);
    assert.deepEqual(current, [page.file], `${page.file}: current page`);
    if (page.file === "index.html") assert.doesNotMatch(html, /<!--docs:crumbs-->/, "the overview has no breadcrumb");
    else assert.match(html, new RegExp(`<li>${page.group}</li>`), `${page.file}: breadcrumb group`);
    const pager = /<nav class="pager"[\s\S]*?<\/nav>/.exec(html)[0];
    if (index > 0) assert.ok(pager.includes(`href="${pages[index - 1].file}"`), `${page.file}: previous`);
    if (index < pages.length - 1) assert.ok(pager.includes(`href="${pages[index + 1].file}"`), `${page.file}: next`);
  }
});

test("every internal link and table of contents entry resolves", () => {
  for (const page of pages) {
    const html = read(page.file);
    const ids = new Set([...html.matchAll(/\sid="([^"]+)"/g)].map((match) => match[1]));
    for (const [, href] of html.matchAll(/<a href="([^"]+)"/g)) {
      if (/^(?:https?:|\{\{PLAY_URL\})/.test(href)) continue;
      if (href.startsWith("#")) assert.ok(ids.has(href.slice(1)), `${page.file}: ${href}`);
      else if (href.endsWith(".html")) assert.ok(files.includes(href.split("#")[0]), `${page.file}: ${href}`);
    }
    const toc = /<nav class="toc"[\s\S]*?<\/nav>/.exec(html);
    if (toc) for (const [, id] of toc[0].matchAll(/href="#([^"]+)"/g)) assert.ok(ids.has(id), `${page.file} toc: ${id}`);
  }
});

test("the search index lists every page with its title and group", () => {
  const index = JSON.parse(read("search-index.json"));
  assert.deepEqual(index.map((entry) => entry.url).sort(), files);
  for (const entry of index) {
    const page = pages.find((candidate) => candidate.file === entry.url);
    assert.equal(entry.group, page.group);
    assert.ok(entry.title.length > 0, `${entry.url}: title`);
  }
});

test("the search box is hidden until the script runs, and the pages load the script", () => {
  for (const page of pages) {
    const html = read(page.file);
    assert.match(html, /<div class="doc-search" hidden>/, page.file);
    assert.match(html, /<script src="\.\.\/site\.js" defer><\/script>/, page.file);
  }
});
