# Tournaments plan (US-232, issue #558, part 2 of 2)

Spec: `docs/superpowers/specs/2026-12-06-tournaments-design.md`. Part 1 is the merged clubs change (#603).

1. `src/tournament.rs`: `rounds(pairs)`, `bracket(pairs)` (classic seeding, byes resolved, winners placed in the next
   round) and `next(round, slot, rounds)`; unit tests for 2, 3, 4, 5, 8 pairs.
2. `migrations/0016_tournaments.sql`: the three tables of the spec.
3. `src/db/tournaments.rs`: `create`, `find`, `of_club`, `entries`, `register`, `unregister`, `start`, `start_due`,
   `matches`, `set_winner`, `apply_finished`; every function under `traces::db`, lines of at most 100 characters.
4. `src/history/recorder.rs`: after `matches::insert`, `apply_finished` for a private team match with four signed-in
   seats; a failure is logged and never loses the match.
5. `src/routes/tournaments.rs` and wiring in `routes/mod.rs`, `db/mod.rs`, `lib.rs`; the job in `src/jobs.rs`.
6. `tests/tournaments.rs`: sign-in, owner rules, members-only, registration rules, start with byes, a finished table
   recorded through `HistoryRecorder` advancing winners to a champion, manual result, the due-start job.
7. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, the new tests; PR `feat: tournaments in clubs
   (US-232)` with `Closes #558`, auto-merge on.
