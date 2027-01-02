# ADR-009: What runs on the device and what stays on the server

- Status: Accepted (2027-01-02); E agreed in the project thread
- Date: 2027-01-02
- Decision makers: Product and engineering

## Context

Beelot today is a server that renders the game in the browser. The Android app
is a Trusted Web Activity that opens beelot.fr, and iOS has only the installable
page. The product now wants installed apps for Windows, Linux, macOS, Android,
iOS and tablets, with the game available without a connection where that is
sensible.

The engine is already separate from the server. `beelot-game` and `beelot-table`
do no I/O (no filesystem, network, database or async runtime), so they can run on
a device. Two parts still live in `beelot-server`: building the snapshot a player
sees (`api/snapshot.rs`) and running bot turns with their delays
(`tables/task.rs`). Both must move into a shared crate before a device can play
alone.

Some features depend on trust that a device cannot provide: ratings, tournaments,
the daily deal, private tables with other people, matchmaking and player
accounts. A modified app could report any result it likes.

## Options

1. **Server only.** Every app is a client of beelot.fr. Simple, but no offline play.
2. **Offline solo and pass-and-play on the device; everything with other people
   or a score on the server.** The device runs the same rules and bots; online
   play, ratings and accounts stay server-side.
3. **Full offline play including ratings, with results synced later.** Rating
   results cannot be trusted from a device, so this would need a second, weaker
   rating.

## Decision

Option 2.

- Solo games against bots and pass-and-play run on the device, offline, using
  the shared engine.
- Online tables, private tables, matchmaking, ratings, tournaments and the daily
  deal stay on the server. Any client that talks to the server needs a connection.
- A game played offline does not count towards ratings, tournaments or the daily
  deal.
- The shared table runtime (snapshot and bot turns) moves to a crate that both
  `beelot-server` and the apps use. The web client keeps working throughout.

## Consequences

- The server and the apps run the same rules, so a rule fix applies to all of
  them only once each app is updated.
- Bot thinking time is capped by a time budget (see the backlog). On a slow
  phone the bot plays weaker, and ADR-019's device checks must measure that.
- Any new feature must say whether it runs on the device or the server.

## Revisit when

Offline results need to count towards a rating, or the device cannot run the
engine within its time budget on a mid-range phone.
