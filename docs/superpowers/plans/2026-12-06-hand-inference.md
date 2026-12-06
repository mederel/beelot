# Plan: infer the hidden hands (US-238)

Spec: `docs/superpowers/specs/2026-12-06-hand-inference-design.md`.

1. `PlayView.auction`, `GameBoard::with_auction`, set in `BiddingState` on completion; fix the test and review/replay
   constructors. Done when the workspace builds and the fixtures still load.
2. `bot/prior.rs` with unit tests: a bid, a higher bid, a bid in another suit, a pass (and the partner's), a coinche, a
   discard, the floor.
3. `try_deal` weighs by the prior; `with_inference(false)` and the arena bot `no-inference`; document the bot in
   `pages/docs/arena.html`.
4. Sampler test: with a bid in spades, the bidder holds the jack of spades more often in the samples than without.
5. Measure `challenging` against `no-inference` in the arena, tune the weights, report the result on the pull request.
6. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`; open the pull request
   (`feat:`, `Closes #564`), auto-merge.
