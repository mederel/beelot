# Design: hidden playing styles for the bots (US-239)

Issue: [#565](https://github.com/mederel/beelot/issues/565). Source: `docs/improvement-ideas.md`, "Improve the bots".

## Intent

The bots at a table should not all feel the same. A bot's style must not become predictable after a few games, and the
player is told nothing about it: it shows only in how the bot bids and plays.

## Goals

- Each bot of a match has a style: cautious, balanced or aggressive. It changes the bid threshold, the coinche decision
  and the risk taken in card play.
- The style is drawn at random when the match starts and stays for that match.
- Each style is credible: none is much weaker than balanced (see "Measuring").

## Non-goals

- Styles chosen by the player.
- Styles outside Classic Belote (Moroccan options included) and Contrée. Every other variant plays balanced.
- Styles for hints, the post-hand review and the what-if replay: they stay balanced.
- Styles in tutorial tables (lessons and the free game).

## Anti-goals

- A style tied to a bot's name, avatar or seat.
- Anything that tells the style: no label, no line, no field in any API response or event stream.
- An aggressive bot that looks careless, or a balanced bot that plays differently from today's.

## Changes to the story

Decided by the user, to be written back to #565:

- "Each bot character has a style" becomes "each bot of a match has a style".
- "visible in the bot's profile or lines" and "Texts in every UI language" are dropped. There is no frontend change.

## Approaches

| Approach | For | Against |
| -------- | --- | ------- |
| **A. Style as settings of the existing bots** (chosen) | Changes the real decisions, rollouts included; each number can be tuned in the arena | Touches bidding and card-play code |
| B. A layer that nudges the balanced bot's decision | Small; bots untouched | Cannot tell a marginal hand from a clear one, does little for coinche or play, likely weak |
| C. Style carried in the views the bots receive | No per-seat bot selection | Mixes temperament into game data; far more code for the behaviour of A |

## Design

### The style (`beelot-game`)

A `Style` (`Cautious`, `Balanced`, `Aggressive`) sets a few numbers. `RuleBasedStrategy` and `SamplingStrategy` take
one; `strategies` gives the shared strategy of a (difficulty, style). `Balanced` is today's bot, decision for decision.

| Number | Where | Cautious | Balanced | Aggressive |
| ------ | ----- | -------- | -------- | ---------- |
| Classic taking threshold | rules | 7 | 6 | 5 |
| Contrée margin, suit / all and no trumps | rules | 20 / 30 | 15 / 25 | 10 / 20 |
| Rollout bid margin | Challenging, Contrée | 24 | 12 | 0 |
| Coinche margin | both | +4 | −4 | −12 |
| Trick value below which the jack and nine of trumps are kept | rules play | 20 | 15 | 10 |
| Risk weight λ | Challenging search | −0.15 | 0 | +0.15 |

These are starting values; the arena fixes the final ones.

Risk in the search: a card is ranked by the mean of its sampled scores plus λ times their standard deviation, so a
cautious bot prefers the steadier card and an aggressive one the swingier. With λ = 0 the ranking is today's, computed
as today.

`SamplingStrategy` therefore holds two rule sets: the styled one for the bot's own calls, coinche and play before the
third trick, and the balanced one for the players inside the bid rollouts. The style moves only the bot's own margin.

### The table (`beelot-table`)

- The `MatchBegan` and `Rematched` events carry a new `style_seed` (`serde(default)`, so old logs load). It is drawn
  from its own source in `TableSetup`, so it does not shift the deals: the operating system's generator in production.
- The style of each of the four seats comes from that seed, each seat drawn on its own with equal chances. Two or three
  bots may share a style, so spotting some says nothing about the rest.
- A rematch draws again. A human's seat taken over by a bot uses the seat's style.
- Replaying the events gives the same styles, so a restart does not change them. A log without `style_seed` plays
  balanced.
- Everyone meets the same styles on the daily deal: its style seed is a keyed hash of the date with the server's daily
  secret, as the deal seed is (`tables/daily.rs`), under a label of its own. It is not computed from the deal seed.
- `drive_bots` picks the strategy by seat, and the balanced one whenever the variant is not Classic or Contrée: the
  numbers above are also read by other variants' bidding and play, so the table must not rely on them staying apart. A strategy set with `with_strategy` (tutorials, tests) still wins for every
  seat. `strategy()` and `needs_blocking_bot` keep describing the difficulty.
- The style seed is never derived from the deal seed and never leaves the server. Snapshots have no field for it. The
  event stream (`tables/stream.rs`, `body_of`) serializes `MatchBegan` and `Rematched` as they are, minus a list of
  private fields: the style seed joins that list, with a test.

## Measuring

New arena bots: `cautious`, `aggressive` (rules, against `current`) and `challenging-cautious`,
`challenging-aggressive` (against `challenging`), in Classic and Contrée.

- **Not much weaker:** against its balanced bot, the lower bound of the 95% interval of each styled bot's point
  difference per deal is above −10, over 10,000 duplicate pairs for the rules and 600 for Challenging.
- **Distinct:** the aggressive bot takes at least 10% more contracts than balanced and the cautious one at least 10%
  fewer. Coinches taken move the same way in Contrée.

The results are recorded in this document. If risk in play has no measurable effect, say so there; the bidding and
coinche numbers carry the styles.

## Testing

- Balanced gives today's decisions: the existing bot tests and the fixture replay pass unchanged.
- One test per number: a hand where the three styles differ.
- Table: styles are stable within a match, redrawn on a rematch, identical after a replay, identical for two tables of
  the same day, balanced for a log without `style_seed`, with `with_strategy` and in another variant. No snapshot or
  stream message carries the style seed.

## Left to the builder

Names and types in the code, how the strategies are shared, and the final numbers within the "Measuring" limits.
Docs: the arena page (`pages/docs/`) lists the new bots, and `docs/improvement-ideas.md` marks the item done.
