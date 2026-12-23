# Marketing surfaces: the landings and the GitHub Pages site (US-282, #727)

Status: implementation spec for story 23.7.1. Program context: `2026-12-19-complete-experience-remake-design.md` (section 9, Phase 23.7).

## Goal

A visitor who lands on either public origin sees the game, its game choices, and a direct way to deal a first card in their own language, without an account. Each origin publishes only its own marketing and docs, with its own canonicals, reciprocal `hreflang`, sitemap and `robots.txt`.

## What already exists

- The server's ten language landings (`/{code}`, `routes/landing.rs`): scriptless HTML, title, description, canonical, `hreflang` to all ten plus `x-default`, Open Graph and Twitter tags, a "Play now" link to `/play/bot?lang={code}`, three text sections and a language footer. `/sitemap.xml` and `/robots.txt` already exist.
- The GitHub Pages site (`pages/index.html`, trilingual EN, FR, NL): hero, play, bots, friends, learn, data, platforms, host, final call to action, footer.

## What this story adds

Server landings (all ten languages, from the one `LANDINGS` content model):

1. A **game choices** list: the game names the app offers, in a `<ul>` under a translated heading. Names are proper nouns and are not translated.
2. A **host band** after the sections: a translated heading and sentence about running one's own table, with a link to the hosting guide on the Pages site.
3. A **footer** with translated links to the source code and to the releases on GitHub, next to the language links.

GitHub Pages:

4. The play band gets the same game list (EN, FR, NL), so the game library shows on the page before the host band.

Unchanged: the scriptless rule (no `<script>`, no inline style), the CSP, the link to `/play/bot?lang=…`, the canonical and `hreflang` rules, the sitemap and robots. Invites and `/play/now` belong to US-283.

## Decisions

- The landing CSS stays Honey Night, not the Club palette. The Club colours come from US-281 (#750), which is not merged yet. Once it is, the marketing pages can take them in a follow-up. This story does not change the palette.
- No new tracking, no new cookie, no third party. The footer links are plain GitHub links.
- The game list is a static list, not a choice that changes the deal. The deal stays with `/play/bot?lang=…`.

## Tests

- Unit tests in `routes/landing.rs`: every page has the game list (one item per game), the host band with its absolute hosting-guide link, and the footer's source and releases links; the links are absolute `https://github.com/mederel/beelot…` or the Pages origin; still no script and no inline style.
- The existing tests (hreflang completeness and reciprocity, sitemap, robots, CSP, play link) keep passing.
- `frontend-tests/site.test.cjs` keeps passing: the new Pages links use targets it already allows.

## Not done here

- Screenshots for the store and the marketing pages from the real app: they need the CI screenshot artifacts, which this container can download only for the hosts the network policy allows.
- Lighthouse and the layout device matrix on the landings: not run in this container.
