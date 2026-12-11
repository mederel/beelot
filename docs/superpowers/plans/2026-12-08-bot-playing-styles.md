# Bot playing styles (US-239) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** each bot of a match plays a cautious, balanced or aggressive style, drawn at random and never shown.

**Architecture:** a `Style` sets a few numbers read by the rule-based and sampling strategies; one shared strategy exists per (difficulty, style). The table keeps a style seed in the event that starts a match and picks the strategy by seat.

**Tech Stack:** Rust 2024 (`beelot-game`, `beelot-table`, `beelot-server`, `beelot-arena`). No frontend change.

**Spec:** `docs/superpowers/specs/2026-12-08-bot-playing-styles-design.md`

## Global Constraints

- `Balanced` is today's bot, decision for decision: existing tests, golden files and the fixture replay pass unchanged.
- Nothing tells the style: no label, line, snapshot field or stream field.
- Styles apply to `Variant::Classic` and `Variant::Contree` only; hints, review, what-if and tutorials stay balanced.
- Cautious / balanced / aggressive: taking threshold 7/6/5; Contrée margin 20/15/10; all and no trumps margin 30/25/20; rollout bid margin 24/12/0; coinche margin +4/−4/−12; low-value trick 20/15/10; risk weight −0.15/0/+0.15.
- Commits are GPG-signed Conventional Commits; the PR title is `feat: give the bots hidden playing styles (US-239)` with `Closes #565` on its own line.
- This branch starts before the seed-leak fix (#624): rebase on `main` once it is merged.

## Review Focus

- A table in progress at deploy time (events without `styleSeed`): it keeps playing balanced (Task 3).
- A variant that shares code with Classic or Contrée (Pilotta, Bazar Blot, Bulgarian): balanced (Task 3).
- A card search cut short after one sample: the risk ranking gives a legal card, no NaN (Task 2).
- A styled bot at the edge of the auction (high bids, forced take): only legal calls (Task 2).
- The event stream, which serializes `MatchBegan` and `Rematched` generically: no `styleSeed` (Task 3).

---

### Task 1: the style and the rule-based bot

**Files:**
- Create: `crates/beelot-game/src/bot/style.rs`
- Modify: `crates/beelot-game/src/bot/mod.rs` (`pub mod style;`), `crates/beelot-game/src/bot/rule_based.rs` (and its tests)

**Interfaces:**
- Produces: `pub enum Style { Cautious, Balanced, Aggressive }` (`Clone, Copy, Debug, Default = Balanced, PartialEq, Eq`); `Style::of_seats(seed: i64) -> [Style; 4]`, each seat from `SplitMix64::new(seed).next_int(3)` in turn; `const fn` getters `taking_threshold() -> i32`, `bidding_margin() -> i32`, `all_trumps_margin() -> i32`, `coinche_margin() -> i32`, `low_value_trick() -> i32`, `rollout_margin() -> f64`, `risk_weight() -> f64`, returning the values of Global Constraints.
- Produces: `RuleBasedStrategy::with_style(self, style: Style) -> Self`, which sets the existing threshold and margin fields and keeps the style for the other numbers. `expects_to_defeat(view: &AuctionView, margin: i32) -> bool`.

- [ ] **Step 1: write failing tests**

In `style.rs`:
- `the_same_seed_gives_the_same_styles`: `Style::of_seats(5) == Style::of_seats(5)`.
- `every_style_is_drawn_at_every_seat`: over seeds `0..300`, each of the 4 seats takes all 3 values.

In `rule_based.rs` (helpers `contree_view`, `classic_view`, `coinche_view` exist):
- `a_style_moves_the_contree_opening`: hand `JS 9S AS 7S AH 7C 8C 7D`, no bid yet: cautious and balanced bid 100 spades, aggressive 110 spades.
- `a_style_moves_the_taking_threshold`: for one first-round classic hand whose `hand_score` plus bonus is exactly 6, balanced takes and cautious passes; for one at exactly 5, aggressive takes and balanced passes.
- `a_style_moves_the_coinche`: on `coinche_view` with the hand of `coinches_an_opponents_contract_it_expects_to_defeat`, over bids `80..=160` step 10, through `coinche_or_pass`: cautious coinches ⇒ balanced coinches ⇒ aggressive coinches, with at least one bid separating each pair.
- `a_style_moves_when_the_trump_honours_are_spent`: spades trump, hearts led, legal cards `9S 7C`, an opponent winning. Trick `8H, AH` (11 points): aggressive plays `9S`, balanced `7C`. Trick `KH, AH` (15 points): balanced plays `9S`, cautious `7C`.

- [ ] **Step 2: run** `cargo test -p beelot-game style` — fails to compile (`Style` missing).
- [ ] **Step 3: implement.** `all_trumps_margin()` replaces every use of `ALL_TRUMPS_MARGIN` in a decision, `coinche_margin()` replaces `COINCHE_MARGIN` and `low_value_trick()` replaces `LOW_VALUE_TRICK`. Keep the constants where `bot/review.rs`, `bot/hints.rs` or the arena bots read them; they are the balanced values.
- [ ] **Step 4: run** `cargo test -p beelot-game` — passes.
- [ ] **Step 5: commit** `feat: give the rule-based bot a playing style`

### Task 2: the sampling bot and the shared strategies

**Files:**
- Modify: `crates/beelot-game/src/bot/sampling.rs`, `bid_rollout.rs`, `strategies.rs`

**Interfaces:**
- Consumes: Task 1.
- Produces: `SamplingStrategy::with_style(self, style: Style) -> Self`; fields `rules` (styled: fallback bid, `coinche_or_pass`, early play) and `rollout_rules` (always balanced: passed to `best_bid`).
- Produces: `bid_rollout::best_bid(view, players, samples, deadline, random, margin: f64)`; `fn best_index(totals: &[i64], squares: &[i128], solved: usize, risk: f64) -> usize`; `strategies::styled(difficulty: Difficulty, style: Style) -> &'static dyn BotStrategy`.

- [ ] **Step 1: write failing tests**
- `sampling.rs`, `risk_ranks_by_mean_and_spread`: samples of card 0 `[10, 10]`, card 1 `[-5, 25]` (equal means): risk `-0.15` picks 0, `+0.15` picks 1, `0.0` picks 0.
- `sampling.rs`, `one_sample_has_no_spread`: totals `[10, 20]`, squares `[100, 400]`, solved 1, risk `±0.15` picks 1.
- `sampling.rs`, `a_style_moves_the_rollout_bid`: over 40 seeded Contrée opening views, `with_settings(1, 50, None, 3).with_bid_samples(60)` styled: bid counts are cautious < balanced < aggressive.
- `sampling.rs`, `styled_bots_only_make_legal_calls`: 100 seeded Contrée and 100 Classic auctions, the four seats drawn with `Style::of_seats(deal)`, every `BiddingState::apply` is `Ok` (rule-based bots).
- `strategies.rs`, `the_balanced_style_is_the_difficultys_own_strategy`: `ptr::addr_eq(styled(d, Balanced), for_difficulty(d))` for both difficulties; the six (difficulty, style) strategies are distinct.

- [ ] **Step 2: run** `cargo test -p beelot-game` — fails to compile.
- [ ] **Step 3: implement.** In `search`, keep the integer sums and today's comparison when `risk == 0.0`; otherwise rank by `mean + risk * sqrt(max(0, square_mean - mean²))`, first index winning ties.
- [ ] **Step 4: run** `cargo test -p beelot-game` — passes.
- [ ] **Step 5: commit** `feat: give the Challenging bot a playing style`

### Task 3: the table draws and keeps the styles

**Files:**
- Modify: `crates/beelot-table/src/event.rs`, `table.rs`; `crates/beelot-server/src/tables/stream.rs`, `daily.rs`, `registry.rs`, `src/routes/daily.rs`
- Test: `crates/beelot-server/tests/table_flow.rs`, unit tests in `stream.rs` and `daily.rs`

**Interfaces:**
- Consumes: `Style::of_seats`, `strategies::styled`.
- Produces: `Event::MatchBegan { match_id, style_seed: Option<i64> }` and `Event::Rematched { match_id, style_seed: Option<i64> }` (`#[serde(default, skip_serializing_if = "Option::is_none")]`).
- Produces: `TableSetup::with_style_source(self, seeds: SeedSource) -> Self`. The field is `Option<SeedSource>`: `Default` draws from `os_seed`; `seeded` has none (balanced), as for `first_dealer`.
- Produces: `Table::bot_strategy(&self, seat: usize) -> &'static dyn BotStrategy`: the `with_strategy` override if set, else `styled(difficulty or Challenging, style of the seat)` in Classic and Contrée, else the difficulty's strategy. `MatchState` keeps `styles: [Style; 4]`, all balanced for a `None` seed.
- Produces: `Table::daily(id, day, variant, seed, style_seed: i64, account, now)`, `Registry::create_daily(day, variant, seed, style_seed, account)`, `tables::daily::style_seed(secret: &str, day: Date) -> i64` (HMAC as `deal_seed`, label `beelot-daily-styles:`).

- [ ] **Step 1: write failing tests** (`table_flow.rs`; compare strategies with `ptr::addr_eq`)
- `bots_draw_their_styles_when_a_match_begins`: Contrée solo, `TableSetup::seeded(7).with_style_source(Arc::new(|| 5))`: `bot_strategy(s)` is `styled(difficulty, Style::of_seats(5)[s])`; unchanged after `NextRound`.
- `a_rematch_draws_the_styles_again`: a source counting up from 5; after the match ends and `Rematch`, the strategies follow `of_seats(6)`.
- `a_rebuilt_table_keeps_its_styles`: `Table::replay(table.origin(), TableSetup::default(), table.entries())` gives the same four strategies.
- `a_match_without_a_style_seed_plays_balanced`: `TableSetup::seeded(7)`; and an `Event` deserialized from `{"type":"matchBegan","matchId":"…"}` has `style_seed: None`.
- `styles_stay_out_of_other_variants`: Pilotta, Bazar Blot and Bulgarian with source `|| 5`: every seat is `for_difficulty(difficulty)`.
- `a_given_strategy_wins_over_the_styles`: `with_strategy(relaxed())` plus source `|| 5`: every seat is `relaxed()`.
- Extend the daily test: two tables with the same seeds have the same four strategies.
- `stream.rs`, `the_style_seed_stays_out_of_the_stream`: `body_of` of both events has no key `styleSeed`.
- `daily.rs`, `the_style_seed_is_not_the_deal_seed`: stable for a date and secret, differs from `deal_seed`.

- [ ] **Step 2: run** `cargo test -p beelot-server --test table_flow` — fails to compile.
- [ ] **Step 3: implement.** `drive_bots` calls `self.bot_strategy(seat)`; `strategy()` and `needs_blocking_bot` are unchanged. Add `"styleSeed"` to the private list of `body_of`.
- [ ] **Step 4: run** `cargo test --workspace` (Docker running) — passes, golden files unchanged.
- [ ] **Step 5: commit** `feat: draw each bot's playing style when a match begins`

### Task 4: arena bots, measurement and docs

**Files:**
- Modify: `crates/beelot-game/src/bot/arena.rs`, `pages/docs/arena.html`, `docs/improvement-ideas.md`, the spec

**Interfaces:**
- Produces: arena bots `cautious`, `aggressive`, `challenging-cautious`, `challenging-aggressive`, in `ARENA_BOTS` (length 15).

- [ ] **Step 1: update** the `Unknown bot nobody` test's expected list with the four names after `challenging-rule-bidding`; run `cargo test -p beelot-game arena` — fails.
- [ ] **Step 2: implement** the bots; run the test — passes.
- [ ] **Step 3: measure**, for each styled bot and `--variant both`, against `current` with `--deals 10000`, or against `challenging` with `--deals 600` (run in the background, one report file each):
  `cargo run --release -p beelot-arena -- --first cautious --second current --variant both --deals 10000 --report target/bot-arena/cautious.txt`
  Pass: the 95% lower bound of the point difference per deal is above −10; aggressive takes at least 10% more contracts than its opponent and cautious at least 10% fewer; Contrée coinches move the same way.
- [ ] **Step 4: tune** the numbers in `style.rs` until Step 3 passes (update the Task 1 tests and the spec's table with them). If a limit cannot be met, stop and report the figures.
- [ ] **Step 5: record** a "Result" section in the spec with the figures, including whether risk in play had a measurable effect; list the bots in `pages/docs/arena.html`; mark item 4 of "Improve the bots" done (US-239).
- [ ] **Step 6: run** `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --workspace`.
- [ ] **Step 7: commit** `feat: measure the playing styles in the arena`, then rebase on `main`, push, open the PR and turn on auto-merge.
