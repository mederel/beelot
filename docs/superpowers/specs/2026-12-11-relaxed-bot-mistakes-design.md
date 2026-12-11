# Design: human-like mistakes of the Relaxed bots (US-240)

Issue: [#566](https://github.com/mederel/beelot/issues/566). Source: `docs/improvement-ideas.md`, "Improve the bots", item 5.

## Intent

A learner should be able to spot, in their own play, the mistakes they see the Relaxed bots make. So the bots err in a
small set of typical, named ways, never at random, and the round review says which mistake a bot made and why it was
one. The mistake is recorded when the bot makes it, so the review states what happened and never guesses.

## Goals

- A Relaxed bot makes one of five named mistakes at a set rate (1 eligible move in 6 at the start, tuned in the arena).
- A mistake is a legal move, deterministic for a given match (same seed, same situation, same mistake), and different
  from what the bot would have played without it.
- The mistake is recorded with the move. The round review names it and explains it, in every UI language.
- The Challenging bot, hints, the review's own analysis and tutorial tables never make mistakes. The arena shows the gap
  between the levels.

## Non-goals

- Mistakes at the Challenging level (the story's out of scope).
- Mistakes outside Classic Belote and Contrée: every other variant plays as today, as for the styles (US-239).
- Telling the player a mistake is coming, or marking it while the round is played: the review is where it shows.
- Tracking the learner's own mistakes (US-243).
- A setting to turn the mistakes off. They are part of the Relaxed level.

## Anti-goals

- A mistake that is only noise: a random or illegal card, or one a human would not make.
- Mistakes so frequent that the Relaxed bots are not worth playing with, or so rare nobody meets them. The arena sets
  the rate (see "Measuring").
- A review line that names a mistake the bot did not make, or explains it in terms the bot's own view could not know.
- Any change to the decisions of the Relaxed bot without mistakes, of the styles (US-239) or of the Challenging bot.

## The five mistakes

Each mistake is one rule of the bot switched off for one move, so the explanation is exactly the rule that was skipped.

| Code | Where | What the bot does | What the review explains |
| ---- | ----- | ----------------- | ------------------------ |
| `FORGOT_TRUMP_COUNT` | lead | Ignores which trumps are still out: leads a trump when the opponents hold none (skips `opponents_may_hold_trumps`), or stops drawing trumps while they still hold some. | Count the trumps: the opponents had / had no trumps left. |
| `TRUMPED_PARTNER` | follow | Spends a trump on a trick its partner already holds (skips the `partner_wins` check). | The trick was already your partner's; keep your trump. |
| `UNPROTECTED_TEN` | lead | Leads a ten whose ace is not yet played (skips `ten_without_ace`). | An unprotected ten is the ace's to take. |
| `HELD_BACK_POINTS` | follow | Plays low on a trick its partner will win, instead of giving points. | Feed your partner's trick with points. |
| `BID_TOO_HIGH` | auction | Bids or takes with a lower margin than its estimate (10 to 20 points under, by the draw). | The hand was worth less than the bid; count before bidding. |

A mistake counts only if the move it gives differs from the move the bot would have made and is legal; otherwise the
move is made and nothing is recorded. Of the mistakes possible at one move, one is chosen by the draw. At most one
mistake per move.

## Approaches

| Approach | For | Against |
| -------- | --- | ------- |
| **A. A wrapper around the Relaxed bot, one switch per mistake** (chosen) | Relaxed without mistakes stays exactly today's bot; each mistake is one named rule; the wrapper returns the code with the move | The rule-based bot gets one small switch per mistake |
| B. Mistakes inline in `rule_based.rs` | No switches | Recording has to be threaded through `lead`, `follow` and the auction code, which return only a card or decision; tangles the rules with the mistakes; risks the balanced bot's decisions |
| C. Detect the mistake afterwards in the review | No state | Ruled out by the user: it can blame a bot for a mistake it did not make |

## Design

### The bot (`beelot-game`)

- `Mistake` (new `bot/mistake.rs`): the five codes, serialized `SCREAMING_SNAKE_CASE` like `CardReason`. `RuleBasedStrategy`
  gets a way to play a move with one mistake's rule switched off (`with_mistake`, as `with_style` exists), not stored: the
  wrapper builds the variant for the one move.
- `MistakeStrategy` wraps a Relaxed `RuleBasedStrategy`, in its style. It implements `BotStrategy` and adds
  `decide_auction_noted` and `choose_card_noted`, which return the decision or card with `Option<Mistake>`. The plain
  `decide_auction` and `choose_card` return the same without the note, so every other caller is unchanged.
- The draw: a `SplitMix64` seeded from the match's style seed, the seat, the round number and the index of the move in
  the round. One draw decides whether this move errs (1 in 6) and, if several mistakes are possible, which.
- `strategies::mistaken(style)` gives the shared wrapper of a style, next to `styled`.

### The table (`beelot-table`)

- `Event::Called` and `Event::CardPlayed` get `mistake: Option<Mistake>`, with `#[serde(default)]` and skipped when
  absent, so recorded events still read. Only a Relaxed bot's move in Classic Belote or Contrée can carry one.
- `Table::bot_strategy` stays the plain strategy; a new path in the bot-turn loops (`table.rs`, around the two
  `emit` calls of the bot turns) calls the noted methods when the table is Relaxed and has a style seed, and puts the
  note in the event. A table without a style seed (matches from before US-239, tests) plays no mistakes.
- The table keeps the round's mistakes, rebuilt from the events like the tricks: for a card, its trick and position; for
  the auction, the call's index. `ReviewInput` gets them.

### The review (`beelot-server`, frontend)

- A new endpoint `GET /api/tables/{id}/mistakes`, answered at once like `explanations`: for the finished round, a list of
  `{ code, seat, trick, position }` (`trick` and `position` absent for a bid). The contract test and its documented
  schema are updated.
- `RoundReview.svelte` shows, next to the card or bid, "North's mistake: <name>" with the explanation of the table above.
  Every text goes through `t()` with French and Dutch (`fr.ts`, `nl.ts`); the layout checks (`e2e/key-screens.spec.ts`,
  `e2e/extremes.spec.ts`) gain the review with a mistake. `static/` is rebuilt and committed.
- A mistake by the learner's partner and by an opponent are named alike, from the learner's point of view ("your
  partner", "an opponent").

### Measuring (arena)

The arena bot `relaxed-mistakes` is the Relaxed bot making its mistakes; each move draws its seed from the arena's
generator. Seed 1, announcements on.

| Rate (1 move in …) | Classic, points per deal vs `current` | Contrée, points per deal vs `current` |
| ------------------ | ------------------------------------- | ------------------------------------- |
| 6 (chosen)         | −4.57 ± 0.71                          | −4.80 ± 1.60                          |
| 4                  | −7.51 ± 0.84                          | −6.78 ± 1.87                          |
| 3                  | −8.88 ± 0.93                          | −11.19 ± 2.10                         |

10,000 duplicate deal pairs each. At 1 in 6 the mistakes cost about 3% of a deal and `relaxed-mistakes` still wins
46.7% (Classic) and 47.0% (Contrée) of the matches against the bot without them: credible, not unplayable.

The level gap (120 duplicate deal pairs, the Challenging bot's search being slow): `challenging` against `current`
+18.2 ± 8.0 (Classic) and +42.9 ± 20.8 (Contrée); against `relaxed-mistakes` +21.9 ± 8.9 and +43.4 ± 23.7. The gap
does not shrink; in Contrée the difference is inside the noise.

How often a player meets them, over 300 solo Classic rounds against three Relaxed bots (the human takes the upturned
suit, so no bot bids): `HELD_BACK_POINTS` 38, `UNPROTECTED_TEN` 38, `TRUMPED_PARTNER` 20, `FORGOT_TRUMP_COUNT` 14; about
one mistake every three rounds. `FORGOT_TRUMP_COUNT` is the rarest, one round in twenty, because only a declaring bot
that leads with a master trump can make it. Raising the rate would make the bot much weaker without making that one
more common, so the rate stays at 1 in 6 and widening what each mistake covers is left for a later story.

## Constraints

- Players are never told a mistake is coming; the style stays hidden (US-239).
- The explanation of a mistake uses only what the bot's own view knew at that move.
- Events stay backward compatible; no migration.
- `static/` is generated: rebuilt, never edited by hand.

## Left to the builder

- The exact eligibility test of each mistake (for example, when "stops drawing trumps" applies) and the 10-to-20 draw of
  `BID_TOO_HIGH`: my calls, to be tuned in the arena.
- Whether the draw's move index counts bids and cards together. My call: per round, all of the seat's moves.
- Wording of the French and Dutch texts, which await a native review as for the other texts.
- Where the mistake sits in the review layout, within the checks above.
