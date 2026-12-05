# Clubs and tournaments (US-232, issue #558)

## Goal

Players gather in a **club**: a private group with an owner, members who join with the club's code, and a leaderboard of
the matches its members played against each other. In a **tournament** the club (or anyone) schedules a bracket that
players register for; the table crate runs each match as an ordinary table. Prizes and paid entry are out of scope.

## Split

The story is large, so it is delivered in two parts, as the issue allows:

1. **Clubs** (this change): the `club` and `club_member` tables, the club API, and the club leaderboard. No web UI yet;
   the API is backend-only and covered by integration tests.
2. **Tournaments** (follow-up): registration, the scheduled bracket with byes, and the result page, on top of clubs.

## Clubs

- A signed-in player creates a club with a name (the player-name rules: required, at most 30 characters). The creator is
  the **owner** and the first member. The club gets a random 32-character **code**, like a friend code; the owner shares
  it and whoever sends it joins. Joining twice changes nothing.
- The owner manages the club: delete it, or remove a member. A member leaves on their own. The owner cannot leave their
  own club; deleting it is how the owner leaves. Deleting an account cascades: their clubs and memberships go with it.
- Privacy: a club, its members and its leaderboard are visible to **members only**. A stranger asking for the club by id
  gets the same `404` as a club that does not exist, so ids and codes do not leak through status codes. The code is
  unguessable (128 bits of randomness), and a bad code answers `409` with the existing "invitation code invalid" message.
- The **club leaderboard** counts the matches where at least two seats are members of the club: each member's matches
  played and the matches their team won, best first, equal rows sharing a rank (as the global leaderboard does). Matches
  against outsiders count for the member's row only when at least one other member sat in the same match.

### API

- `GET /api/clubs` — the signed-in player's clubs.
- `POST /api/clubs` `{name}` — create; answers the club with its `code`.
- `POST /api/clubs/join` `{code}` — join by code; idempotent.
- `GET /api/clubs/{id}` — the club and its members (members only).
- `DELETE /api/clubs/{id}` — delete the club (owner only).
- `POST /api/clubs/{id}/leave` — leave (members; the owner gets `403`).
- `DELETE /api/clubs/{id}/members/{account}` — remove a member (owner only).
- `GET /api/clubs/{id}/leaderboard` — `{rows: [{rank, name, matches, wins}]}` (members only).

All bodies are camelCase; all of them need a session (`401 sign-in-required` otherwise).

### Files

- `crates/beelot-server/migrations/0014_clubs.sql` — `club`, `club_member`.
- `crates/beelot-server/src/db/clubs.rs` — the repository; `LEADERBOARD_SQL` is public for tests.
- `crates/beelot-server/src/routes/clubs.rs` — the routes above; `db/mod.rs` and `routes/mod.rs` wire them in.
- `crates/beelot-server/tests/clubs.rs` — sign-in required, create/join/show, members-only visibility, owner rules,
  and the leaderboard over directly recorded matches.

## Tournaments (follow-up, not in this change)

A tournament belongs to a club (or is open), has a scheduled start, and a bracket: registered players seeded into
matches, byes when the count is not a power of two, each match an ordinary table run by the table crate, winners advance,
and a result page shows the bracket and the final standings. Registration opens when the tournament is created and closes
at the start. Out of scope: prizes, paid entry.
