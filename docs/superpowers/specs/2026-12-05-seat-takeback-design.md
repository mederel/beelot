# Take your seat back from the bot, and measure reconnections (US-233)

Issue #559. A player whose connection dropped for more than the reconnection delay (`limits.reconnect_timeout`, two minutes)
loses the seat to a bot for the rest of the match. Coming back used to end in the refusal `bot-took-over`. Now the player gets
the seat back, and the table and the operator can see it.

## Behaviour

- **Asking.** A human who opens the event stream of a seat a bot plays is no longer refused: the seat is marked `takeback`.
  The bot goes on playing until the **next trick is collected or the next deal**, whichever comes first. Then the seat is
  `Connected` again and the player plays their own cards.
- **Leaving again.** A player who disconnects before the handover no longer waits for it (`takeback` is cleared).
- **Never taken back.** The seat of a bot, and a seat released for good (a deleted account, `Lobby::hand_to_bot`), keep the
  refusal `bot-took-over`.
- **Announcements.** The table keeps the handovers of the last 30 seconds (`Handover { position, to_bot, at }`), the takeovers
  and the takebacks. The snapshot carries them as `handovers` (and `takingBack` on the player's own seat). Clients say each one
  once, as a toast, naming the seat; what is there when a page opens is not replayed. The returning player's status line says
  "A bot plays your seat until the next trick."
- **Leaves (US-231) are unchanged.** The takeover is still recorded as a leave: taking the seat back does not undo it.
- The delay itself is unchanged (out of scope).

## Events

No new event: `Reconnected` on a bot-held seat sets `takeback`; `TrickCollected` and `Dealt` give the seats back while they are
applied, so a table rebuilt from its events gives them back at the same moments. Tables saved before this story read the new
seat fields as false.

## Metrics

OpenTelemetry (`pages/docs/opentelemetry.html`), by `beelot.table.kind`:

- `beelot.seats.reconnect.duration` (histogram, s): the time a seat stayed disconnected before its player came back.
- `beelot.seats.taken_over`, `beelot.seats.taken_back` (counters).
- `beelot.matches.abandoned` (counter): a match in play whose every human seat went to a bot. Its share of
  `beelot.matches.started` is the share of matches abandoned after a disconnection.

The operator's status page (`/admin/status`) lists the same figures since the server started: reconnections and their mean
time, takeovers, takebacks, and abandoned matches against matches begun. Replays of saved tables count nothing.

## Contract

The snapshot gains `handovers` (list of `{position, toBot, at}`) and `table.seats[].takingBack`: additive, so a `feat:` change.

## Tests

- Table crate (`tests/takeback.rs`): a returning player waits for the next trick, leaves again, a seat released for good, how long a
  handover is announced, a replayed table.
- Server: the registry keeps the returning player waiting, the status page lists the figures, the share of abandoned matches.
- The contract examples and the frontend's translation tests.
