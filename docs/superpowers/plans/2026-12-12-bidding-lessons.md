# Coached bidding lessons Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Six coached lessons on bidding (three Classic Belote, three Contrée): the coach names the right call and why, refuses
the other calls with a why-not, then four bots finish the auction and play the round so the player sees what the bid led to.

**Architecture:** A new `Tutorial::Bidding { id }` kind on the existing tutorial table. `beelot-game` gets a fixed-deal
auction constructor and `explain_call` (next to `explain_card`); `beelot-table` holds the lessons' data, opens the table in
the auction, coaches calls, refuses other legal calls, and, once the coached call is made, has the bots play the player's seat
too until the round is scored. The server snapshot carries the call coach; the Svelte tutorial page and coach panel render it.

**Tech Stack:** Rust workspace (`beelot-game`, `beelot-table`, `beelot-server`), Svelte 5 + TypeScript, Playwright layout checks.

**Spec:** `docs/superpowers/specs/2026-12-12-bidding-lessons-design.md` (issue #570).

## Global Constraints

- No inline script or style, no `{@html}` in components; every new text through `t()` with fr, nl, de, it, el, bg, hy, ar.
- `crates/beelot-server/static/` is rebuilt with `npm run build` and committed; never edited by hand.
- Every commit GPG-signed (`-S`); PR title `feat: …` (Conventional Commits); description has `Closes #570` on its own line.
- Tutorial tables are never saved, counted, listed, rated or handed to the history.
- Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, and in `web/`
  `npm ci && npm run check && npm run lint && npm test && npm run build`.
- A wrong legal call is explained and refused, never played.

## Review Focus

- The player taps a call that is illegal (not just wrong): the normal refusal, not `tutorial-call`.
- The player acts while the bots play the round: refused, table unchanged.
- A lesson replayed gives the same round and outcome (seeded, no time-dependent search).
- A table restored from its events (`Table::restore`/origin copy) keeps the bidding lesson.
- The Contrée lessons really open a Contrée table (variant, bids 80–160, coinche), not a Classic one.

## File Structure

- `crates/beelot-game/src/bidding.rs`: `BiddingState::lesson` (fixed deal in the auction).
- `crates/beelot-game/src/bot/hints.rs`: `explain_call`, `CallExplanation`, `WhyNotCall`, new `AuctionReason` codes.
- `crates/beelot-table/src/tutorial.rs`: `Tutorial::Bidding`, `BiddingLesson`, `BIDDING_LESSONS`, scripted bot.
- `crates/beelot-table/src/table.rs`, `messages.rs`: opening, `coach()`, refusal, simulation, `lesson_done`.
- `crates/beelot-table/src/bidding_lessons_tests.rs`: the table tests.
- `crates/beelot-server/src/api/snapshot.rs`, `routes/tables.rs` + contract snapshots: API.
- `crates/beelot-server/web/src/{lib/models/coach.ts, pages/Tutorial.svelte, table/CoachPanel.svelte, lib/i18n/*.ts}` + tests, `e2e/`.

### Task 1: Feasibility of the table's needs

**Files:** `crates/beelot-table/src/bidding_lessons_tests.rs` (create, registered in `lib.rs` as `#[cfg(test)] mod`).

**Interfaces:** Produces the findings Task 3 builds on (recorded in the commit message).

- [ ] **Step 1:** Write a throwaway test that deals a Classic auction from fixed hands with a seeded `BiddingState`, lets bots
  call, then plays a whole round with `strategies::for_difficulty(Difficulty::Challenging)` on all four seats through
  `GameBoard`; print the elapsed time.
- [ ] **Step 2:** Run it. Expected: the round plays to a `round_result()`. Record the time. If a whole round takes over 4 s in
  release-like conditions, or the board cannot be built from a fixed deal in the auction, stop and report to the user.
- [ ] **Step 3:** Check whether Challenging's sample count is time-budgeted (`bot/` module): if so, note the setting that fixes
  the count for lessons (used in Task 3).
- [ ] **Step 4:** Delete the throwaway test; nothing to commit unless findings change the plan.

### Task 2: `explain_call` and the fixed-deal auction

**Files:** `bidding.rs`, `bot/hints.rs` (+ its tests).

**Interfaces:**
- Produces `BiddingState::lesson(variant: Variant, dealer: Seat, hands: [Vec<Card>; 4], upturned: Option<Card>) -> BiddingState`
  (remaining deck = the other cards, in code order; Classic upturned card is the given one, `None` in Contrée).
- Produces `pub fn explain_call(view: &AuctionView, best: AuctionDecision) -> CallExplanation`,
  `CallExplanation { decision: AuctionDecision, why: AuctionReason, others: Vec<(AuctionDecision, WhyNotCall)> }`,
  `WhyNotCall` (Serialize, SCREAMING_SNAKE_CASE): `TooWeak`, `StrongEnoughToTake`, `NotYourBestSuit`, `OverbidsPartner`,
  `TooHigh`, `TooLow`, `NoNeedToCoinche`. `others` lists every other legal call (`legal_calls(view)`, a helper written here:
  pass; take / choose-suit options in Classic; bid values × suits above the highest in Contrée; coinche when allowed).
- New `AuctionReason` codes: `BidHeight` (the height the hand's value gives), `CoincheContract` stays `Coinche`.

- [ ] **Step 1: tests** `lesson_deals_the_given_hands_in_the_auction` (phase is auction, hands equal, 32 distinct cards across
  hands, upturned and remaining deck), `explain_call_agrees_with_auction_hint` (for 200 seeded Classic and Contrée auction
  views at the player's turn, `explain_call(view, auction_hint(view).decision).why == hint.reason`), `every_legal_call_is_explained`
  (`others.len() + 1 == legal_calls(view).len()`, no duplicates, best not in others).
- [ ] **Step 2:** Run them; expected FAIL (items missing).
- [ ] **Step 3:** Implement `lesson`, `legal_calls`, `explain_call`: why-not rules in this order, first that holds — `OverbidsPartner`
  (partner holds the contract and the call is a different suit), `TooHigh` (bid above best's value), `TooLow` (below),
  `NoNeedToCoinche`, `StrongEnoughToTake` (call is pass while best takes), `NotYourBestSuit`, else `TooWeak`.
- [ ] **Step 4:** Run `cargo test -p beelot-game`; expected PASS. Commit `feat: explain a call and deal a fixed auction (US-244)`.

### Task 3: The bidding lessons at the table

**Files:** `tutorial.rs`, `table.rs`, `messages.rs`, `lib.rs`, `bidding_lessons_tests.rs`.

**Interfaces:**
- Consumes `BiddingState::lesson`, `explain_call`.
- Produces `Tutorial::Bidding { id: String }`; `pub struct BiddingLesson { id, variant: Variant, dealer, hands: [&str;4],
  upturned: Option<&str>, calls: &[&str] (the bots' calls before and after the player's, in order, as `"P"`, `"T"` take, `"S♥"`
  choose, `"90♥"` bid, `"X"` coinche), call: &str (the coached call), outcome: Outcome { contract: &str, made: bool } }`;
  `bidding_lessons() -> &'static [BiddingLesson]`, `bidding_lesson(id) -> Option<&'static BiddingLesson>`.
- Table: `Table::tutorial` accepts `Tutorial::Bidding` (the lobby's variant is the lesson's); `deal()` builds the auction with
  `BiddingState::lesson`; `Coach` becomes an enum `Coach::Card { … existing … } | Coach::Call { lesson: LessonProgress, call:
  AuctionDecision, why: AuctionReason, others: Vec<(AuctionDecision, WhyNotCall)> }` (existing fields kept for `Card`);
  `msg::TUTORIAL_CALL = "tutorial-call", "That is not the call the coach asked for."`.
- Behavior: on the player's turn in a bidding lesson `coach()` answers; `auction()` refuses a legal non-coached decision with
  `conflict("tutorial-call", msg::TUTORIAL_CALL)`. After the coached call the seat-0 bot flag is on (`bot_plays(seat)` replaces
  `played_by_bot()` in `drive_bots`), scripted bots finish the auction, Challenging plays the round (fixed sample count from
  Task 1), trick reviews are passed automatically, and `lesson_done()` is `board.round_result().is_some()`. Actions during the
  simulation are refused with `not-your-turn`.

- [ ] **Step 1: tests** in `bidding_lessons_tests.rs`: `each_lesson_opens_in_the_auction_of_its_variant`;
  `the_coached_call_is_the_challenging_bots_call_with_the_lessons_reason` (per lesson, `auction_hint` equals `call`);
  `a_wrong_legal_call_is_refused_with_tutorial_call_and_changes_nothing` (compare `version()` and snapshot-relevant state);
  `an_illegal_call_keeps_its_normal_refusal`; `the_coached_call_runs_the_round_to_the_recorded_outcome` (contract and made/failed
  equal `outcome`; `lesson_done()` true; no further deal); `a_lesson_replays_the_same_round_twice`;
  `actions_are_refused_while_the_bots_play`; `a_bidding_lesson_survives_a_restore_from_its_origin`.
- [ ] **Step 2:** Run `cargo test -p beelot-table bidding_lessons`; expected FAIL.
- [ ] **Step 3:** Implement as in Interfaces. Search the six deals with a `#[ignore]` test `search_bidding_lessons` that deals seeded
  random auctions per variant, keeps those where the Challenging call at seat 0 has the wanted reason and the simulated round
  has the wanted outcome (strong take made; weak pass; second-round take made; Contrée bid at the hand's value made; support
  raise made; coinche made), and prints them; paste the chosen deals into `BIDDING_LESSONS` with ids `take-the-card`,
  `pass-weak-hand`, `second-round`, `how-high`, `support-partner`, `coinche`.
- [ ] **Step 4:** Run `cargo test -p beelot-table`; expected PASS. Commit `feat: coached bidding lessons at the table (US-244)`.

### Task 4: The API

**Files:** `crates/beelot-server/src/api/snapshot.rs`, `routes/tables.rs`, the contract snapshots (regenerated with
`UPDATE_CONTRACT=1`, diff reviewed), `tables/registry.rs` if it matches on `Tutorial`.

**Interfaces:** `CoachView` becomes tagged: `{ type: "card", … existing }` or `{ type: "call", progress, call: BidHint, why,
others: [{ call: BidHint, whyNot }] }` (`BidHint` from `beelot_table::hints`). `POST /api/tutorial/tables {lesson}` maps an id
of `bidding_lessons()` to `Tutorial::Bidding`, unknown ids stay a 404 as today. `TutorialView.lesson_done` as before.

- [ ] **Step 1:** Test in the server's route tests: creating each bidding lesson returns a table whose snapshot has
  `tutorial.coach.type == "call"` at the player's turn; posting a wrong call returns 409 `tutorial-call`.
- [ ] **Step 2:** Run it, expect FAIL; implement; regenerate the contract and review that only the coach shape changed.
- [ ] **Step 3:** `cargo test -p beelot-server` (MariaDB via Docker or `BEELOT_TEST_MARIADB_PORT`); expect PASS. Commit.

### Task 5: The frontend

**Files:** `web/src/lib/api/types.ts`, `lib/models/coach.ts`, `pages/Tutorial.svelte`, `table/CoachPanel.svelte`, the auction
UI if it needs to route a tapped wrong call to the panel, `lib/i18n/{fr,nl,de,it,el,bg,hy,ar}.ts`, tests, `e2e/`.

**Interfaces:** `coach.ts` exports `BID_WHY`, `BID_WHY_NOT` (keyed by the server codes), `BID_LESSONS: { id; title; goal; variant }[]`
(server order), and `coachLines` handles `type: "call"`. A wrong tap shows `tapped` via the same `game.coachTapped` mechanism,
keyed by a call key (`pass`, `take`, `bid-90-hearts`, `coinche`).

- [ ] **Step 1: tests** (vitest): `tests/i18n/bidding-lessons.test.ts` — every key of `BID_WHY`, `BID_WHY_NOT`, the lessons'
  titles/goals and the new panel texts exists in all eight dictionaries; `coachLines` for a call coach returns the instruction,
  the reason and the tapped why-not; `Tutorial.svelte` renders two sections; `CoachPanel` shows "The bots play the round for
  you" after the call and the consequence line when the lesson is done.
- [ ] **Step 2:** Run `npm test`; expect FAIL. Implement; French and Dutch written properly, the other six translated and
  flagged for native review in the PR.
- [ ] **Step 3:** Layout checks: tutorial page with the bidding section and a bidding lesson's table (auction, then done) in
  `e2e/key-screens.spec.ts` at the matrix sizes including 375×667; regenerate baselines as the repo documents
  (`pages/docs/layout-tests.html`), or note that CI generates them if Playwright cannot run here.
- [ ] **Step 4:** `npm run check && npm run lint && npm test && npm run build`; commit the sources and the rebuilt `static/`.

### Task 6: Docs and PR

- [ ] **Step 1:** `docs/improvement-ideas.md` item 4 of section 4: add "Bidding lessons: US-244" as done; mention the lessons on the
  tutorial docs page if `pages/docs/` describes the tutorial (grep "tutorial").
- [ ] **Step 2:** Run the full command set from Global Constraints; report any that could not run.
- [ ] **Step 3:** Rebase on a fresh `main` (`git fetch origin main:main`), push, open the PR `feat: coached lessons on bidding
  (US-244)` with `Closes #570`, enable auto-merge (`gh pr merge <n> --auto --squash`), watch the checks.
