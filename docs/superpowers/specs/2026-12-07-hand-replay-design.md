# Design: replay a hand, share it and ask "what if" (US-234)

Issue: [#560](https://github.com/mederel/beelot/issues/560). Source: `docs/improvement-ideas.md`, "Replays and sharing".

## Problem

A finished round can be reviewed only by the solo player who just played it (US-066, US-067): the review reads the
table's board, which is gone with the table, and the match history keeps scores, not cards. Saved tables are purged, so
the events of US-166 cannot be the long-term source of a link either. A player cannot send a hand to a friend or try
another card.

## Decision

A hand is kept as a **hand record** when a player shares it; a link opens it without an account; "what if" is computed by
the server from the record, so it can never show cards the record does not hold.

### The hand record (`beelot-game::bot::replay`)

`HandRecord { variant, trump, declarer, direction, tricks }`: the tricks of a finished round, each a list of
`SeatCard`, in play order (the same data as `ReviewInput`). Every hand is the cards its seat played, so the record holds
the deal and nothing else: no name, no account, no table id, no score of the match.

- Four-seat team variants only (`Variant::has_hints`), like the review. Other variants get a refusal `no-replay`.
- `HandRecord::validate()` replays the tricks with the rules (`legal_cards`, winner of a trick) and refuses a record whose
  cards repeat, whose tricks are incomplete or whose cards were not legal. The server validates before it stores.

### What if (`beelot-game::bot::replay::what_if`)

`what_if(record, trick, position, card, strategy) -> WhatIf`: the cards played before (`trick`, `position`) stay, `card`
replaces the one played there (it must be one of the seat's legal cards at that moment, else `IllegalCard`), and the
bots of `strategy` play every other card of the round from their own views (the `PlayView` of `play_reasons`). The result
is the continued tricks from the changed card on, the winner of each trick and the card points of each team
(trick points and the 10 of der; announcements and belote are not counted, and the answer says so with
`announcements: false`). The original round's points are given beside it for comparison.

### Storage

Migration `0017_shared_hand.sql`: `shared_hand(token_hash CHAR(64) PK, record JSON, created_at, expires_at)`. The token is
128 random bits in base64url (22 characters) that only the link holds; the table keeps its SHA-256 hash, like the other
tokens, so a database read does not give links. A link lasts 90 days (`BEELOT_SHARED_HAND_DAYS`, listed in
`pages/docs/configuration.html`); the retention job deletes expired rows. A table holds at most 20 shared hands per
account per day (the existing rate limits cover the routes).

### API

| Route | Who | Answer |
| --- | --- | --- |
| `POST /api/tables/{id}/share-hand` | a player of the table (bearer token), round finished | `{ token, url }` |
| `GET /api/hands/{token}` | anyone | the record: seats as compass labels, the tricks, the winner of each, the points |
| `POST /api/hands/{token}/what-if` | anyone | body `{ trick, position, card }` → the `WhatIf` above |

- **Privacy**: the answers hold the hand's own cards, the trump, the declarer's seat and the points. Nothing else: no
  names, no table id, no account, no timestamps. An unknown or expired token is `404` with the same body, whatever is
  wrong with it. `Cache-Control: no-store`, `X-Robots-Tag: noindex`.
- `what-if` runs a search, so it counts as a solve (`limits::rate::solve`) and enters the solver gate.
- The share page `/hand/{token}` is added to the preview routes with the same safeguards as `/join/{code}` (no lookup,
  token checked against the alphabet and length).

### Frontend (a later pull request, `Part of #560`)

A `/hand/{token}` view: the four hands, "previous / next" by card and by trick, a tap on a card of the next player to ask
"what if", the bots' continuation shown beside the original. "Share" button on the round review. Texts in fr, nl, en;
screens added to the layout checks.

## Tests

- `beelot-game`: `validate` accepts a recorded round and refuses repeated, missing and illegal cards; `what_if` with the
  played card gives the original round; with another legal card it changes only the cards from there on, keeps the
  first tricks, and refuses an illegal card or an out-of-range trick.
- Server (`tests/shared_hands.rs`, MariaDB by Testcontainers): share, read without a token, what-if, 404 for unknown and
  expired tokens, no name or id in the answer, the round must be finished, refusal for another variant.

## Out of scope

Video export (the story's); replays of other variants; a hand's comments; listing one's shared hands; revoking a link
(it expires).
