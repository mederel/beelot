# Docs site: grouped navigation, search and table of contents (US-284, #729)

## Goal

The 25 pages of `pages/docs/` are grouped in five clear sections, carry breadcrumbs, previous and next links,
an on-this-page table of contents on wide screens, and a static search. Every article reads without JavaScript.

## Current state

Each page copies the same sidebar by hand, so a new page means editing 25 files. Navigation has no groups,
no search and no table of contents.

## Design

### Structured content

`pages/docs/structure.json` is the single source of the navigation: five groups in order, and for each page its
file name and its English title. The groups are:

| Group | Pages |
| --- | --- |
| Get started | index, install, configuration, https |
| Operate | opentelemetry, openobserve, backup, release |
| Games and rules | music, bela, bazar-blot, bulgarian-belot, klaberjass, klaverjas, pilotta, schieber, coiffeur, differenzler, moroccan-belote |
| Build and verify | android, develop, layout-tests, debug-file |
| Tools and benchmarks | arena, benchmark |

Together they cover the 25 files. The docs stay in English (the technical docs are not translated), so the
French and Dutch rules of `t()` do not apply to them.

### One renderer, committed output

`tools/docs-site.mjs` (Node, no dependency) reads `structure.json` and writes into each page, between markers:

- the navigation (`<!--docs:nav-->` … `<!--/docs:nav-->`), with the current page marked `aria-current`;
- the breadcrumb above the title, and previous and next links below the article;
- the table of contents from the page's `h2` headings (the renderer gives an id to each `h2` that lacks one);
- `pages/docs/search-index.json`: title, group, URL, headings and a text excerpt of each page.

`node tools/docs-site.mjs --check` fails when a committed file differs from what the renderer would write.
The generated output is committed, so the GitHub Pages and apt-repository pipelines copy plain HTML and
need no build step. The apt pipeline also copies `search-index.json`. This replaces the "two thin renderers"
of the mockups: the two pipelines copy the same committed files, so one renderer is enough.

### Search

A search box (hidden until JavaScript runs, like the copy buttons) filters the index in the browser. The index is
fetched on first use. Without JavaScript the pages still work through the navigation and the group overview.

### Layout and no-JS

- The navigation is static HTML on every page; below 900px it is the existing chip list.
- The table of contents is static HTML in a third column, shown from 1200px.
- Code blocks and tables scroll horizontally; the article keeps a 65 to 75 character measure (`max-width: 68ch`
  on the body text, the existing `52rem` on the article).

## Tests

- `crates/beelot-server/frontend-tests/docs-site.test.cjs` checks that the groups cover the 25 files once each,
  that the committed output is up to date (renders in memory and compares), that every page has its breadcrumb,
  navigation, and previous and next links, that every internal link resolves, and that the search index lists every page.
- The layout is checked by hand on 375×667 and 1280×800 before the pull request, with screenshots.

## Non-goals

Admin status (US-285). Translations of the docs. A docs framework.
