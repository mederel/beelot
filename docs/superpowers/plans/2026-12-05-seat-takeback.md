# Seat takeback and reconnection metrics (US-233): plan

Design: `docs/superpowers/specs/2026-12-05-seat-takeback-design.md`.

1. **Lobby** (`seats.rs`): `Seat.takeback` and `Seat.gone`; `reconnect` accepts a human's bot-held seat; `take_back_seats`;
   `disconnect` and takeover clear `takeback`; `hand_to_bot` marks the seat gone.
2. **Table** (`table.rs`): `Handover`, kept 30 seconds; `give_seats_back` at `TrickCollected` and `Dealt`; observer calls
   from commands only (never while replaying).
3. **Observer** (`observer.rs`): `seat_reconnected`, `seat_taken_over`, `seat_taken_back`, `match_abandoned`, default no-ops.
4. **Server**: metrics and the status page (`metrics.rs`, `routes/admin.rs`), `handovers` and `takingBack` in the snapshot
   (`snapshot.rs`, `published.rs`), contract examples regenerated.
5. **Frontend**: types, a toast per handover, the status line of the waiting player, texts in every language; `npm run build`.
6. **Docs**: the metrics table of `pages/docs/opentelemetry.html`.
7. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (database tests need Docker)
   and the frontend commands.
