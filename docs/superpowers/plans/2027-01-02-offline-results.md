# Offline results stay out of ratings: implementation plan (US-305)

Spec: `docs/superpowers/specs/2027-01-02-offline-results-design.md`.

1. Add `an_offline_solo_game_with_four_humans_is_never_rated` to `history/rated.rs`.
2. Run `cargo test -p beelot-server rated` (no Docker needed for unit tests) and fmt/clippy.
