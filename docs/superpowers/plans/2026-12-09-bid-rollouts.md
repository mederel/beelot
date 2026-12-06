# Plan: the Challenging bot bids by rolling out sampled hands (US-237)

Design: `docs/superpowers/specs/2026-12-09-bid-rollouts-design.md`. Issue #563. One pull request (`Closes #563`), Rust only.

1. `bot/bid_rollout.rs`: `best_bid` (samples, play-outs, re-scoring by level, comparison with passing).
2. `bot/sampling.rs`: `bid_samples`, `with_bid_samples`, `bid` in `decide_auction`, `auction_fingerprint`; `rule_based.rs`:
   `coinche_or_pass`.
3. `bot/arena.rs`: the `challenging-rule-bidding` bot; `pages/docs/arena.html` lists it.
4. Tests in `tests/sampling.rs` (repeatable, legal, rules at 0 samples, time budget, hint reason).
5. Measure with the arena on two seeds and record them in the design.
6. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`.
