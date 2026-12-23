# Docs site navigation, search and TOC: implementation plan (US-284)

Spec: `docs/superpowers/specs/2026-12-23-docs-site-navigation-design.md`.

1. Write `pages/docs/structure.json` (five groups, 25 pages, English titles).
2. Write `tools/docs-site.mjs`: render nav, breadcrumb, prev/next, TOC and `search-index.json`; `--check` mode.
3. Run it once to rewrite the 25 pages and write the index; commit the output.
4. Add the search box and the index loader to `pages/site.js`; add the search, TOC, breadcrumb and nav styles to `pages/site.css`.
5. Copy `search-index.json` in `.github/scripts/build-apt-repo.sh`.
6. Add `crates/beelot-server/frontend-tests/docs-site.test.cjs` (runs under the existing `node --test` CI step).
7. Check the layout at 375×667 and 1280×800 with Playwright (screenshots), and the no-JS reading of a page.
8. Run `node --test crates/beelot-server/frontend-tests/*.cjs` and the docs-site check; update `pages/docs/develop.html` with the renderer command.
