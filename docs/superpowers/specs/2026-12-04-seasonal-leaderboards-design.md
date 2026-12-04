# Seasonal leaderboards (US-230)

Issue #556. A rated player can compete from a fresh start each season and see who is best this season. The all-time
ranking stays.

## Seasons

- A season is a **calendar quarter in UTC**: `2026-Q4` runs from 2026-10-01 00:00:00 up to, and excluding, 2027-01-01
  00:00:00. Seasons follow one another with no gap and no overlap (`season.rs`, a pure module).
- A match belongs to the season of its **end time** (`ended_at`). A match that starts in one season and ends in the next
  counts in the next one, as a whole: a match is never split, and every player of the match gets it in the same season.
- Seasons are not configured or stored: the season of an instant is computed. Past seasons are the ones that hold ratings.

## Rating

- Each season has its own Glicko-2 rating per account and variant, in a new table `season_rating`
  (`account_id, season, variant, rating, deviation, volatility, matches, updated_at`). A player's first match of a season
  starts from a new player's rating (1500, deviation 350), which is the fresh start; the all-time `rating` and
  `rating_history` are unchanged and keep being updated by the same matches.
- In a seasonal rating the opposing team is made of the opponents' *seasonal* ratings, like the all-time one is made of
  theirs. The same rules decide which matches are rated (`is_rated`), and a guest keeps no rating.
- No backfill: seasons start counting with the first rated match after the release (the earlier matches are in the
  all-time rating only). A season's final standings stay as they are once it ends.
- Listed on a seasonal board: at least `MIN_MATCHES` (10) matches **in the season**, not hidden, top 50, like the all-time board.

## API

- `GET /api/leaderboard?variant=V&season=S`: `S` is `all` (default, as before), `current`, or a season id. The answer gains
  `season` (`"all"` or the id). An unknown season is a bad request. `mine` is the player's rating and rank in that scope.
- `GET /api/leaderboard/seasons`: `{ "current": "2026-Q4", "seasons": ["2026-Q4", "2026-Q3"] }`, newest first, the current
  one always included and the others only if somebody was rated in them.
- Both are cached like the leaderboard (US-182); the cache is keyed per season and variant. Hiding oneself clears them all.

## Page

- The leaderboard page gets a season choice above the variants: the current season (default), the past ones and "All time".
  The texts are in every language.
- The note under the board says which scope it shows.

## Out of scope

Prizes and badges, a season reset of the all-time rating, backfilling past matches.

## Tests

- `season.rs`: the first and last instant of each quarter, the year's end, parsing, a match straddling two seasons.
- `rated.rs` and `tests/seasons.rs` (database): a match rates both scopes; a match ending at the boundary goes to the new
  season; a new season starts again at 1500 while the all-time rating goes on; the boards of two seasons are separate.
- Layout: the leaderboard page with seasons, in the default language and in Arabic.
