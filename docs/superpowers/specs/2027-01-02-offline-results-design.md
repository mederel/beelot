# Offline results stay out of ratings (US-305)

Date: 2027-01-02. Issue #833. Decision: ADR-009 (a game played offline never counts towards ratings, tournaments or the
daily deal).

## What already holds

- A solo or pass-and-play game is stored with `Mode::Solo`. `history::rated::is_rated` counts only `Mode::Public`
  matches between humans, so a Solo match never moves a rating or the leaderboards (`crates/beelot-server/src/history/rated.rs`).
- The daily deal is separate from solo play (`tables/daily.rs`) and a local table never starts one.
- The device crate (`beelot-device`, US-303) has no network crate (its purity test), so an offline game cannot send a
  result in this phase.

## Design

- A unit test names the case from the story: a Solo match with four humans is not rated.
- Ignoring offline results on the server if they are ever uploaded is not built now: no upload exists, and ADR-009 says
  a revisit is needed before offline results count anywhere. The server already refuses to rate them.

## Not claimed

- A route-level test that `/api/ratings`, the leaderboard and the daily deal ignore an offline match needs MariaDB
  (Docker), which this container does not run. It is left for CI's `rust-test` job to cover with existing tests.
