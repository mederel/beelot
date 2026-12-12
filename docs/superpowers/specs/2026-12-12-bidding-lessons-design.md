# Design: coached lessons on bidding, Classic Belote then Contrée (US-244)

Issue: [#570](https://github.com/mederel/beelot/issues/570). Builds on the tutorial course (US-199, US-257); the auction coach
it adds is meant to be reused by US-258 (a winnable first free game).

## Intent

Bidding is the main barrier of Contrée. A newcomer opens the tutorial, picks a bidding lesson and sees one hand face up and
one decision to make: take, pass, bid, raise or coinche. The coach names the right call and says why; a wrong call is
refused with the reason it is not the one, as a wrong card is. The player does not play the round: once the auction is
over, four bots play it, the player's seat included, and the lesson shows what the bidding led to (the contract, the tricks,
the points, made or failed). The consequence of the bid is the second half of the lesson. A lesson takes about a minute.

## Goals, non-goals

- Goals: six lessons, three on Classic Belote (take or pass on the upturned card) then three on Contrée (how high, support,
  coinche); every call explained, right or wrong; texts in the eight UI languages; the auction coach reusable by US-258.
- Non-goals: lessons on other variants; the player playing the round (four bots play it for them, decided with the product owner); letting the
  player make a call other than the coached one (it is explained and refused, as a card is, so the simulated round is
  always the one the lesson was built for; my call, to be corrected if wanted); a free game with a curated deal (US-258); enforcing calls outside the lessons.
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
- After the coached call the table goes on by itself: the bots finish the auction (their calls scripted by the lesson, so
  the final contract is the lesson's) and then play the round, the player's seat included, with the Challenging strategy
  (the best play, so the outcome shows what the bid is worth, not a bot's mistakes). The table is seeded, so a lesson
  always plays the same round. The player has nothing to play: the table refuses their card and call actions in that
  stretch. When the round is scored the lesson is done (`lessonDone`) and the table stops before another deal.
  Tutorial tables are not saved, counted, listed or rated, as before.
- The outcome is part of the lesson's data and a test: each lesson names the contract that results and whether the
  contracting side makes it. The plan searches deals where the outcome teaches the point (a strong take succeeds, a
  well-judged coinche succeeds, and so on). If the Challenging bot's search is limited by time, the lesson's play uses a
  fixed sample count so the outcome does not depend on the machine; the plan checks the outcome is stable over repeated runs.
- Snapshot: while the bots play the round, the table shows the cards as in a normal solo round; `coach` gains an auction shape (`call`, `why`, `others` with `whyNot`) next to the card one; `progress` carries the
  lesson's number in the bidding list.

## Frontend

- `coach.ts`: the texts of the new reasons and why-nots, and `BID_LESSONS` (id, title, goal) in the server's order.
- `Tutorial.svelte`: a second section, "Bidding lessons", under the card course: Classic Belote lessons then Contrée,
  with progress kept by `markLessonDone`. Bidding lessons do not count for "tutorial seen" (US-104).
- `CoachPanel.svelte`: in the auction of a bidding lesson the panel shows the instruction ("Take the card"), its reason
  and, after a tap on another call, the why-not; the generic "Your call" text stays for the free game. After the call the
  panel says "The bots play the round for you" and, when the round is scored, shows the consequence in a line (contract,
  made or failed, points) above the ordinary round result, then offers the next bidding lesson, a replay and back to the
  tutorial.
- Every text through `t()` with all eight languages (fr, nl, de, it, el, bg, hy, ar); no inline style or script; `static/`
  rebuilt and committed. Translations other than French and Dutch await native review, as for earlier stories.
- Layout checks: the tutorial page with the bidding section, and a bidding lesson's table, at the device matrix sizes
  including 375×667 (`e2e/key-screens.spec.ts`).

## Tests

- Game: `explain_call` agrees with `auction_hint` on the coached call; every legal call has an explanation.
- Table: each lesson's script is legal, the player's turn arrives with the coached call as the Challenging bot's choice and
  the lesson's reason; a wrong legal call is refused with `tutorial-call` and leaves the table unchanged; after the coached call the bots finish
  the auction and play the round to the lesson's recorded outcome, the same on repeated runs, and the player's actions are
  refused meanwhile; the lesson is done when the round is scored.
- Frontend: every new text exists in the eight languages; the panel renders the instruction, the reason and the why-not.

## Left to the builder

The deals and the final list of `WhyNotCall` codes; whether a lesson ever needs two coached calls (default: one); the exact
titles and goals of the lessons. If the table cannot open in the auction from a fixed deal without new rules, or cannot have the
player's seat played by a bot after the call, the plan's first task stops the story to say so. The time the round takes
(four Challenging bots, 32 cards) is also checked there: if it is too slow, the plan proposes a faster strength.

## As built

Where the build differs from the design above, and why:

- A lesson's deal is a seeded deal (`variant`, `dealer`, `seed`), not four hands written as card codes: the same arguments always
  deal the same cards, and a test pins what each deal comes to. The bots' calls before and after the player's are the lesson
  strategy's own (a `SamplingStrategy` with fixed seed and sample count, no time budget), not a script.
- The coach asks for the lesson strategy's call at each of the player's turns in the auction (a lesson may have two: the third
  lesson passes, then takes in the second round); `BiddingLesson::calls` lists them and a test pins them.
- The bots take over the player's seat once the auction is over, in `drive_bots`; the next-round button is hidden once the lesson is
  done.
- No new `AuctionReason` codes were needed; `WhyNotCall` has seven codes. The snapshot carries the call coach in
  `tutorial.callCoach`, beside the card coach in `tutorial.coach`.
- Other hands are not shown face up in the auction (there is no board yet).
