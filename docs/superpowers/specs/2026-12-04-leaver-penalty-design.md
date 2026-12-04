# Discourage leaving a public table (US-231)

Issue #557. A player who walks out of a public match leaves three others with a bot. A signed-in player who does it again
and again waits before joining another public table, so public games stay pleasant.

## Behaviour

- **A leave.** A signed-in human whose seat a bot takes over during a public match counts as a leaver. The takeover is the
  only way to leave a started match: closing the page, losing the connection or staying away past the reconnection delay
  (`limits.reconnect_timeout`, two minutes) all end there.
- **What counts.** Only a match that is still being played, at a public table whose seats were all taken by humans (the matches
  that move ratings, US-068, except Differenzler, which is rated nowhere). A table filled with bots, a private or solo table,
  a finished match (the rematch screen) and a guest (no account, no history) never count.
- **A disconnection that ends within the reconnection delay is not a leave**: the seat is only handed to a bot after the
  delay, and a seat that reconnects before it keeps its player.
- **The wait.** Within `limits.leave_window` (24 hours) the first `limits.leaves_forgiven` leave (1) is forgiven. Each further
  one makes the player wait `limits.leave_wait` (5 minutes) times the leaves beyond the forgiven ones, at most
  `limits.leave_wait_max` (30 minutes), counted from the last leave. The wait ends by itself.
- **On screen.** Finding a game during the wait answers `409` with the code `leaver-wait` and the minutes left (rounded up);
  the "Find a game" page shows the sentence in the player's language, where every refusal is shown. Joining a private table,
  playing against bots and watching are not affected.
- Rating rules (US-068) are unchanged: a match with a bot is not rated, and nothing here touches a rating.

## Data

`public_leave (account_id, match_id, left_at)`, one row per account and match (migration 0013), deleted with the account.
It is the leaver's history: the count and the dates of their leaves.

## Server

- `beelot-table`: `Lobby::replace_expired_disconnections` returns the seats it handed to bots, `Lobby::humans_only`, and
  `Table::replace_expired_disconnections` puts a `Leaver { account, match_id, at }` in the `Outcome` for each signed-in
  player concerned.
- `hand_over_one` stores the leavers in the background (`db/leaves.rs`); a failure is logged and never stops a game.
- `history/leavers.rs`: `remaining_wait` (pure) and `wait_of` (reads the recent leaves).
- `POST /api/matchmaking/quick-match` checks the wait of a signed-in player before seating them.
- The message `leaver-wait` is in the catalogue and in every language that has the server's other texts.

## Out of scope

Bans, reports by players, the leaves of guests.

## Tests

- Table (`beelot-table/tests/leavers.rs`): a takeover in a public match, a reconnection within the delay, two leavers, private,
  individual and bot-filled tables.
- Wait rule (`history/leavers.rs`): the first leave is forgiven, the wait runs from the last leave, it grows and is capped.
- Router and database (`tests/public_leave.rs`): a repeated leaver is refused with the minutes, the wait runs out, a leave is
  counted once per match and forgotten after the window.
- Message catalogue and its frontend checks.
