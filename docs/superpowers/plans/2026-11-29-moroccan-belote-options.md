# Moroccan Belote as rule options of Classic — Implementation Plan (US-225)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Play Moroccan Belote on Beelot as a set of rule options of `Variant::Classic` (issue #519), with the
default (classic) rules unchanged and every option pinned by a unit test in `beelot-game`.

**Architecture:** A new `ClassicRules` struct in `beelot-game/src/card.rs` (like `KlaverjasRules`/`SchieberRules`)
carries the options: `direction` (clockwise default / counter-clockwise Moroccan), `capot_points` (250 default /
252), `belote_points` (20), `forced_jack` (off / on, "الفورص"). It flows `BiddingState` → `GameBoard` →
`scoring::score`, and `Lobby` → table → server API → the creation form, following exactly the existing
`klaverjas_rules` plumbing. What S1 (rasderb.com, read in full) showed to be identical to Classic — deal 5+upturned,
two bidding rounds with redeal, trump jack 20/nine 14, 162 = 152 + der, failed contract gives the opponents 162 +
announcements while the taker keeps its belote, target 1000, the announcements table — needs no code, only unit
tests that lock it.

**Tech Stack:** Rust workspace (`beelot-game`, `beelot-table`, `beelot-server`, `beelot-arena`), axum, serde;
frontend Svelte 5 + TypeScript + Tailwind in `crates/beelot-server/web/` (build writes the committed `static/`).

Design: `docs/superpowers/specs/2026-11-26-moroccan-belote-design.md` (updated 2026-11-29 with the sources read in
full). Issue: #519.

## Task 0: docs (spec update + this plan)

- [ ] Update `docs/superpowers/specs/2026-11-26-moroccan-belote-design.md` (done: sources read in full, open
  questions settled, the options table).
- [ ] Write this plan.
- [ ] Commit: `docs: settle the Moroccan Belote spec and plan US-225 (US-225)`.

## Task 1: `ClassicRules` and `Direction` in beelot-game (TDD)

**Files:** Modify `crates/beelot-game/src/card.rs`, `crates/beelot-game/src/lib.rs`.

- [ ] Write failing test in `card.rs` tests: `ClassicRules::default()` is clockwise, capot 250, belote 20,
  `forced_jack == false`; `ClassicRules::moroccan()` is counter-clockwise, capot 252, belote 20, forced jack on;
  serde round-trip of both; a JSON without the new fields deserializes to the default (storage compatibility).
- [ ] Implement:

```rust
/// The direction the seats are played in around the table (US-225).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Direction {
    /// Seats 0..3 are numbered clockwise and play seat+1 (the default).
    #[default]
    Clockwise,
    /// Moroccan Belote (US-225): play runs counter-clockwise, seat-1; forehand is the dealer's right.
    CounterClockwise,
}

impl Direction {
    /// The seat that plays after `seat` among `seats` seats.
    pub fn next(self, seat: Seat, seats: usize) -> Seat {
        match self {
            Direction::Clockwise => (seat + 1) % seats,
            Direction::CounterClockwise => (seat + seats - 1) % seats,
        }
    }
    /// The seat that plays before `seat` (the cutter, the previous dealer).
    pub fn prev(self, seat: Seat, seats: usize) -> Seat {
        match self {
            Direction::Clockwise => (seat + seats - 1) % seats,
            Direction::CounterClockwise => (seat + 1) % seats,
        }
    }
}

/// The rule options of a Classic Belote table (US-225): Moroccan Belote is the counter-clockwise direction,
/// the 252 capot and the forced take on an upturned jack; everything else is Classic's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ClassicRules {
    pub direction: Direction,
    pub capot_points: i32,
    pub belote_points: i32,
    pub forced_jack: bool,
}

impl Default for ClassicRules {
    fn default() -> Self {
        ClassicRules { direction: Direction::Clockwise, capot_points: 250, belote_points: 20, forced_jack: false }
    }
}

impl ClassicRules {
    /// The Moroccan rules (S1, rasderb.com read in full 2026-11-29).
    pub fn moroccan() -> Self {
        ClassicRules { direction: Direction::CounterClockwise, capot_points: 252, belote_points: 20, forced_jack: true }
    }
}
```

- [ ] Export `ClassicRules` and `Direction` from `lib.rs` (`pub use card::{...}`).
- [ ] Run `cargo test -p beelot-game card` — green; `cargo test -p beelot-game` still green.
- [ ] Commit: `feat: the ClassicRules options (direction, capot, belote, forced jack) (US-225)`.

## Task 2: direction and forced jack in the auction (TDD)

**Files:** Modify `crates/beelot-game/src/bidding.rs`, `crates/beelot-game/src/error.rs`, add
`crates/beelot-game/tests/moroccan.rs`.

- [ ] Failing tests in `tests/moroccan.rs` (integration, like `tests/klaverjas.rs`): with
  `BiddingState::new(Variant::Classic, 0, rng).with_classic_rules(ClassicRules::moroccan())`, the first bidder is
  seat 3 (the dealer's right), passes advance the active seat 3 → 2 → 1 → 0, a take in round 2 completes the
  board, and the board's first leader is the taker's... (per board task) — assert `forehand() == 3`; after three
  passes in round 1 the active seat is back to 3 with `round() == 2`; when the upturned card is a jack and
  `forced_jack`, `pass(first_bidder)` in round 1 returns an error (new `GameError::ForcedTake`) while other seats
  may pass.
- [ ] Implement in `bidding.rs`: field `classic_rules: ClassicRules`, `with_classic_rules`, `classic_rules()`;
  replace the `+ 1` / `- 1` seat arithmetic in `pass`, `choose_trump`, `redeal`, `deal`, `first_bidder`, `bid`
  paths that concern Classic/Klaberjass by `self.direction().next/prev(...)` (keep Contrée etc. clockwise);
  `deal()` deals packets from `direction.next(dealer)` onwards and turns the up card for Classic/Klaberjass as
  before; `redeal()` rotates the dealer with `direction.next` and gathers hands in play order; the forced-jack
  check in `pass` for `Variant::Classic` with `forced_jack` and `round == 1` and the upturned card's rank is
  `Rank::Jack` and `seat == first_bidder()` → `Err(GameError::ForcedTake)`.
- [ ] Run `cargo test -p beelot-game moroccan` (red before the fix), then full `cargo test -p beelot-game` — the
  existing tests and fixtures must still pass unchanged (default rules).
- [ ] Commit: `feat: counter-clockwise play and the forced take on an upturned jack in the auction (US-225)`.

## Task 3: direction, belote points and capot in the board and scoring (TDD)

**Files:** Modify `crates/beelot-game/src/board.rs`, `crates/beelot-game/src/scoring.rs`, extend
`crates/beelot-game/tests/moroccan.rs`.

- [ ] Failing tests: a Moroccan board (`GameBoard::from_bidding(...).with_classic_rules(ClassicRules::moroccan())`
  or a new constructor parameter — follow the existing style) starts with `active_seat() == dealer's right` and
  after a played card advances counter-clockwise; the belote bonus added is `belote_points` (20); a capot round
  scores 252 (not 250) for the capot team; a failed contract awards the defence 162 + announcements and the taker
  keeps its belote; the per-deal card total is 162 with the der; trump jack is 20 and nine 14 (`rules::points`);
  the announcements table is tierce 20 / quarte 50 / cent 100 / carré 100-150-200 with no carré of 8s or 7s;
  the default target of Classic is 1000.
- [ ] Implement: `GameBoard` field `classic_rules` (default), setter used by `BiddingState::choose_trump` when
  completing a Classic board; `active` init and `play()` advance via `classic_rules.direction.next(...)`;
  `register_belote` adds `classic_rules.belote_points`; `scoring::score` takes the capot base from a new
  `Totals.capot_points` (set from the board's rules; 250 default) instead of the hardcoded 250 — keep Bela's 252
  path as is.
- [ ] Run the new tests red→green; full `cargo test -p beelot-game` and `cargo test --workspace` for the fixtures.
- [ ] Commit: `feat: Moroccan direction, belote value and 252 capot in the round engine (US-225)`.

## Task 4: carry the options through beelot-table (TDD)

**Files:** Modify `crates/beelot-table/src/seats.rs`, `seats_tests.rs`, `table.rs`, `actions.rs`, `event.rs`,
`messages.rs`, `refusal.rs`.

- [ ] Failing tests in `seats_tests.rs` (mirror the klaverjas ones): `Lobby::private(...).classic_rules()` is the
  default on Classic; only the owner of a private table may `set_classic_rules` before the start; a public table
  refuses; a stored table without the field reads the default; `with_classic_rules` builder.
- [ ] Implement: `Lobby.classic_rules: ClassicRules` field + getter (only when `variant == Variant::Classic`,
  else default) + `set_classic_rules(seat, rules)` with the same refusal rules as `set_klaverjas_rules` +
  `with_classic_rules`; `table.rs` `deal()` passes `.with_classic_rules(self.lobby.classic_rules())`; the table's
  stored fields (serde, `#[serde(default)]`) gain `classic_rules`; `actions.rs`/`event.rs` gain the
  `SetClassicRules` action/event like the others; `messages.rs` makes the "next to speak" line direction-aware.
- [ ] Run `cargo test -p beelot-table` — green.
- [ ] Commit: `feat: the Classic rule options on a table's lobby (US-225)`.

## Task 5: server API and storage

**Files:** Modify `crates/beelot-server/src/routes/tables.rs`, `src/tables/registry.rs`, `src/tables/stream.rs`,
`src/api/snapshot.rs`; add/adjust a server test (see `tests/klaverjas_table.rs`).

- [ ] Failing test in a new `crates/beelot-server/tests/moroccan_table.rs`: creating a private Classic table with
  `classicRules: MOROCCAN` persists and is reported in the lobby snapshot; the create request accepts the field and
  defaults to classic.
- [ ] Implement the plumbing exactly as `klaverjas_rules`; make `snapshot.rs`'s "waiting" seat
  (`(board.active_seat() + 1) % 4`) direction-aware via the board's rules.
- [ ] Run `cargo test -p beelot-server moroccan` (needs Docker for the DB tests only if they run; the table test
  may be DB-free like the klaverjas one — check).
- [ ] Commit: `feat: the Moroccan rules in the table creation API (US-225)`.

## Task 6: bots and arena

**Files:** Modify `crates/beelot-game/src/bot/*` (only where seat order matters: hints solver, memory, rule_based
bidding), `crates/beelot-arena/src/main.rs`, `crates/beelot-arena/src/arena.rs`.

- [ ] Make the bots' "next seat" computations direction-aware where they exist (the partner stays seat+2);
  teach the Classic bot not to pass a forced jack when `forced_jack`.
- [ ] Arena: add a Moroccan Classic run (`--variant moroccan` or extend the choice) to the benchmark, playing
  `ClassicRules::moroccan()` matches.
- [ ] Tests: bot-level test that a Moroccan deal plays to the end; `cargo test --workspace` green; run the arena
  once for the report.
- [ ] Commit: `feat: the bots and the arena play the Moroccan options (US-225)`.

## Task 7: the creation form and i18n

**Files:** `crates/beelot-server/web/src/lib/api/types.ts`, `lib/models/setup-form.ts`, `lib/models/lobby-model.ts`,
`pages/SetupSheet.svelte`, `table/LobbyPanel.svelte`, `lib/i18n/messages.ts`, `lib/i18n/fr.ts`, `lib/i18n/nl.ts`
(and the other locales only if the project convention requires it — fr and nl are the required ones).

- [ ] Add `classicRules?: ClassicRules` to the API types and the setup form; a "Moroccan rules" choice on the
  Classic variant (preset `ClassicRules.moroccan()`), shown in the lobby panel; every new text through `t()` with
  French and Dutch.
- [ ] `npm run check && npm run lint && npm test` in `web/`; `npm run build` and commit the rebuilt
  `crates/beelot-server/static/`.
- [ ] Commit: `feat: offer the Moroccan rules in the table creation form (US-225)` + `build: rebuild the
  static site with the Moroccan options (US-225)`.

## Task 8: documentation

- [ ] Document the Moroccan options in `pages/docs/` (the rules page and the configuration page as fit).
- [ ] Commit: `docs: the Moroccan Belote options (US-225)`.

## Task 9: full checks and PR

- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`; in `web/`:
  `npm ci && npm run check && npm run lint && npm test && npm run build`.
- [ ] Push `feat/us-225-moroccan-belote`, open the PR `feat: play Moroccan Belote as options of Classic (US-225)`
  with `Closes #519`, turn on auto-merge (`gh pr merge <n> --auto --squash`), watch the checks and fix failures.
