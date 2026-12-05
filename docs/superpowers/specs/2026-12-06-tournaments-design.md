# Tournaments (US-232, issue #558, part 2 of 2)

Part 1 (`2026-12-05-clubs-and-tournaments-design.md`) delivered clubs. This part adds the tournaments of a club. Like
part 1 it is backend only: the API is covered by integration tests and a web page is a later story. It closes #558.

## Goal

A club's owner schedules a **tournament**: a single-elimination bracket of **pairs** (Belote is played two against two, so
an entrant is a pair of club members). Pairs register until the start; the bracket gives byes when the number of pairs is
not a power of two; each match is an ordinary private table played by the two pairs; the winners advance; a result page
shows the bracket and the champions. Prizes and paid entry are out of scope.

## Rules

- A tournament has a name (the player-name rules), a start time in the future, and a status: `open` (registration),
  `running`, `finished` or `cancelled`. It belongs to a club; only the club's members see it, and a stranger gets the
  same `404` as for a tournament that does not exist.
- Only the club's owner creates a tournament, starts it early and records a result by hand.
- **Registration**: a member registers with a partner, another member of the same club. The registrant is the pair's
  captain. A player is in at most one pair per tournament (as captain or partner). Registration is open while the status
  is `open`, and either of the pair may withdraw until then.
- **Start**: the owner starts the tournament, or the background job does at the start time. Two pairs are needed; with
  fewer, the job cancels the tournament and the owner's request answers `409`. Starting closes registration and seeds the
  pairs in order of registration (the first to register is seed 1).
- **Bracket**: `size` is the number of pairs rounded up to a power of two. Seeds are placed in the classic order (1 plays
  `size`, 2 plays `size − 1`, …, and the top seeds meet last), so the byes, the missing seeds, fall to the top seeds. A
  pair facing a bye wins the match and moves on at once. With one pair left in the last round the tournament is
  `finished`, and that pair is the champion.
- **Playing a match**: the two pairs open an ordinary private table and sit with one pair North and South, the other pair
  East and West, in any order of the seats. No new table type is needed. When the match ends, the history records it
  (`HistoryRecorder::store_in`); inside the same transaction the tournament looks for a running tournament match, not yet
  decided, whose two pairs are exactly the two teams of the table, and records the winning team's pair as the winner.
  Matches of public, solo or individual tables, and matches with a bot in a seat of a pair, never count.
- **No-shows**: the owner records the winner of a match whose two pairs are known (`POST …/result`), for a pair that did
  not turn up.

## API

All need a session (`401` otherwise); bodies are camelCase.

- `POST /api/clubs/{id}/tournaments` `{name, startsAt}` — owner only (`403 not-the-owner`); `startsAt` is RFC 3339 and in
  the future (`409 start-in-the-past`).
- `GET /api/clubs/{id}/tournaments` — the club's tournaments, members only.
- `GET /api/tournaments/{id}` — the tournament, its pairs, its matches and its champions, members only.
- `POST /api/tournaments/{id}/register` `{partner}` — the partner is an account of the club other than the caller
  (`409 partner-not-a-member`, `409 already-registered`, `409 registration-closed`).
- `DELETE /api/tournaments/{id}/register` — withdraw the caller's pair while registration is open.
- `POST /api/tournaments/{id}/start` — owner only; `409` when fewer than two pairs or no longer open.
- `POST /api/tournaments/{id}/matches/{round}/{slot}/result` `{winner}` — owner only; the winner is the account of either
  pair's captain; `409` when the match is not ready or already decided.

Refusals reuse the existing texts (`bad-request`), so no new message code and no new translation is needed; the `error`
field of the body carries the specific code.

## Data (`migrations/0016_tournaments.sql`)

- `tournament(id, club_id, name, starts_at, status, champion_seed, created_at)`.
- `tournament_entry(tournament_id, captain, partner, registered_at, seed)`; a seed is set at the start.
- `tournament_match(tournament_id, round_no, slot, seed_a, seed_b, winner_seed, match_id)`; seeds are null until a side is
  known.

Everything cascades from the club and the accounts.

## Code

- `src/tournament.rs` — the bracket, without I/O: `rounds`, `bracket`, `next`.
- `src/db/tournaments.rs` — the repository and `apply_finished`, called by `HistoryRecorder::store_in`.
- `src/routes/tournaments.rs` — the routes; `src/jobs.rs` — the job that starts the tournaments that are due, every minute.
- `tests/tournaments.rs` — the API and the recording of a finished match.
