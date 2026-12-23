# Progress remake (US-276) implementation plan

> Executed natively (superpowers:executing-plans); the user asked for no interruption until both pull requests.

**Spec:** docs/superpowers/specs/2026-12-22-progress-remake-design.md
**Constraints:** existing API fields, routes and saved tables stay compatible; `t()` in all dictionaries; budgets measured.
**Review focus:** another account asking for a match; an older saved table without tricks; a two-seat, three-seat and
36-card replay; a slow answer overtaking a newer choice; offline on each view.

## Pull request 1 (`Part of #721`)
- [x] Server: `COIFFEUR` ranking; Klaberjass in recent matches; `id` on recent matches; `GET /api/matches/{id}` (the score
  sheet: `{variant, rounds: [{taker: "us"|"them"|null, trump, contractValue, coinched, made, us, them, seats}]}`),
  404 without a seat. Tests in `tests/history.rs`, `tests/leaderboard.rs`, `history/statistics.rs`.
- [x] Routes: `/stats?panel=matches`; `/leaderboard` in the Progress tab; three-way `ProgressTabs`.
- [x] `MatchList.svelte` (cards and score sheet), Overview's last five, states, Rankings from the catalogue with a
  stale-answer guard. Component tests; e2e and layout checks updated.

## Pull request 2 (`Closes #721`, auto-merge off)
- [x] `beelot-table`: finished rounds keep their tricks (`serde(default)`).
- [x] Migration `0021_match_hand.sql` (one row per round, cascade); stored with the match; `GET
  /api/matches/{id}/rounds/{round}` and its `what-if`; deleted with the last account; purged after 90 days; in the export.
- [x] Replay in a sheet, reusing the shared-hand stepper for 2, 3 and 4 seats; "What if?" where the engine can replay.
- [x] Privacy policy in en, fr, nl with a new version; texts for the user's review in the pull request.
