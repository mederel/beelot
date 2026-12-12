# Design: coached lessons on bidding, Classic Belote then Contrée (US-244)

Issue: [#570](https://github.com/mederel/beelot/issues/570). Builds on the tutorial course (US-199, US-257); the auction coach
it adds is meant to be reused by US-258 (a winnable first free game).

## Intent

Bidding is the main barrier of Contrée. A newcomer opens the tutorial, picks a bidding lesson and sees one hand face up and
one decision to make: take, pass, bid, raise or coinche. The coach names the right call and says why; a wrong call is
refused with the reason it is not the one, as a wrong card is. A lesson takes about thirty seconds. It ends at the call:
the player does not play the round.

## Goals, non-goals

- Goals: six lessons, three on Classic Belote (take or pass on the upturned card) then three on Contrée (how high, support,
  coinche); every call explained, right or wrong; texts in the eight UI languages; the auction coach reusable by US-258.
- Non-goals: lessons on other variants; playing the round after the call (decided with the product owner: the lesson ends at
  the auction); a free game with a curated deal (US-258); enforcing calls outside the lessons.
- Anti-goal: a coach that disagrees with the hints or the bots. Reasons are derived from the bot's own evaluation.

## Approaches

- **A. A bidding lesson kind on the tutorial table (chosen).** Same table, coach and refusal path as the card lessons; the
  table opens in the auction from a fixed deal. Reasons derived in `beelot-game` next to `explain_card`.
- B. A client-only quiz screen. Cheap, but repeats the bidding rules in TypeScript, looks nothing like the card lessons and
  cannot serve US-258. Rejected.
- C. Hand-written reasons per lesson. Simpler first, but the coach could disagree with hints and bots; US-257 moved away from
  it. Rejected.

## The lessons

`Tutorial::Bidding { id }` joins `Lesson` and `Free`. A bidding lesson is data: the variant (Classic or Contrée), the dealer,
the four hands (eight cards each, so the deck's remaining cards are the other sixteen), the upturned card (Classic), the calls
the bots make before the player's turn (a script), and the call to coach. The player is seat 0; the dealer is chosen so the
player's turn comes after the scripted calls. Cards are given as codes, as in the card lessons.

| # | id | Variant | Situation | Coached call |
|---|----|---------|-----------|--------------|
| 1 | `take-the-card` | Classic | The upturned card is in a suit where the player holds the jack and the nine | take |
| 2 | `pass-weak-hand` | Classic | A weak hand, the upturned card helps nobody | pass |
| 3 | `second-round` | Classic | Everyone passed once; the player's best suit is another | take that suit |
| 4 | `how-high` | Contrée | A first bid, the hand's value fixes the height | bid at the hand's value |
| 5 | `support-partner` | Contrée | The partner bid a suit the player supports | raise it |
| 6 | `coinche` | Contrée | An opponent overbid and the hand beats the contract | coinche |

The exact deals are searched in the plan with the Challenging bot as the judge: the lesson's call must be the bot's call and
give the lesson's reason. A test pins that.

## Server

- `beelot-game`: `explain_call(view, call) -> CallExplanation { best, why, others }`, next to `explain_card`. `why` is the
  existing `AuctionReason` plus the codes "how high" and "support" need; each other legal call gets the first `WhyNotCall`
  that holds (for example: the hand is too weak for it, it overbids the partner, a better suit exists, the hand does not
  beat the contract, the hand is strong enough to take). The exact list is settled in the plan; it is a closed set of codes.
- `beelot-game`: a `BiddingState` constructor for a fixed deal in the auction (hands, upturned card, remaining deck,
  variant, dealer); today `preset` skips the auction. No new rules.
- `beelot-table`: `BiddingLesson` data and the scripted bots of the lessons' first calls, in `tutorial.rs`.
  `Table::tutorial` opens a bidding lesson in the auction. `Table::coach()` answers on the player's turn in the auction
  (the call, its reason, the other legal calls with their why-not). A legal call other than the coached one is refused with
  a `tutorial-call` conflict (message in `messages.rs`); illegal calls keep the normal refusal.
- A lesson is done when the player has made the coached call; the table then stops: bots do not call on, no card is played,
  `lessonDone` is true in the snapshot. Tutorial tables are not saved, counted, listed or rated, as before.
- Snapshot: `coach` gains an auction shape (`call`, `why`, `others` with `whyNot`) next to the card one; `progress` carries the
  lesson's number in the bidding list.

## Frontend

- `coach.ts`: the texts of the new reasons and why-nots, and `BID_LESSONS` (id, title, goal) in the server's order.
- `Tutorial.svelte`: a second section, "Bidding lessons", under the card course: Classic Belote lessons then Contrée,
  with progress kept by `markLessonDone`. Bidding lessons do not count for "tutorial seen" (US-104).
- `CoachPanel.svelte`: in the auction of a bidding lesson the panel shows the instruction ("Take the card"), its reason
  and, after a tap on another call, the why-not; the generic "Your call" text stays for the free game. A finished lesson
  offers the next bidding lesson, then a replay and back to the tutorial.
- Every text through `t()` with all eight languages (fr, nl, de, it, el, bg, hy, ar); no inline style or script; `static/`
  rebuilt and committed. Translations other than French and Dutch await native review, as for earlier stories.
- Layout checks: the tutorial page with the bidding section, and a bidding lesson's table, at the device matrix sizes
  including 375×667 (`e2e/key-screens.spec.ts`).

## Tests

- Game: `explain_call` agrees with `auction_hint` on the coached call; every legal call has an explanation.
- Table: each lesson's script is legal, the player's turn arrives with the coached call as the Challenging bot's choice and
  the lesson's reason; a wrong legal call is refused with `tutorial-call` and leaves the table unchanged; the coached call
  ends the lesson and stops the bots.
- Frontend: every new text exists in the eight languages; the panel renders the instruction, the reason and the why-not.

## Left to the builder

The deals and the final list of `WhyNotCall` codes; whether a lesson ever needs two coached calls (default: one); the exact
titles and goals of the lessons. If the table cannot open in the auction from a fixed deal without new rules, the plan's first
task stops the story to say so.
