# Bots: scale the thinking effort to the server's load (US-242) — plan

Spec: `docs/superpowers/specs/2026-12-13-bot-load-scaling-design.md`.

1. `beelot-game`: `bot/load.rs` (gauge, guard, `scaled`, cores, observer) with its unit tests.
2. `beelot-game`: `SamplingStrategy` uses it (`search` and `best_bid` return the samples used); a test that a lone
   search is unchanged (the arena's results do not move).
3. `beelot-game`: `tests/bot_load.rs`, the load test.
4. `beelot-server`: `Config.bot_cores` from `BEELOT_BOT_CORES`, set at start; the two histograms and the observer in
   `metrics.rs`; tests of the config.
5. `pages/docs/configuration.html`: the variable; `docs/improvement-ideas.md`: mark US-242 done.
6. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`; commit; PR (`Closes #568`),
   auto-merge.
