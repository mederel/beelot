# Track my mistakes over time (US-243, #569)

## Intent

A learner who plays solo against bots wants to know whether they improve. The review (US-067) already marks the cards
that cost the team ten points or more, but only for the round on screen, and nothing is kept. This story keeps them
and shows the trend on the statistics page.

## Goals

- The statistics of a signed-in player show the costly cards per analysed round, per week, as a chart, and the kind of
  mistake they make most often.
- Every finished solo round of a signed-in player is analysed, whether or not they open the review, so the trend is
  not biased towards the rounds they chose to review.
- The data belongs to the account: it is in the data download (US-082) and goes with the account (US-081).
- Texts in every UI language; layout checks for the page.

## Non-goals and anti-goals

- No comparison with other players (out of scope in the story).
- No new classification of plays: a "kind" is a hint reason that already exists and is already translated.
- Analysis must never slow a table down or starve the interactive analysis and hints: a trend that costs the players
  a laggy game is a failure.
- Online games, guests and bots' cards are never analysed or stored.

## Approaches

Kind of mistake: (A) the hint reason of the better card (chosen: reuses `CardReason` and its translations, and tells the
player what to look for); (B) a new classification of plays (precise, but a new engine and vocabulary to get wrong);
(C) the trick position only (trivial, says little).

When to analyse: (A) in the table task at the end of the round (rejected: a 4 s solve competes with play); (B) a bounded
background worker (chosen); (C) a persistent job table (survives restarts, but machinery for little gain).

## Design

**Trigger.** When a solo round of a table with a signed-in human ends, the server takes the `ReviewInput` and offers it
to the worker with the player's account id. The offer never waits: the queue is bounded (say 32) and a full queue drops
the round, with a `warn` log. Rounds queued at a restart are lost; that is accepted for statistics.

**Worker.** One task reads the queue. It takes a permit from its own gate (`limits.max_concurrent_mistake_solves`,
default 1), separate from `SolverGate`, so the interactive analysis and hints are never starved, and solves off the
async threads (`blocking`) with the same 4 s budget as the review. When the server is busy the worker simply waits: the
bot-load scaling (US-257) already tells how loaded the server is, and a late trend point costs nothing.

**Kind.** `costly_cards` gains the reason of the better card: the card hint engine's `card_reason` evaluated on the
player's view at that point of the round (the same reconstruction `play_reasons` does for bots), exposed as a
`reason: CardReason` on each costly card. The review API keeps its shape; the field is additive.

**Storage.** Migration `0019_mistake_round.sql`:
- `mistake_round(id, account_id → account ON DELETE CASCADE, variant, played_at, complete BOOL,
  costly_count INT)`, one row per analysed round, indexed on `(account_id, played_at)`;
- `mistake_card(round_id → mistake_round ON DELETE CASCADE, trick, position, points_lost, reason)`, one row per costly
  card.
A round is stored even with zero costly cards (it is the denominator of the rate). `complete = false` rows (budget
spent) are stored and counted, and the page says how many rounds were partly analysed.

**API.** `GET /api/statistics` gains `mistakes`: `{ weeks: [{ week, rounds, costly, pointsLost }], kinds: [{ reason,
count }], analysedRounds }`, aggregated in SQL by ISO week over the last 26 weeks. Guests keep getting `sign-in-required`.
The week is the Monday's date, in UTC.

**Export and deletion.** The export gains `mistakeRounds` (date, variant, costly cards with trick, position, points
lost and reason). Deletion needs no code: the foreign keys cascade, and a test proves it. The privacy page lists the new
data (purpose: show the learner's progress; legal basis as for statistics) in every language it exists in.

**UI.** `Stats.svelte` gets a "My mistakes" section: an SVG line chart of costly cards per round by week (accessible
name and a data table alternative), a list of the most frequent kinds with counts, and an empty state ("Play a few solo
rounds and your progress appears here"). Reasons reuse the hint texts' keys; new texts go through `t()` in all of
`ar bg de el fr hr hy it nl`. No inline style: `style:` directives only. The chart is not drawn under three weeks of data;
a list of the weeks is shown instead.

## Constraints

CSP forbids inline script and style. Statistics stay computed on demand. Nothing about other players is read.
`Cargo.lock` unchanged unless a dependency is added (none planned).

## Left to the builder

The queue size and the exact hook point at the end of a round (the table task or the `MatchSink` neighbourhood, whichever
has the account ids and the review input without holding the table); chart geometry; the exact reason wording of the
chart's legend.

## Tests

Table/game: the better card's reason on a known costly deal. Server: worker stores rows and drops on a full queue;
export contains the rounds; account deletion removes them (MariaDB, Testcontainers); statistics aggregate by week.
Web: unit tests of the chart's scaling and empty states; `e2e/key-screens.spec.ts` gains the section (device matrix).
Translations of the new texts in `ar bg de el hy it` need native review, as for earlier stories.
