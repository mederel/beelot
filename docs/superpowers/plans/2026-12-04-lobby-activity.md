# Players and tables active in the lobby implementation plan (US-229)

Spec: `docs/superpowers/specs/2026-12-04-lobby-activity-design.md`.

1. [x] `tables/matchmaking.rs`: `LobbyActivity` and `TableRegistry::lobby_activity()`, with its registry test first.
2. [x] `config.rs`, `app.rs`: `limits.lobby_activity_cache` and the `lobby_activity` cache in `AppState`.
3. [x] `routes/lobby.rs`: `GET /api/lobby/activity`; register it in `routes/mod.rs`; router tests in
   `tests/lobby_activity.rs`.
4. [x] `Public.svelte`: fetch the counts on mount and show them; the two texts in every language's dictionary.
5. [x] `e2e/key-screens.spec.ts`: layout checks of the lobby with the counts, in the default language and in Arabic.
6. [x] `npm run build`, commit the rebuilt `static/`.
7. [x] `docs/improvement-ideas.md`: mark the social proof done (play hours left open).
8. [x] Run fmt, clippy, the Rust tests and the frontend checks.
