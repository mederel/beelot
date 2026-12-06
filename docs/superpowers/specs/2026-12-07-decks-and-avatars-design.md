# Design: more card faces and an avatar (US-235)

Issue: [#561](https://github.com/mederel/beelot/issues/561). Source: `docs/improvement-ideas.md`, "Cosmetics".

## Problem

Settings offers two card faces, French and Swiss (US-220), and the Swiss ones only in a Jass game. A seat shows the initial
of its player's name. A player cannot make the table look like theirs, and the little choice they made does not follow
them from one device to another.

## Decision

Two more decks, an avatar for every human seat, and a choice that is kept with the account (or on the device for a guest).

### Decks (`web/src/lib/cards/`)

`FaceSet` is `french | belgian | spanish | swiss`, listed in `FACE_SETS` in that order.

- **French**: as before.
- **Belgian**: the French symbols, each suit with an ink of its own: hearts red, diamonds amber, clubs green, spades black.
  A Belgian-Genoese pack uses the French suits, so what is Belgian here is the colour: the four suits are told apart by
  symbol and by colour, with no red/black pairing.
- **Spanish**: drawn shapes of their own on the 100 x 100 box (`SPANISH_SHAPES`): cups for hearts, coins for diamonds,
  swords for spades, batons for clubs, in the inks red, amber, blue and green.
- **Swiss**: as before, and for a Jass game only.

`faceSetFor(variant, setting)` gives Belgian and Spanish to every game and Swiss to a Jass game (else French). The drawing
changes, never the **name**: a Spanish table still says "hearts" and "K of spades", so the rules text, the bids and the
screen reader read the same words whatever the deck, and no text needs a new translation. (Only the Swiss faces rename
the suits, because their ranks differ too.) The inks are tokens of `app.css`; `tests/page.test.ts` checks each against the
ivory card at 4.5:1.

### Avatars

Eight avatars, `bee fox owl cat bear frog penguin crown`, drawn flat as data in `avatar-art.ts`, a chunk the page loads when a seat first wears one, and shown by `Avatar.svelte` (`avatars.ts` lists them). The server
has the same list (`beelot_table::seats::AVATARS`); a test keeps both equal. A human seat shows its avatar in place of the
initial, at the table and in the lobby; a bot keeps its character. Paid cosmetics are out of scope: all are free.

### Where the choice lives

| Who | Avatar | Card faces |
| --- | --- | --- |
| Guest | `beelot.avatar` in the browser | `beelot.card-faces` in the browser |
| Signed in | `account.avatar`, kept on the server | `account.card_faces`, kept on the server |

- Migration `0018_account_look.sql` adds two nullable columns. Null is the default look (the initial, French suits).
- `GET /api/account` returns `avatar` and `cardFaces` when set. `PUT /api/account/look` `{ avatar, cardFaces }` (both may be
  null) keeps them; a name not in the lists is `400`, a guest `401`. The data download includes both.
- On sign-in the page adopts the account's choice. An account with no choice takes the device's, so a guest's choice is not lost
  by signing in. Settings saves each change to the account when signed in.

### Others see the avatar

The seat of an online table has `avatar: Option<String>` (absent from the saved table of before). The action
`{"type":"avatar","avatar":"fox"|null}` sets it for the actor's seat, in the lobby and during the match; an unknown name is
refused (`NotFound`), and it is an event (`AvatarSet`) like any change of the table, so a saved table keeps it. The snapshot's seats carry
`avatar`. The page sends the action once for each avatar it wears when its seat shows another. A local or solo table needs
no action: the page shows its own avatar at its own seat.

### Privacy

An avatar is a name from a closed list of eight, no more personal than a display name. The privacy policy (en, fr, nl) names
`beelot.avatar` and says that a signed-in player's avatar and card faces are kept with their account and that the other
players see the avatar.

## Tests

- `beelot-table`: `set_avatar` accepts a known name, refuses an unknown one and a vacant seat, and takes it off; the list has no
  duplicates; the action goes through `Table::apply` and reads from JSON.
- Server (MariaDB): the look round-trips in the repository, `PUT /api/account/look` stores and clears it, refuses unknown names and guests.
- Frontend: `faceSetFor`, `resolveFaceSet`, the shapes pinned, a Spanish and a Belgian card, the avatar list equal to the
  server's, `Avatar` for every name, a bot and an unknown name; the settings store; the account sync (account wins, account
  empty takes the device, guest never sends); the contrast of every ink.
- Layout (`e2e/key-screens.spec.ts`): a trick with each of the four decks and an avatar at every human seat, on every device of the matrix.

## Out of scope

Paid cosmetics; avatars uploaded by players; table themes (US-087, US-148); naming the suits of the Spanish deck in the
language of the page.
