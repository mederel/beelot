# Players online (US-247): plan

Design: `docs/superpowers/specs/2026-12-13-players-online-design.md`.

1. **Server.** `LobbyActivity.online` from `connected_players()`; `online` in the JSON of `GET /api/lobby/activity`.
   Tests: `tests/lobby_activity.rs` (the body, a stream opens and closes), `registry_tests.rs`.
2. **Texts.** The `players-online` code in the ten message tables; `PAGE_CODES` in `message-codes.test.ts`.
3. **Model and page.** `models/players-online.ts`; the line, the polling and the reserved place in `Home.svelte`.
4. **Tests.** `tests/components/players-online.test.ts`; the layout checks in `e2e/key-screens.spec.ts`.
5. **Verify.** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`,
   `npm run check && npm run lint && npm test && npm run build`, the layout checks in Chromium.
6. **Ship.** Signed commits, PR `feat: show how many players are online (US-247)` with `Closes #575`, auto-merge.
