# Plan: replay a hand, share it and ask "what if" (US-234)

Design: `docs/superpowers/specs/2026-12-07-hand-replay-design.md`. Issue #560.

## Pull request 1 (`Part of #560`): the backend

1. `beelot-game/src/bot/replay.rs`: `HandRecord`, `validate`, `what_if`, `WhatIf`; unit tests first.
2. `beelot-table`: `Table::hand_record(actor)` from the finished round (as `review_input` does, without its solo-only rule).
3. Migration `0017_shared_hand.sql`; `db/shared_hands.rs` (insert, get by hash, purge expired); retention job.
4. `routes/hands.rs`: the three routes; token generation and hashing; solve gate and rate limit for `what-if`.
5. Retention of expired shared hands in the nightly job (`privacy/retention.rs`).
6. `tests/shared_hands.rs`.
7. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`.

## Pull request 2 (`Closes #560`): the frontend

Replay view, "what if" interaction, share button, route `/hand/{token}` (`SPA_PATHS`), eight texts in every language, layout
checks, rebuilt `static/`.
