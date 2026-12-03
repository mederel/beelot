# Landing pages per language implementation plan (US-227)

Spec: `docs/superpowers/specs/2026-12-03-landing-pages-design.md`.

1. [ ] `routes/landing.rs`: the tests first (every language of `LANGUAGES` has a page, reciprocal `hreflang`, no script or
   inline style, Play now link, sitemap), then the texts per language, the page, the sitemap and `robots.txt`; register
   the routes in `routes/mod.rs`.
2. [ ] Router test: `/nl`, `/sitemap.xml` and `/robots.txt` answer with the content security policy.
3. [ ] `web/public/landing.css`: the pages' look (dark, honey gold, right to left aware).
4. [ ] `i18n.svelte.ts`: read `?lang=` at start (vitest first), store it and drop it from the address.
5. [ ] `npm run build`, commit the rebuilt `static/`.
6. [ ] `docs/improvement-ideas.md`: mark US-227 done; document the pages in `pages/docs/`.
7. [ ] Run fmt, clippy, the Rust tests and the frontend checks; open the pull request with auto-merge.
