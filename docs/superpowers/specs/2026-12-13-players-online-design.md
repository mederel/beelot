# Home: show how many players are online (US-247)

Issue #575. As a visitor, I want to see how many players are online, so that I hesitate less to join an open table.

## Goals

- The home hero shows "N players online" under the "Play now" button: humans only, counted from live sessions, no identity.
- The count refreshes without a reload, and the line shows nothing, rather than a wrong number, when it is unavailable.
- Zero, one and many are worded correctly in every language (Croatian and Arabic have their own plural forms).

## Non-goals

A list of the players, a history of the activity, a count per variant.

## Approaches

1. **A new endpoint `/api/online`.** Clean, but a second cache, a second route and a second poll for one number.
2. **Add `online` to `GET /api/lobby/activity` (chosen).** The route already exists (US-229), is public, anonymous and
   cached for a few seconds, so many visitors cost one walk of the registry. The count is
   `TableRegistry::connected_players()`, which the operator's status page and the metrics already use (US-152): the human
   seats with an open event stream, at any table (local, private or public). Bots, spectators and players away from their
   screen are not counted.
3. **Count sessions or accounts.** Guests have none, and it would need identity: ruled out by the story.

## Design

- Server: `LobbyActivity` gains `online`; the JSON body gains `online`. Nothing else changes: no name, no table id.
- Frontend: `Home.svelte` asks `/api/lobby/activity` on mount and every 30 s while the page is visible
  (`players-online.ts`: `ONLINE_REFRESH_MS`, `playersOnline()` which accepts only a non-negative integer). A failed or
  senseless answer clears the count, so the line is empty.
- The line's place is reserved (`min-height`), so that its answer moves nothing below it.
- Wording: the message code `players-online` (a page code, like `cards-count`) in all ten message tables, with
  zero / one / many (`Intl.PluralRules` for Croatian and Arabic). `localized()` renders it, Arabic digits included.

## Tests

Server: the body holds `online` and no name; only seats with a stream count, and closing the stream takes the player
away. Component: the model's validation, the wording in every language, and the line (count, zero, singular, hidden when
unavailable, refresh). Layout: `e2e/key-screens.spec.ts`, on a phone, with a large number, in French, English and Arabic.

## Notes

The texts of nl, de, it, hr, bg, hy, el and ar need a native speaker's review.
