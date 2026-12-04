# Seasonal leaderboards implementation plan (US-230)

Spec: `docs/superpowers/specs/2026-12-04-seasonal-leaderboards-design.md`.

1. [x] `season.rs`: `Season` (of, start, end, id, parse) with its tests first, including the boundaries.
2. [x] `top_cache.rs`: keys as strings, `invalidate_all`.
3. [x] Migration `0013_season_rating.sql`; `db/ratings.rs`: season find, save, top, listed-above, seasons.
4. [x] `history/rated.rs`: rate both scopes in the match's transaction; database tests in `tests/seasons.rs`.
5. [x] `routes/leaderboard.rs`: the `season` parameter and `/api/leaderboard/seasons`.
6. [x] `Leaderboard.svelte`: the season choice; texts in every language; the e2e mocks.
7. [x] `npm run build`, commit `static/`; the docs (`pages/docs/`, `docs/improvement-ideas.md`).
8. [x] fmt, clippy, tests, frontend checks; open the pull request with auto-merge.
