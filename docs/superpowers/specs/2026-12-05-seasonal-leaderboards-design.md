# Seasonal leaderboards (US-230)

Issue #556. A rated player can compete again from a fresh start each season and see who is best this season, while the
all-time ranking stays.

## Seasons

- A season is a **calendar quarter in UTC**, named `2026-Q4`: it starts at 00:00 UTC on 1 January, 1 April, 1 July or
  1 October and ends where the next one starts (the end instant belongs to the next season). The code is
  `season::Season`; no table lists seasons, so no job has to open or close one.
- A match belongs to the **season in which it ended** (`StoredMatch::ended_at`). A match that began in one season and ended in
  the next counts once, for the later one.

## Rating

- `season_rating` (migration 0014) holds one Glicko-2 rating per season, account and variant, with the same columns as
  `rating`. A player's first rated match of a season starts from a new player's rating (1500, deviation 350), which is the
  "fresh start"; their all-time rating is untouched.
- `history::rated::apply` updates both inside the transaction that stores the match: the all-time rating as before, and the
  season's. Each is computed against the opposing team's rating of the same kind (a team's seasonal rating is the mean of
  its players' seasonal ratings), so a seasonal ranking is "computed from the matches of the season, per variant, like" the
  all-time one. Which matches are rated does not change (US-068).
- No history is kept per season: `rating_history` stays the all-time curve.
- Seasons before this change have no seasonal rating: the all-time rating is not replayed into them.

## API

`GET /api/leaderboard?variant=…&season=…`, public like before. `season` is `all` (the default: the all-time ranking, as
before), `current`, or a season's name. A name that is not a season, or a season that has not begun, is a 400.

The answer gains `season` (`{id, startsAt, endsAt, current}`, `null` for all-time) and `seasons` (the current season, then
the past seasons in which a match was rated, newest first, the same shape). The rows, the 50 places, the ten-match minimum,
the tie ranks, the player's `mine` and the hidden flag work the same on a season, from `season_rating`.

Cache: the all-time top and the current season's top go through the `TopCache` of the leaderboard (US-182), the season's key
being `2026-Q4/CLASSIC`, so the registry of keys is now strings. A past season is final and is read from its index each time.
Hiding yourself invalidates the current season's cached tops as well.

## Page

The leaderboard page shows a *Ranking* switch above the list: **All time**, then the current season (marked) and the past ones.
Choosing a season loads its ranking and shows a note that a season is a quarter and starts afresh. The switch appears once the
server has answered. The four new texts go through `t()` in every language of the page.

## Out of scope

Prizes and badges (the story's own exclusion); carrying a season's final place into a profile; seasons for the daily deal.

## Tests

- `season.rs`: the quarter of an instant, the boundaries (last microsecond of a quarter, first of the next), the year turning,
  an instant in another offset, reading and refusing names.
- `tests/leaderboard.rs` (MariaDB): a match ending at 23:59:59 on 30 September and another at 00:00:00 on 1 October count for
  their own season, the second starts afresh while the all-time rating carries on; a season's ranking is its own, the list of
  seasons, `all`/`current`/a name give the right rows and bad names are refused; the season queries use their index.
- Component test: the page offers its seasons and asks the server for the one chosen. Layout (`e2e/key-screens.spec.ts`): the
  leaderboard with six seasons in the switch.
