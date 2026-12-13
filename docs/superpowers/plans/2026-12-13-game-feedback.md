# Report a problem or rate a game from the app (US-245) — plan

Spec: `docs/superpowers/specs/2026-12-13-game-feedback-design.md`.

1. Server: migration `0020`, `db/feedback.rs` (upsert), test against MariaDB.
2. Server: `routes/feedback.rs` (`POST /api/feedback/fun`, validation, 204), `repositoryUrl` in `/api/version`; route tests.
3. Client model `game-feedback.ts` (state, cooldown, issue URL) with unit tests; the key in `storage.ts`.
4. Client: `api` call, `FeedbackPrompt.svelte` in `MatchEnd.svelte`, `ReportLink.svelte` in the home footer and the match end.
5. i18n: every new text in all the language files; policy section and storage key in `privacy-policy.json`.
6. Layout check of the match end with the prompt; `npm run check && lint && test && build`.
7. `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`; docs; PR `feat:` with `Closes #571`, auto-merge.
