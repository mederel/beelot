# Seasonal leaderboards implementation plan (US-230)

Spec: `docs/superpowers/specs/2026-12-05-seasonal-leaderboards-design.md`.

1. [x] `season.rs`: `Season` (quarter of an instant, start, end, next, name and parsing), with its unit tests first.
2. [x] Migration `0014_season_rating.sql`.
3. [x] `db/ratings.rs`: find, save, top, rank and list the seasons of `season_rating`.
4. [x] `history/rated.rs`: update the season's rating with the all-time one, in the same transaction.
5. [x] `top_cache.rs`: string keys, so the current season's tops can be cached.
6. [x] `routes/leaderboard.rs`: the `season` parameter, `season` and `seasons` in the answer, invalidation when hiding.
7. [x] `tests/leaderboard.rs`: boundaries, straddling match, season ranking, bad names, index.
8. [x] `Leaderboard.svelte`: the *Ranking* switch and the note; the four texts in every language; component and layout tests.
9. [x] `npm run build`, commit the rebuilt `static/`.
10. [x] `docs/improvement-ideas.md`: mark seasons done.
11. [x] Run fmt, clippy, the Rust tests and the frontend checks.
