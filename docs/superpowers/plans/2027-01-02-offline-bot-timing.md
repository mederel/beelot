# Bot timing on the device: implementation plan (US-304)

Spec: `docs/superpowers/specs/2027-01-02-offline-bot-timing-design.md`.

1. `play_match` returns `Turn { elapsed, bot_turns }`; tests use its length. Done.
2. `examples/bot_timing.rs`: per action and per bot turn (estimate). Done.
3. Checks: fmt, clippy, `cargo test -p beelot-device`, release run of the example.
4. Left to E: run the example's logic on one mid-range Android phone once an app exists (US-307).
