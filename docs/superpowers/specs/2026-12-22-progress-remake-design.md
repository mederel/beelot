# Progress: Overview, Rankings and Matches, with replay of past matches (US-276, #721)

**Status:** approved on 2026-12-22.

## Intent
A player follows their progress in one place and can go back over the cards of a finished match. Guests are never walled off
from what is public.

## Goals
- `/stats` is Overview, `/stats?panel=matches` is Matches, `/leaderboard` is Rankings; one switch moves between them.
- Every finished match of a signed-in player keeps the cards of its rounds, for review and replay.
- Fix: the Coiffeur ranking always fails (the server refuses the variant); Klaberjass matches never appear in recent matches.

## Non-goals and anti-goals
- Account and settings (US-277). Rating or storing anything for guests.
- Replaying matches finished before this ships: their cards were never kept.
- A new route per match, or cards visible to anyone who did not hold a seat in that match.

## Approaches
1. Score sheet only, from what is already stored: no new personal data, but no card replay. Not chosen.
2. **Store every hand** (chosen by the user): card replay, at the price of a migration, retention, export, deletion and new
   privacy text.
3. Keep hands in the browser only: no server data, but nothing follows the account to another device.

## Delivery: two pull requests
1. **The Progress views** (`Part of #721`): addresses, switch, the three views, states, the two fixes, and the score sheet of
   a match (round by round: taker, trump, contract, points). It can merge without waiting for legal text.
2. **Hands and replay** (`Closes #721`): storage, replay, export, deletion, retention and the privacy policy.

## Progress views (pull request 1)
- `/stats?panel=matches` is read like the Tables panels; an unknown value is Overview. `/leaderboard` belongs to the Progress
  tab, no longer to Daily.
- Overview keeps its sections and shows the last five matches with a link to Matches.
- Matches lists the last 20 as cards that fit a phone: result, variant, difficulty, score, date; each opens its score sheet,
  loaded on demand by `GET /api/matches/{id}` (404 unless the account held a seat). The recent matches gain their `id`;
  existing fields are unchanged.
- Rankings takes the variants from the catalogue, drops late answers when the choice changes quickly, and says why
  Differenzler has none (it is never rated).
- Guests: Rankings and Daily are open; Overview and Matches offer sign-in inline, with links to both.
- Loading, empty, guest, offline, and error with Retry on each view; a failed ratings request says so.

## Hands and replay (pull request 2)
- **What is kept:** for each round of a match with at least one signed-in player: the tricks in play order with the seat of
  each card and the trick's winner, the trump (the mode of each trick in Coiffeur), the taker and the direction of play. No
  names, accounts or addresses: the seats are those of the match already stored.
- **All eleven variants** replay: the stepper shows stored cards and winners, so it needs no rules engine. **What if?** stays
  on the four variants the engine can replay (Classic, Contrée, Bela, Bulgarian).
- **Where:** a new table, one row per round, deleted with its match. The table's saved state carries the finished rounds'
  tricks, so that a restart in mid-match loses none; older saved tables load without them.
- **Who:** only an account that held a seat: `GET /api/matches/{id}/rounds/{round}`, not cached. It reuses the shared-hand
  stepper. No Share of a past round in this story.
- **Retention (proposal):** 90 days, like shared hands, purged by the nightly job; the score sheet stays. Deleted at once when
  the last account of the match is deleted.
- **Export:** "Download my data" includes the hands of the player's matches.
- **Privacy policy:** a new paragraph, export line and retention line in English, French and Dutch, with a new version date.
  The text is drafted with the code and **the user reviews it before the pull request merges**: auto-merge stays off on this
  one.

Proposed English text: "The cards of your matches: for each round of a finished match you played while signed in, the cards
dealt and played, so that you can replay it. Every player of the match can see them. Legal basis: the contract. They are
deleted after 90 days, and at once when no account is left in the match."

## Constraints
Existing API fields, routes and saves stay compatible; every text through `t()` in all dictionaries; size and Lighthouse
budgets checked; CSS has little headroom, so shared styles are reused.

## Tests
Guest, signed-in, empty and offline states of each view; layout matrix, large text, RTL and long names; server tests for
the seat check, export, deletion and purge; a hand stored and replayed for two, three and four seats.

## Left to the builder
Component and table names, the card layout of a match, paging of the request.
