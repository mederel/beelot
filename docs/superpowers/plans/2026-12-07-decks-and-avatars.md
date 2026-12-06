# Plan: more card faces and an avatar (US-235)

Design: `docs/superpowers/specs/2026-12-07-decks-and-avatars-design.md`. Issue #561.

1. **Table rules** (`beelot-table`): `AVATARS`, `known_avatar`, `Seat.avatar`, `Lobby::set_avatar`, `Event::AvatarSet`,
   `Action::Avatar`; tests `seats_tests.rs` and `tests/avatar.rs`.
2. **Server**: `SeatView.avatar` in the snapshot; migration `0018_account_look.sql`; `accounts::set_look`; `avatar` and `cardFaces`
   in `GET /api/account` and the data download; `PUT /api/account/look`; tests in `tests/db.rs` and `tests/sessions.rs`.
3. **Decks** (frontend): `FaceSet` with four values, `SPANISH_SHAPES`, the inks in `app.css`, `Suit.svelte` and
   `PlayingCard.svelte`; contrast test.
4. **Avatars** (frontend): `avatars.ts`, the eight drawings in `Avatar.svelte`, the avatar at `Seat.svelte` and `LobbyPanel.svelte`;
   `seats` carry `avatar` (`game.svelte.ts`, `lobby-model.ts`); the page sends the `avatar` action once for each avatar.
5. **Settings and account**: `settings.avatar`, `setAvatar`, `beelot.avatar`; the card faces and avatar pickers in `Settings.svelte`;
   `saveLook` and the adoption of the account's look in `account.svelte.ts`.
6. **Texts**: sixteen new texts in the eight languages; the privacy policy (en, fr, nl) and `storage.test.ts`.
7. **Checks**: `tests/suits/decks.test.ts`, the stores' tests, the layout checks of a trick with every deck; `npm run build`.
8. **Docs**: `pages/docs/develop.html` (faces and avatars), `schieber.html` (the Swiss faces' setting).
