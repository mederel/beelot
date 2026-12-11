# Relaxed Bot Mistakes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Relaxed bots make five named, deterministic, recorded mistakes, and the round review names and explains them (US-240, issue #566).

**Architecture:** `MistakeStrategy` wraps the Relaxed `RuleBasedStrategy`: on an eligible move it plays the move with one rule switched off when a seeded 1-in-6 draw says so, and returns the mistake's code with the move. The table stores the code on the `CardPlayed` / `Called` event; the review endpoint and `RoundReview.svelte` read it.

**Tech Stack:** Rust workspace (`beelot-game`, `beelot-table`, `beelot-server`, `beelot-arena`), Svelte 5 + TypeScript frontend, Playwright layout checks.

**Spec:** `docs/superpowers/specs/2026-12-11-relaxed-bot-mistakes-design.md`

## Global Constraints

- Mistakes only for Relaxed bots, in Classic Belote and Contrée, on tables with a style seed. Challenging, hints, review analysis, tutorials and other variants never err.
- A mistake is legal, deterministic (same style seed, seat, round, move index → same outcome), differs from the move without it, and at most one per move.
- Rate: 1 eligible move in 6 (`MISTAKE_RATE_DENOMINATOR = 6`), tuned in the arena.
- Relaxed without mistakes, the styles (US-239) and Challenging decide exactly as before.
- Events stay backward compatible: `mistake` is `#[serde(default, skip_serializing_if = "Option::is_none")]`; no migration.
- Codes are `SCREAMING_SNAKE_CASE`: `FORGOT_TRUMP_COUNT`, `TRUMPED_PARTNER`, `UNPROTECTED_TEN`, `HELD_BACK_POINTS`, `BID_TOO_HIGH`.
- Every new text goes through `t()` with French and Dutch (`src/lib/i18n/fr.ts`, `nl.ts`); no inline style or `{@html}`; `static/` is rebuilt with `npm run build`, never edited by hand.
- Commits are GPG-signed (`-S`) and end with the attribution lines of the session; `Cargo.lock` is committed with any `Cargo.toml` change.
- A user story needs this plan and the spec committed with it; the PR is titled `feat: …`, says `Closes #566` on a line of its own, and gets auto-merge (`gh pr merge <n> --auto --squash`).

## Review Focus

- A table rebuilt from its stored events (restart, debug file) reproduces the same mistakes: owned by Task 4.
- Events recorded before this change (no `mistake` key) still deserialize and replay: Task 4.
- Over many random deals no mistake ever yields an illegal card or an unchanged move recorded as a mistake: Task 2 and Task 3.
- A finished round with no mistake returns an empty list, and the review shows nothing extra; a round after an undo (`CardTakenBack`), a new deal or a rematch carries only its own mistakes: Task 4 and Task 5.
- Long French and Dutch mistake texts on a 375×667 phone do not overflow the review: Task 6.

---

### Task 1: The mistakes and the draw

**Files:**
- Create: `crates/beelot-game/src/bot/mistake.rs`
- Modify: `crates/beelot-game/src/bot/mod.rs` (add `pub mod mistake;`)

**Interfaces:**
- Produces:
  - `pub enum Mistake { ForgotTrumpCount, TrumpedPartner, UnprotectedTen, HeldBackPoints, BidTooHigh }` with `#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]`, `#[serde(rename_all = "SCREAMING_SNAKE_CASE")]`.
  - `pub const MISTAKE_RATE_DENOMINATOR: u64 = 6;`
  - `pub struct Draw { pub seed: i64, pub seat: usize, pub round: u32, pub index: u32 }` (`Clone, Copy, Debug`).
  - `impl Draw { pub fn errs(&self) -> bool; pub fn pick(&self, count: usize) -> usize; pub fn bid_shortfall(&self) -> i32 }` — `errs` is true 1 time in `MISTAKE_RATE_DENOMINATOR`, `pick` chooses among `count` possible mistakes, `bid_shortfall` is a multiple of 10 in `10..=20`. All three read a `SplitMix64` (`crate::rng`) seeded from the four fields, each call on its own derived stream so they are independent.

- [ ] **Step 1: Write the failing tests** in `mistake.rs`: `draw_is_deterministic` (same fields → same `errs`/`pick`/`bid_shortfall`); `errs_about_one_in_six` (over 6 000 `index` values, count of `errs()` between 850 and 1150); `pick_stays_in_range` (`pick(n) < n` for n in 1..=5); `bid_shortfall_is_ten_or_twenty`; `codes_serialize_screaming_snake_case` (`serde_json::to_string(&Mistake::BidTooHigh)` == `"\"BID_TOO_HIGH\""`).
- [ ] **Step 2:** Run `cargo test -p beelot-game mistake` — Expected: FAIL (module missing).
- [ ] **Step 3: Implement** the enum, constant and `Draw` as above in `mistake.rs`; mix the four fields into one `i64` seed with a fixed multiplier-xor fold (any fixed fold, documented in a comment).
- [ ] **Step 4:** Run `cargo test -p beelot-game mistake` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: name the mistakes of the Relaxed bots and draw when they err`.

### Task 2: Card-play mistakes and the wrapper

**Files:**
- Modify: `crates/beelot-game/src/bot/rule_based.rs` (field `mistake: Option<Mistake>`, `with_mistake`, the checks in `lead`/`follow`)
- Modify: `crates/beelot-game/src/bot/mod.rs` (trait methods)
- Modify: `crates/beelot-game/src/bot/mistake.rs` (the wrapper)
- Modify: `crates/beelot-game/src/bot/strategies.rs` (`mistaken`)

**Interfaces:**
- Consumes: `Mistake`, `Draw` (Task 1); `RuleBasedStrategy::with_style`.
- Produces:
  - `RuleBasedStrategy::with_mistake(self, mistake: Mistake) -> Self` (`pub(crate)`): the same strategy with that mistake's rule switched off for the move: `TrumpedPartner` skips the `partner_wins` branch of `follow`; `UnprotectedTen` skips `preferring(.., !ten_without_ace)` in `lead`; `HeldBackPoints` makes the partner-wins branch play `lowest` instead of the highest non-master; `ForgotTrumpCount` flips `opponents_may_hold_trumps` (leads a master trump when they hold none, and does not when they still do).
  - `BotStrategy` gets two provided methods: `fn decide_auction_noted(&self, view: &AuctionView, draw: &Draw) -> (AuctionDecision, Option<Mistake>)` and `fn choose_card_noted(&self, view: &PlayView, draw: &Draw) -> (Card, Option<Mistake>)`, whose defaults call the plain method and return `None`.
  - `pub struct MistakeStrategy { base: RuleBasedStrategy }` with `MistakeStrategy::new(style: Style) -> Self`, implementing `BotStrategy`: the plain methods equal `base`'s; `choose_card_noted` gathers the card mistakes whose move differs from `base.choose_card(view)` (only when `view.variant` is Classic or Contrée; a legal card is guaranteed by building the move from `view.legal_cards`), and when `draw.errs()` and the list is non-empty plays the mistake `draw.pick(len)` selects.
  - `strategies::mistaken(style: Style) -> &'static MistakeStrategy` (a `LazyLock` per style, as `styled`).

- [ ] **Step 1: Write failing tests** in `mistake.rs`, with hand-built `PlayView`s (reuse the helpers in `rule_based.rs` tests, made `pub(crate)` if needed): one test per code, e.g. `trumped_partner_spends_a_trump_on_the_partners_trick` (a view where the partner holds the trick with a master and the bot holds a trump: `with_mistake(TrumpedPartner)` returns the trump, the plain bot does not), `unprotected_ten_leads_a_ten_whose_ace_is_out`, `held_back_points_plays_low_on_the_partners_trick`, `forgot_trump_count_leads_a_trump_when_opponents_have_none`; `no_mistake_when_the_move_is_unchanged` (the wrapper returns `None` when the mistaken card equals the plain one); `plain_methods_equal_the_base_bot` ; and `random_deals_never_give_an_illegal_card`: for 300 seeded deals played to the end with `draw.errs()` forced true (a `Draw` helper `Draw::always()` under `#[cfg(test)]`), every card is in `legal_cards`.
- [ ] **Step 2:** Run `cargo test -p beelot-game mistake` — Expected: FAIL.
- [ ] **Step 3: Implement** the switches, trait methods, wrapper and `mistaken`. Keep `Balanced` Relaxed decisions byte-identical: with `mistake: None` no branch changes.
- [ ] **Step 4:** Run `cargo test -p beelot-game` — Expected: PASS, including the existing `bot_play` tests unchanged.
- [ ] **Step 5: Commit** `feat: let the Relaxed bot play four card mistakes`.

### Task 3: The bid mistake

**Files:**
- Modify: `crates/beelot-game/src/bot/rule_based.rs`, `crates/beelot-game/src/bot/mistake.rs`

**Interfaces:**
- Consumes: `Draw::bid_shortfall`, `MistakeStrategy` (Task 2).
- Produces: `MistakeStrategy::decide_auction_noted`: in Classic or Contrée, when `draw.errs()` and the shortfall changes the decision, the bot decides with its taking threshold lowered by `shortfall / 10` (Classic) or its `bidding_margin` lowered by `shortfall` (Contrée) and returns `Some(Mistake::BidTooHigh)`. If both a bid and a card mistake could happen the move is a bid or a card, never both, so no tie-break is needed. A `Pass` replaced by a bid or a bid replaced by a higher one counts; an identical decision does not.

- [ ] **Step 1: Write failing tests:** `bid_too_high_takes_a_hand_below_the_threshold` (Classic view at score threshold−2: plain bot passes, noted call takes, returns `Some(BidTooHigh)`); `bid_too_high_bids_above_the_estimate` (Contrée view: plain bid ≤ estimate−margin, noted bid is 10 or 20 higher); `no_note_when_decision_unchanged`; `other_variants_never_err` (Bulgarian, Bazar views return `None`).
- [ ] **Step 2:** Run `cargo test -p beelot-game mistake` — Expected: FAIL.
- [ ] **Step 3: Implement** by building the strategy variant with the lowered setting for the one call (`with_settings`-style copy; no stored state).
- [ ] **Step 4:** Run `cargo test -p beelot-game` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: let the Relaxed bot bid too high now and then`.

### Task 4: Record the mistakes in the table

**Files:**
- Modify: `crates/beelot-table/src/event.rs` (`mistake: Option<Mistake>` on `CardPlayed` and `Called`, with the serde attributes above)
- Modify: `crates/beelot-table/src/table.rs` (bot-turn loops near the two `emit`s of `drive_bots`, `MatchState`, `apply` of both events, `ReviewInput`)
- Modify every other `match` on these events: `crates/beelot-table/src/debug_file.rs`, `crates/beelot-server/src/tables/stream.rs` (compiler lists them)

**Interfaces:**
- Consumes: `strategies::mistaken`, `BotStrategy::*_noted`, `Draw` (Tasks 1–3).
- Produces:
  - `MatchState` keeps `style_seed: Option<i64>`, a `round: u32` counter (incremented on `Dealt`) and, per seat, a `moves: u32` counter reset on `Dealt`.
  - `pub struct RecordedMistake { pub mistake: Mistake, pub seat: usize, pub step: MistakeStep }` and `pub enum MistakeStep { Bid, Card { trick: usize, position: usize } }`, in `table.rs`, `Debug, Clone, PartialEq, Eq`; `MatchState` holds `mistakes: Vec<RecordedMistake>` cleared on `Dealt`, pushed in `apply` when the event carries a mistake (a card's trick and position read from the board before it is applied). A `CardTakenBack` removes the entries it undoes.
  - `ReviewInput` gets `pub mistakes: Vec<RecordedMistake>`.
  - The bot turn calls `strategies::mistaken(style)` (not `styled`) when `difficulty == Some(Relaxed)`, the variant is Classic or Contrée, `!given_strategy` and the match has a `style_seed`; otherwise the plain path as today. It builds the `Draw` from the match's seed, the seat, `round` and the seat's `moves`.

- [ ] **Step 1: Write failing tests** in `beelot-table`: `a_relaxed_table_with_a_style_seed_records_mistakes` (play whole matches on a seeded table until at least one `Event::CardPlayed`/`Called` has `mistake: Some`); `the_same_seeds_give_the_same_mistakes` (two tables, same seeds → equal event lists); `a_rebuilt_table_has_the_same_mistakes` (replay the stored events into a fresh table → equal `ReviewInput.mistakes`); `challenging_and_seedless_tables_record_none`; `events_without_the_field_still_deserialize` (JSON of a `CardPlayed` with no `mistake` key); `a_new_deal_and_a_rematch_clear_the_mistakes`; `taking_a_card_back_drops_its_mistake`.
- [ ] **Step 2:** Run `cargo test -p beelot-table` — Expected: FAIL.
- [ ] **Step 3: Implement** as specified. The recorded mistake of a human's move is always `None`.
- [ ] **Step 4:** Run `cargo test -p beelot-table && cargo test -p beelot-server --lib` — Expected: PASS (database tests run in CI or with `BEELOT_TEST_MARIADB_PORT`).
- [ ] **Step 5: Commit** `feat: record the Relaxed bots' mistakes with their moves`.

### Task 5: The mistakes endpoint

**Files:**
- Modify: `crates/beelot-server/src/routes/tables.rs` (route `GET /api/tables/{id}/mistakes`, handler beside `explanations`)
- Modify: the API contract schema and its test (`crates/beelot-server/tests/api_contract.rs` and the OpenAPI/contract file it reads)
- Test: `crates/beelot-server/tests/table_flow.rs`

**Interfaces:**
- Consumes: `ReviewInput.mistakes` (Task 4).
- Produces: `GET /api/tables/{id}/mistakes` → `[{ "code": "TRUMPED_PARTNER", "seat": 2, "trick": 3, "position": 1 }, …]`; a bid has `trick` and `position` absent. Same authorisation and error behaviour as `explanations` (no review → the same error). Answered at once, outside the blocking search (add it to the `blocking.rs` list of routes that still answer).

- [ ] **Step 1: Write failing tests:** `mistakes_lists_the_bots_mistakes_of_the_finished_round` and `mistakes_is_empty_for_a_round_without_any` in `table_flow.rs`; `mistakes_needs_a_finished_solo_round` (error as `explanations`); contract test covers the schema; `blocking.rs` asserts the route answers while the table is busy.
- [ ] **Step 2:** Run `cargo test -p beelot-server --test table_flow mistakes` — Expected: FAIL.
- [ ] **Step 3: Implement** the handler and `MistakeView { code: Mistake, seat, trick: Option<usize>, position: Option<usize> }` with `skip_serializing_if`.
- [ ] **Step 4:** Run `cargo test -p beelot-server` (Docker running) — Expected: PASS.
- [ ] **Step 5: Commit** `feat: serve the bots' mistakes to the round review`.

### Task 6: The review shows and explains the mistakes

**Files:**
- Modify: `crates/beelot-server/web/src/lib/api/client.ts` (`mistakes`), `src/table/game.svelte.ts` (load beside `explanations`; `HINT_REASONS`-style map `MISTAKES`), `src/lib/models/small.ts` (`mistakesAtStep`), `src/table/RoundReview.svelte`
- Modify: `src/lib/i18n/fr.ts`, `src/lib/i18n/nl.ts`
- Test: unit test next to `small.ts`; `e2e/key-screens.spec.ts`, `e2e/extremes.spec.ts`, mock in `e2e/mock.ts`
- Rebuild: `crates/beelot-server/static/` via `npm run build`

**Interfaces:**
- Consumes: the endpoint of Task 5.
- Produces: `mistakesAtStep(mistakes, step): Map<number, {code: string; seat: number}>`, the same shape of lookup as `explanationsAtStep`; `MISTAKES: Record<string, {name: string; why: string}>` holding English keys passed through `t()`: names "Forgot the trump count", "Trumped partner's trick", "Led an unprotected ten", "Held back points", "Bid too high"; explanations as in the spec table ("Count the trumps: the opponents had / had no trumps left." etc.). The review line reads "{who}'s mistake: {name}" with who = "Your partner" or "An opponent" (the learner's seat is known to the review).

- [ ] **Step 1: Write failing tests:** vitest `mistakesAtStep returns the mistake of the step and nothing for a clean round`; an e2e case in `key-screens.spec.ts` of the review with a mistake (mock returns one) at 375×667 and a desktop width; an `extremes.spec.ts` case with the longest French and Dutch text.
- [ ] **Step 2:** Run `npm test` in `crates/beelot-server/web/` — Expected: FAIL.
- [ ] **Step 3: Implement** the client call, model, review line (a bid mistake is listed under the auction part of the review, a card mistake next to its card) and the FR/NL texts for every string above.
- [ ] **Step 4:** Run `npm ci && npm run check && npm run lint && npm test && npm run build` — Expected: all pass; then update screenshot baselines only in the pinned Playwright container if the screenshots job needs it (see `pages/docs/layout-tests.html`).
- [ ] **Step 5: Commit** `feat: name and explain the bots' mistakes in the round review`, with the rebuilt `static/`.

### Task 7: Measure in the arena and tune the rate

**Files:**
- Modify: `crates/beelot-game/src/bot/arena.rs` (an arena bot `"relaxed-mistakes"`, like `StyledBot`), `crates/beelot-arena/src/` (list it in the CLI's bot names and report), `docs/superpowers/specs/2026-12-11-relaxed-bot-mistakes-design.md` (figures), the page of `pages/docs/` that describes the bots (find it with `grep -ril relaxed pages/docs`)

**Interfaces:**
- Consumes: `strategies::mistaken`.
- Produces: an arena bot name accepted wherever the existing ones are, playing with a fixed `Draw` seed per deal.

- [ ] **Step 1: Write a failing test:** `arena_knows_the_relaxed_mistakes_bot` (the name resolves; a short match between it and `relaxed` completes with legal moves only).
- [ ] **Step 2:** Run `cargo test -p beelot-game arena` — Expected: FAIL.
- [ ] **Step 3: Implement** the bot, then run the arena (usual deals and seeds; see `pages/docs/` arena page for the command): Relaxed with mistakes vs Relaxed, and vs Challenging. Record the figures in the spec. Acceptance (spec): mistakes clearly cost points, the gap to Challenging does not shrink, each mistake occurs about once every few rounds. If not, change `MISTAKE_RATE_DENOMINATOR` and re-run; state the final value in the spec and the docs page.
- [ ] **Step 4:** Run `cargo test --workspace` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: measure the Relaxed bots' mistakes in the arena`.

### Task 8: Checks and pull request

- [ ] **Step 1:** `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --workspace` (Docker up) and the frontend line of `AGENTS.md` — Expected: all pass.
- [ ] **Step 2:** `git fetch origin main:main`, rebase on it if needed, `cargo build --locked`.
- [ ] **Step 3:** Push, open the PR `feat: let the Relaxed bots make human-like mistakes (US-240)` with `Closes #566` on its own line, the commands run, and the attribution lines; `gh pr merge <n> --auto --squash`; watch the checks and fix failures with new commits; after the merge check that #566 is closed.
