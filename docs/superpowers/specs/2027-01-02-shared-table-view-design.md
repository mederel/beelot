# Shared table view (US-302)

Date: 2027-01-02. Issue #830. Decision: ADR-009 (the device runs the shared engine).

## Goal

The code that builds a player's view of a table (the snapshot the screens read) lives in a crate that the server and the
apps both use. Nothing in it does I/O.

## Design

- New crate `crates/beelot-view` (`beelot-view`). It holds the snapshot code moved verbatim from
  `crates/beelot-server/src/api/snapshot.rs`. Its imports come from `beelot-table` (which already exports `Table`,
  `Handover`, the messages and the reactions) instead of the server's `tables` module. Its dependencies are
  `beelot-game`, `beelot-table`, `serde`, `time`, `uuid`.
- `beelot-server` depends on `beelot-view`; `api/snapshot.rs` re-exports it, so every route keeps its path and its JSON.
- The bot turns: the decision of a bot's play already runs in `beelot-table` (`drive_bots`, `bot_card`,
  `bot_call`). What stays in the server is `tables/task.rs`, the actor that waits for the bot's delay and runs the search
  on the blocking pool with tokio. Those are async and I/O-adjacent, so they cannot move into an I/O-free crate. The
  story's "bot-turn runner" is therefore split: the rules part is already shared, and the timing part is reused by the
  app in US-303/304 through the same `beelot-table` calls.
- No I/O: `crates/beelot-view/tests/purity.rs` checks the dependency graph for web, database, async and HTTP crates,
  the same check `beelot-table` has (US-165). It runs in the normal `cargo test` job, so CI enforces it.

## Acceptance

- Snapshot JSON is unchanged: the existing golden and contract tests (`table_golden`, `api_contract`,
  `spectator_snapshot`, `table_flow`) pass without change.
- The web client needs no change and no new route.
- The purity test passes.
