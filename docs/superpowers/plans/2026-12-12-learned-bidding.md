# Learned bid evaluation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Train a small bid-value model on arena self-play and use it in the Relaxed and Challenging bots' Contrée bidding (US-241, issue #567).

**Architecture:** `beelot-game` gets a pure-Rust inference module (`bot/bid_model.rs`) that embeds a committed JSON model. `beelot-arena` gets an exporter that plays seeded auctions and labels every `(trump, level)` and passing by playing the true deal out, and a seeded SGD trainer that writes the model file. The Relaxed bot's `contree_decision` and the Challenging bot's `bid_rollout::best_bid` consume the model; arena bots measure the gain.

**Tech Stack:** Rust 2024 (workspace crates `beelot-game`, `beelot-arena`), serde/serde_json, no new dependency in `beelot-game`.

**Spec:** `docs/superpowers/specs/2026-12-12-learned-bidding-design.md`

## Global Constraints

- Contrée at a four-seat table only; the coinche, the support of the partner's bid, the card play and every other variant stay as they are.
- Model: at most 64 hidden units, two layers, under 100 KB; a linear model is the baseline and the network is kept only if it beats it on held-out deals.
- No ML dependency, no model service, no new runtime file: the model is `crates/beelot-game/src/bot/bid_model.json`, read with `include_str!`; it carries an inputs version, and the bots fall back to the rules when the version does not match.
- Training is seeded and deterministic; training, validation and final-arena seeds are disjoint.
- The Challenging decision stays inside the 200 ms budget (`DEFAULT_BUDGET`); fewer than `MIN_SAMPLES` (24) rollouts means the model alone decides.
- Reasons stay `BID_HAND_VALUE` and `PASS_WEAK`; no client text changes (so no i18n).
- Exported data lives under `target/`, never committed. New dev workflow goes in `pages/docs/arena.html`.
- Commits are GPG-signed (`-S`) and end with the attribution lines of the session. Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`.
- The PR description says `Closes #567` on its own line in the last PR of the story.

## Review Focus

- A hand that cannot bid (highest bid already 160, or a partner holding the contract): the learned bidder passes, never invents a bid.
- A model file with a different inputs version, or a corrupt file: the bots bid by the rules, no panic (the embedded file is also checked by a test).
- All trumps and no trumps off at the table: the model's values for those contracts are never considered.
- Same auction view, same call (repeatability, as US-237), also with the model in the loop.
- Passing value with nobody having bid: 0, not a missing value.

---

## File Structure

- Create `crates/beelot-game/src/bot/bid_model.rs`: features, the model type, loading, `value(view, trump, level)` and `pass_value(view)`.
- Create `crates/beelot-game/src/bot/bid_model.json`: the committed trained model.
- Create `crates/beelot-arena/src/bid_data.rs`: self-play export and the line format.
- Create `crates/beelot-arena/src/bid_train.rs`: baseline, network, SGD, validation report.
- Create `crates/beelot-arena/src/bin/bid_export.rs` and `bid_train.rs`: the command lines.
- Modify `bot/rule_based.rs` (`contree_decision`), `bot/bid_rollout.rs`, `bot/sampling.rs`, `bot/arena.rs`, `bot/mod.rs`, `.github/workflows/ci.yml` only if the `bots` job needs the new check, `pages/docs/arena.html`, `docs/improvement-ideas.md` (mark idea 6 done).

### Task 1: Model type, features and inference

**Files:** Create `crates/beelot-game/src/bot/bid_model.rs`, `crates/beelot-game/src/bot/bid_model.json` (a tiny hand-made model for the tests, replaced in Task 6); modify `bot/mod.rs` (`pub mod bid_model;`).

**Interfaces:**
- Produces: `pub struct BidModel`; `BidModel::from_json(&str) -> Result<BidModel, BidModelError>` (rejects a wrong `inputs_version`); `BidModel::embedded() -> Option<&'static BidModel>` (None when the embedded file is unusable); `pub const INPUTS_VERSION: u32`; `pub fn encode(view: &AuctionView, trump: Trump, level: i32) -> Vec<f32>` (trump-relative card presence, level, seat relative to the dealer, current contract level/trump relation/partner holds it, passes since); `BidModel::value(&self, view: &AuctionView, trump: Trump, level: i32) -> f64`; `BidModel::pass_value(&self, view: &AuctionView) -> f64`; `BidModel::predict(&self, inputs: &[f32]) -> f32`.

- [ ] **Step 1: Write failing tests** in `bid_model.rs`: `encoding_is_trump_relative` (the same hand with clubs and with hearts as trump, suits permuted, gives equal inputs), `rejects_other_inputs_version`, `rejects_a_corrupt_file`, `predict_matches_a_hand_computed_network` (2 inputs, 2 hidden units, known weights), `embedded_model_loads`.
- [ ] **Step 2: Run** `cargo test -p beelot-game bid_model`; expect FAIL (module missing).
- [ ] **Step 3: Implement** the signatures above. JSON: `{ "inputs_version", "seed", "layers": [{ "weights": [[f32]], "bias": [f32] }] }`, ReLU between layers, linear output; a single layer is the linear baseline. Encoding rotates suits so the trump suit comes first and the others follow in a fixed order; all trumps and no trumps use their own rank orders.
- [ ] **Step 4: Run** the tests; expect PASS. Run `cargo clippy -p beelot-game --all-targets -- -D warnings`.
- [ ] **Step 5: Commit** `feat: add the learned bid model's inference`.

### Task 2: Self-play export with played-out labels

**Files:** Create `crates/beelot-arena/src/bid_data.rs`, `src/bin/bid_export.rs`; modify `crates/beelot-arena/src/lib.rs`, `crates/beelot-game/src/bot/bid_rollout.rs` (make `play_out` and `score_for` `pub` so the arena reuses them, no copy).

**Interfaces:**
- Consumes: `bid_rollout::play_out`, `score_for`; `BiddingState`, the arena's seeded dealing.
- Produces: `pub struct BidRow { seed, seat, dealer, hand, auction, scores: Vec<(Trump, i32, i32)>, pass: i32 }` with `serde::Serialize`; `pub fn export(seed_from: i64, deals: u32, bots: &[&str], out: &mut impl Write) -> io::Result<u64>` (rows written). Binary: `bid_export --seed-from N --deals N --out PATH`.

- [ ] **Step 1: Write failing tests** `export_is_repeatable_for_a_seed` (two runs, byte-equal), `row_has_a_label_per_legal_bid` (levels from `max(80, highest + 10)` to 160 for each allowed trump; all trumps/no trumps present only when the option is on), `pass_label_is_zero_when_nobody_bid`, `label_equals_a_direct_play_out` (one row recomputed with `play_out` and `score_for`).
- [ ] **Step 2: Run** `cargo test -p beelot-arena bid_data`; expect FAIL.
- [ ] **Step 3: Implement** `export`: for each seeded deal, run the auction with the bots rotating over `current`, `challenging` and the styled Relaxed bots (US-239); at every bidding turn of a seat that is not holding the partner's contract, emit one `BidRow` with the played-out scores of every legal bid and of passing.
- [ ] **Step 4: Run** the tests; expect PASS. Time 10,000 deals and write the rate in the spec's "Result".
- [ ] **Step 5: Document** the line format in `pages/docs/arena.html`. **Commit** `feat: export bid self-play data from the arena`.

### Task 3: Trainer and held-out report

**Files:** Create `crates/beelot-arena/src/bid_train.rs`, `src/bin/bid_train.rs`.

**Interfaces:**
- Consumes: `BidRow` lines, `bid_model::encode`.
- Produces: `pub struct TrainOptions { hidden: usize, epochs: u32, seed: u64, rate: f32 }`; `pub fn train(rows: &[BidRow], options: &TrainOptions) -> (BidModel-json String, Report)`; `Report { train_mse, validation_mse, baseline_mse }` where the baseline predicts the row mean per trump; a linear fit through `hidden = 0`. Binary: `bid_train --data PATH --validation PATH --hidden N --out PATH`.

- [ ] **Step 1: Write failing tests** `training_is_deterministic_for_a_seed`, `network_fits_a_synthetic_target_better_than_the_mean` (rows whose label is a known function of the hand), `output_loads_in_the_game_crate` (`BidModel::from_json` accepts the written string), `hidden_zero_gives_a_linear_model`.
- [ ] **Step 2: Run** `cargo test -p beelot-arena bid_train`; expect FAIL.
- [ ] **Step 3: Implement** plain seeded minibatch SGD with squared error over one row per `(trump, level)` plus one per pass; shuffle with `SplitMix64`.
- [ ] **Step 4: Run** the tests; expect PASS.
- [ ] **Step 5: Commit** `feat: train the bid model in the arena`.

### Task 4: Choose and ship the model

**Files:** Modify `crates/beelot-game/src/bot/bid_model.json`; modify the spec's "Result" section.

- [ ] **Step 1: Export** 200,000 deals for training and 20,000 for validation (disjoint seeds, none in 1..=1000, which the arena uses). **Step 2:** train linear and `hidden = 64`; double the training data until the validation error improves by 1% or less; keep the network only if its validation error beats the linear model's. **Step 3:** copy the model into `bid_model.json` (under 100 KB, assert it in a test `embedded_model_is_small`). **Step 4:** record sizes, errors and times in the spec. **Step 5: Commit** `feat: ship the trained bid model`.

### Task 5: Relaxed bot uses the model

**Files:** Modify `bot/rule_based.rs` (`contree_decision`), `bot/style.rs` (margins in score points), `bot/mistake.rs` if the bid mistake reads the estimate.

**Interfaces:** Consumes `BidModel::embedded`, `value`, `pass_value`. Produces the same `AuctionDecision`s as before.

- [ ] **Step 1: Write failing tests** in `rule_based.rs`: `learned_bid_beats_passing_by_the_margin` (a strong hand bids the model's best `(trump, level)`), `weak_hand_passes`, `no_bid_above_160_or_below_the_highest`, `all_trumps_off_never_bids_them`, `unusable_model_falls_back_to_the_rules` (a strategy built with no model equals today's decision on the fixtures), `bid_mistakes_still_name_a_shortfall` (US-240 behaviour on the new estimate). Keep the existing rule tests green by building strategies with no model.
- [ ] **Step 2: Run** `cargo test -p beelot-game rule_based`; expect FAIL.
- [ ] **Step 3: Implement**: choose the best `(trump, level)` by `value`, bid if it beats `pass_value` by the style's margin, else coinche/pass as now. Partner-holds-contract and non-Contrée paths untouched.
- [ ] **Step 4: Run** the tests, then the fixture replays (`cargo test -p beelot-game`); expect PASS.
- [ ] **Step 5: Commit** `feat: let the Relaxed bot bid by the learned evaluation`.

### Task 6: Challenging bot uses the model

**Files:** Modify `bot/bid_rollout.rs`, `bot/sampling.rs`.

**Interfaces:** `best_bid` keeps its signature plus `model: Option<&BidModel>`; new constants `MODEL_KEEP: usize` (contracts kept for rollouts) and `MODEL_WEIGHT: f64` (blend), both fitted in Task 8.

- [ ] **Step 1: Write failing tests**: `model_ranking_keeps_only_the_best_contracts_for_rollouts` (count of played-out contracts equals `MODEL_KEEP`), `fewer_than_min_samples_bids_by_the_model_alone`, `same_view_same_call_with_the_model`, `without_a_model_the_decision_is_unchanged` (equals today's `best_bid`).
- [ ] **Step 2: Run** `cargo test -p beelot-game bid_rollout`; expect FAIL.
- [ ] **Step 3: Implement**: rank `(trump, level)` by `value`; roll out only the top `MODEL_KEEP` trumps; compare `MODEL_WEIGHT * model + (1 - MODEL_WEIGHT) * rollout_mean` with the blended passing value, with the margin replacing `BID_MARGIN`.
- [ ] **Step 4: Run** the tests; check a decision stays inside 200 ms in the existing budget test.
- [ ] **Step 5: Commit** `feat: let the Challenging bot bid with the learned evaluation`.

### Task 7: Arena bots and the `bots` job check

**Files:** Modify `bot/arena.rs`, `crates/beelot-arena` tests, `.github/workflows/ci.yml` only if the job lists bots explicitly.

- [ ] **Step 1: Write failing tests** `unknown_bot_names_are_rejected_still`, `relaxed_learned_and_challenging_learned_exist`, `relaxed_learned_does_not_lose_to_current` (small seeded run, as the existing limits do).
- [ ] **Step 2: Run**; expect FAIL. **Step 3:** add `relaxed-learned` and `challenging-learned`; `current` stays the rule-based bot. **Step 4:** run the tests. **Step 5: Commit** `feat: add the learned bots to the arena`.

### Task 8: Fit, measure, write up, document

**Files:** Modify the spec's "Result", `pages/docs/arena.html`, `pages/docs/develop.html` if the retraining command needs a mention, `docs/improvement-ideas.md`.

- [ ] **Step 1:** fit `MODEL_KEEP`, `MODEL_WEIGHT` and the margins on validation seeds (not the final ones). **Step 2:** run `relaxed-learned` vs `current` and `challenging-learned` vs `challenging`, 300 duplicate deal pairs per seed on at least three final seeds, Contrée with announcements and all trumps on; put the table in the spec as US-237's. **Step 3:** if the Challenging interval is not above 0, revert `challenging-learned`'s wiring to the rollouts and say so in the spec. **Step 4:** document the export/train/retrain commands in `pages/docs/arena.html`; mark idea 6 done in `docs/improvement-ideas.md`. **Step 5:** run `cargo fmt --check`, clippy, `cargo test --workspace`; **commit** `docs: record the learned bidding results`.

## Self-review

Spec coverage: model and format (1, 2, 3), data size and stopping rule (4), Relaxed (5), Challenging with fallback and the opt-out clause (6, 8), arena bots and the job check (7), documentation and results (2, 8). The inputs version fallback and the passing value are in Tasks 1, 5 and 6. Names match across tasks (`BidModel::value`, `pass_value`, `embedded`, `MODEL_KEEP`, `MODEL_WEIGHT`).
