# Discourage leaving a public table implementation plan (US-231)

Spec: `docs/superpowers/specs/2026-12-04-leaver-penalty-design.md`.

1. [x] `beelot-table`: the seats a takeover hands to bots, `humans_only`, `Leaver` in `Outcome`; `tests/leavers.rs` first.
2. [x] `migrations/0013_public_leave.sql`, `db/leaves.rs`.
3. [x] `config.rs`: `leave_window`, `leaves_forgiven`, `leave_wait`, `leave_wait_max`.
4. [x] `history/leavers.rs`: the wait rule with its unit tests.
5. [x] `app.rs`: store the leavers of an outcome.
6. [x] `routes/tables.rs`: refuse a quick match during the wait with the message `leaver-wait`.
7. [x] The message in `messages.rs`, the catalogue, the frontend texts and the recorded English of the page's tests.
8. [x] `tests/public_leave.rs` (needs Docker).
9. [x] `npm run build`, commit the rebuilt `static/`.
10. [x] `docs/improvement-ideas.md`: leave penalty done.
11. [x] Run fmt, clippy, the Rust tests that do not need Docker, and the frontend checks.
