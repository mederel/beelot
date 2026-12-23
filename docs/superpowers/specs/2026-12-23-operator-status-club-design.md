# Operator status in the Club look (US-285)

Issue #730, Phase 23.8.2. Parent design: `2026-12-19-complete-experience-remake-design.md` (sections 7 and "Docs and operator status").

## Goal

`/admin/status` is read at a glance by the operator on a phone or a laptop. It keeps the same security and the same figures, and gets a clear
layout in the Club palette.

## Scope

- Serve `/operator.css`, a stylesheet bundled into the server binary (`include_str!`), with no external fonts or requests. It uses the
  Club colours (paper `#f5f0e6`, club green `#0e4f41`, honey `#f2b84b`, ink `#17231f`) and the system UI font stack, so no font file is added.
- The sign-in page and the status page both link `/operator.css`.
- The status page shows health cards (version, running time, database, connected players), the Local, Private and Public tables in a
  table, the reconnection figures in cards, and the recent warnings and errors in a table with `overflow-x` on narrow screens.
- No inline `style` attribute and no script, as before. `noindex`, `no-store`, bearer or 30-minute cookie, rate limits, the 404 when
  unconfigured, and escaping of log messages are unchanged.

## Decisions

- The page stays English only and server-rendered. It is not part of the SPA, so its text does not go through the SPA `t()` catalogue. Say
  so if the operator page should be translated later.
- `/operator.css` is public: it holds no figures or secrets, and a public stylesheet lets the sign-in form look right too.
- Light colours only. A Night scheme for the operator page is a later story.

## Out of scope

The SPA, the docs site, and any new figures.

## Tests

- Existing admin tests keep passing (figures present, token not echoed, cookie and rate-limit behaviour).
- New: `/operator.css` answers `text/css` with the cache header and contains no `@import` or `url(http`.
- New: the sign-in page and the status page link `/operator.css`, and the status page keeps `noindex` and `no-store`.
