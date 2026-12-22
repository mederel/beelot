# Learn: lessons and rules in one utility, offline (US-275, #720)

## Intent
A player learns a game and checks a rule in one place, also without a connection.

## Approaches
1. **`/rules` as its own page beside `/tutorial`, variants by `?game=<slug>`** (chosen): follows the `?panel=` pattern and
   needs no compatibility release.
2. A path per variant (`/rules/schieber`): cleaner address, but a new canonical route needs an alias release first.
3. Running the lessons in the browser so they work offline: an engine port, out of scope. The lesson list and progress open
   offline; the Start buttons are disabled and say why.

## Design
- `/tutorial` and `/rules` share a Lessons | Rules switch. The routed help sheet over Home is gone.
- `/rules` shows a search field, the eleven variants and one variant's rules: `?game=<slug>`, else the last game set up.
- Search matches names, summaries, regions, tags and the rule text in the reader's language, ignoring case and accents.
- Each variant lists its own sections (the existing texts, so their translations carry over) and its card orders: 32-card
  Belote orders, with no-trump and all-trump orders for Contrée, Bulgarian and Bazar Blot (no trumps only); 36-card Jass
  orders for Schieber, Coiffeur and Differenzler, with Undenufe for the first two.
- Table Help stays a sheet: the rule of the current turn, then the current variant (play section first), a link to all rules.
- Offline: opening a table, join, friend or shared-hand address without a connection shows an offline page. It is decided on
  arrival only: a table already open is never replaced. The offline and 404 pages offer Play, Learn, Docs and Retry; Docs
  falls back to the project's repository when the server cannot be asked.
- The service worker already precaches every built chunk; a test pins Learn and Rules in that list.

## Tests
Model (eleven variants), components, service worker, e2e offline journeys from a cold load, layout checks.

## Non-goals
The docs site (US-284). Offline lessons.
