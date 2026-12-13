# Mistake Trend Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Keep the costly cards of every finished solo round of a signed-in player and show their weekly rate and most frequent kinds on the statistics page.

**Architecture:** `costly_cards` learns the hint reason of the better card. A bounded in-memory queue and one background worker (own concurrency gate) analyse each finished solo round and write `mistake_round` / `mistake_card` rows. `/api/statistics` aggregates them; the export lists them; the account's foreign keys delete them.

**Tech Stack:** Rust (axum, sqlx/MariaDB, Testcontainers), Svelte 5, TypeScript, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-13-mistake-trend-design.md`

## Global Constraints

- Analysis budget 4 s per round, as `ANALYSIS_BUDGET` in `routes/tables.rs`; costly means 10 points or more (`COSTLY_POINTS`).
- Queue bounded (32); a full queue drops the round and logs `warn`. Worker gate `limits.max_concurrent_mistake_solves`, default 1, separate from `SolverGate`.
- Only solo (`TableKind::Local`), four-seat (`has_hints`) rounds, only the one human's cards, only when that seat has an account.
- Weeks are the Monday's date in UTC, the last 26 weeks. `GET /api/statistics` keeps answering `sign-in-required` to guests.
- Export format string `beelot-export-3` gains `mistakeRounds` additively; deletion by `ON DELETE CASCADE`, no code.
- CSP: no inline style or `{@html}`; every text through `t()` with `fr.ts`, `nl.ts` and the other seven language files (`ar bg de el hr hy it`).
- `Cargo.lock` unchanged (no new dependency). Every commit GPG-signed (`-S`), Co-Authored-By trailer.

## Review Focus

- A round with no costly card still counts as a round (the rate's denominator): test in Task 2.
- Budget spent before every card is examined: row stored with `complete = false`, still counted: Task 3.
- Worker busy or queue full at a burst of round ends: the table never waits, the round is dropped: Task 3.
- Two rounds ending in the same week and one in an empty week between: the chart shows the gap week as 0 rounds, not as a rate of 0: Task 4 (SQL) and Task 5 (chart).
- A player with fewer than three weeks of data, and one with none: list and empty state, no broken chart: Task 5.

---

## File Structure

- `crates/beelot-game/src/bot/review.rs` — `CostlyCard.reason`.
- `crates/beelot-server/migrations/0019_mistake_round.sql` — the two tables.
- `crates/beelot-server/src/db/mistakes.rs` — insert, weekly and kind aggregates, export rows.
- `crates/beelot-server/src/mistakes.rs` — queue, worker, `MistakeSink` handle in `AppState`.
- `crates/beelot-server/src/tables/task.rs` — the hook at a round's end.
- `crates/beelot-server/src/routes/statistics.rs`, `privacy/export.rs`, `config.rs`, `app.rs` — wiring.
- `web/src/lib/models/mistake-trend.ts`, `web/src/pages/Stats.svelte`, `i18n/*.ts`, `e2e/key-screens.spec.ts`.
- Docs: `pages/docs/configuration.html`, the privacy page text (`web/src/pages/Privacy.svelte` and its i18n).

### Task 1: The reason of the better card

**Files:** Modify `crates/beelot-game/src/bot/review.rs`, `crates/beelot-server/src/api/analysis.rs`, `crates/beelot-server/src/routes/tables.rs`; test in `review.rs`'s test module.

**Interfaces:**
- Produces: `CostlyCard { …, pub reason: CardReason }` where `reason` is `card_reason(view, best)` for the player's `PlayView` at that position; `CostlyCardView.reason: CardReason`.

- [ ] **Step 1: Failing test** `a_costly_card_names_the_reason_of_the_better_card`: take an existing costly-card fixture from the module's tests; assert every `CostlyCard.reason == card_reason(&view, card.best)` for the view rebuilt as `play_reasons` does.
- [ ] **Step 2:** `cargo test -p beelot-game a_costly_card_names` — FAIL (no field).
- [ ] **Step 3:** Extract the `PlayView` construction of `play_reasons` into a private `fn view_at(tricks, trump, variant, declaring_seat, trick, position) -> PlayView` and use it from both; `costly_cards` takes `variant` and `declaring_seat` too (callers: the `analysis` route passes `input.variant`, `input.declarer`). Add the field to `CostlyCardView` (serde camelCase, already the case).
- [ ] **Step 4:** `cargo test -p beelot-game && cargo test -p beelot-server api_contract` — PASS; update the contract fixture if it lists the analysis fields.
- [ ] **Step 5:** Commit `feat: name the reason of the better card in the analysis`.

### Task 2: Storage

**Files:** Create `migrations/0019_mistake_round.sql`, `src/db/mistakes.rs`; modify `src/db/mod.rs`; test in `tests/db.rs` (follow its Testcontainers helpers).

**Interfaces:**
- Produces:
  - `pub struct NewRound { account: Uuid, variant: Variant, played_at: OffsetDateTime, complete: bool, cards: Vec<NewCard> }`, `NewCard { trick: u8, position: u8, points_lost: i32, reason: CardReason }`;
  - `pub async fn insert_round(pool: &MySqlPool, round: &NewRound) -> Result<(), sqlx::Error>`;
  - `pub async fn weekly(pool, account: Uuid, since: OffsetDateTime) -> Result<Vec<WeekRow>, _>` with `WeekRow { week: Date, rounds: i64, costly: i64, points_lost: i64 }`;
  - `pub async fn kinds(pool, account, since) -> Result<Vec<KindRow>, _>` with `KindRow { reason: String, count: i64 }` ordered by count desc, reason asc;
  - `pub async fn rounds_of(pool, account) -> Result<Vec<StoredRound>, _>` for the export, newest first.

- [ ] **Step 1: Failing tests** in `tests/db.rs`: `an_empty_round_counts_as_a_round` (one round, no cards ⇒ `weekly` gives rounds 1, costly 0); `weeks_start_on_monday_utc` (rounds on a Sunday 23:59 and the next Monday 00:00 fall in different weeks); `deleting_the_account_deletes_its_rounds` (rows gone from both tables).
- [ ] **Step 2:** Run them — FAIL (module missing).
- [ ] **Step 3:** Write the migration as in the spec (`mistake_round(id BIGINT AUTO_INCREMENT, account_id, variant, played_at, complete, costly_count)`, index `(account_id, played_at)`; `mistake_card(round_id, trick, position, points_lost, reason)`, both FKs `ON DELETE CASCADE`) and the queries. Week = `DATE_SUB(DATE(played_at), INTERVAL WEEKDAY(played_at) DAY)`; set the session time zone to UTC as the other time queries do.
- [ ] **Step 4:** `cargo test -p beelot-server --test db mistake` — PASS.
- [ ] **Step 5:** Commit `feat: store the costly cards of analysed rounds`.

### Task 3: Queue, worker and hook

**Files:** Create `src/mistakes.rs`; modify `src/config.rs`, `src/app.rs`, `src/tables/task.rs`, `src/lib.rs`; tests `tests/mistake_worker.rs`.

**Interfaces:**
- Consumes: `db::mistakes::insert_round`, `ReviewInput`, `costly_cards`.
- Produces: `pub struct MistakeQueue` with `pub fn offer(&self, account: Uuid, input: ReviewInput, at: OffsetDateTime) -> bool` (false when dropped, never blocks); `pub fn spawn(pool: MySqlPool, gate_size: usize) -> MistakeQueue`; `limits.max_concurrent_mistake_solves: usize` (default 1, env var named like its siblings).

- [ ] **Step 1: Failing tests:** `a_full_queue_drops_the_round_without_waiting` (queue of capacity 1 with a blocked worker: second `offer` returns false at once); `an_analysed_round_is_stored_even_without_costly_cards`; `a_round_cut_by_the_budget_is_stored_incomplete` (budget injected as a parameter of an inner `analyse(input, budget)`).
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3:** Implement with a bounded `tokio::sync::mpsc` (32) and one task that takes a `Semaphore` permit, solves in `blocking(...)` with `ANALYSIS_BUDGET` (move the constant to `mistakes.rs` and import it in `routes/tables.rs`), maps to `NewRound` and inserts; failures are logged, never panic. In `task.rs`, at publish time, when the board's round has newly finished (remember the last round offered per task, as the stream recorder remembers its position) and `review_input(Actor::Device)` is `Ok` and the human seat's lobby entry has an account, call `offer`. Find the seat's account via the lobby seat; the exact accessor is the builder's to confirm.
- [ ] **Step 4:** Run the new tests and `cargo test -p beelot-server tables` — PASS (no existing table test changes behaviour).
- [ ] **Step 5:** Commit `feat: analyse every finished solo round in the background`.

### Task 4: Statistics, export and privacy text

**Files:** Modify `src/routes/statistics.rs`, `src/privacy/export.rs`, `tests/` export and statistics tests, `pages/docs/configuration.html`, the privacy page sources.

**Interfaces:**
- Produces: `PlayerStatistics`' response gains `mistakes: { weeks: [{ week: "YYYY-MM-DD", rounds, costly, pointsLost }], kinds: [{ reason, count }], analysedRounds }`, weeks ascending, only weeks that have rounds; `DataExport.mistake_rounds: Vec<MistakeRound>` (`playedAt`, `variant`, `complete`, `cards: [{trick, position, pointsLost, reason}]`).

- [ ] **Step 1: Failing tests:** `statistics_include_the_weekly_mistakes_and_kinds` (two rounds in one week, one in a later week; assert weeks and the kind order); `the_export_lists_the_mistake_rounds`; `a_guest_still_gets_sign_in_required`.
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3:** Wire the aggregates into `statistics()` (last 26 weeks) and the export; list the variable in `configuration.html`; add the data, purpose and legal basis to the privacy page and its translations.
- [ ] **Step 4:** `cargo test --workspace` — PASS; `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`.
- [ ] **Step 5:** Commit `feat: show and export the mistake statistics`.

### Task 5: The chart and the Stats section

**Files:** Create `web/src/lib/models/mistake-trend.ts` (+ `.test.ts`); modify `Stats.svelte`, `web/src/lib/i18n/{ar,bg,de,el,fr,hr,hy,it,nl}.ts`, `e2e/key-screens.spec.ts`, `e2e/mock.ts`.

**Interfaces:**
- Produces: `trendPoints(weeks: MistakeWeek[], width: number, height: number): { x: number; y: number; week: string; rate: number }[]` (rate = costly / rounds; weeks without rounds are absent, not zero); `kindRows(kinds): { reason: string; count: number }[]`; `showChart(weeks): boolean` (true from three weeks).

- [ ] **Step 1: Failing tests** in `mistake-trend.test.ts`: `a_week_without_rounds_is_not_a_point`, `the_chart_needs_three_weeks`, `the_rate_is_costly_per_round`, `no_weeks_is_an_empty_list`.
- [ ] **Step 2:** `npm test -- mistake-trend` — FAIL.
- [ ] **Step 3:** Implement the model; add the "My mistakes" section: SVG polyline with `role="img"` and an `aria-label`, a visually available table of weeks, the kinds list using the hint reasons' existing texts, an empty state "Play a few solo rounds and your progress appears here", and "N rounds partly analysed" when relevant. Only `style:` directives. Add every new text to all nine language files. Extend the mock statistics and add the section to `key-screens.spec.ts` (empty and filled) so the device matrix covers it.
- [ ] **Step 4:** In `crates/beelot-server/web/`: `npm run check && npm run lint && npm test && npm run build`; run the new e2e spec (needs the server and MariaDB) — PASS, then regenerate only the screenshot baselines of the Stats screens.
- [ ] **Step 5:** Commit `feat: chart my mistakes over time`.

### Task 6: Ship

- [ ] **Step 1:** Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, and the frontend commands; report any that could not run.
- [ ] **Step 2:** `git fetch origin main:main`, rebase on `main`, push, open a PR titled `feat: track my mistakes over time` with `Closes #569` on its own line and the Claude Code footer; `gh pr merge <n> --auto --squash`; watch the checks.

## Self-review

Spec coverage: trigger/queue/gate (3), kind (1), storage (2), API (4), export/deletion/privacy (2, 4), UI and languages (5), tests (each task), docs (4). Names are the same across tasks (`NewRound`, `weekly`, `kinds`, `MistakeQueue`, `trendPoints`). Native review of the six non-FR/NL translations is left to the user, as in earlier stories.
