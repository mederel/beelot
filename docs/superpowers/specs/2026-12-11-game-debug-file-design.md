# Design: download all the details of a game in one file for offline debugging (US-262)

Issue: [#628](https://github.com/mederel/beelot/issues/628).

## Problem

When a game goes wrong (a refused card, a score nobody understands, a bot's odd bid) the only things a developer has are
a description and a screenshot. The server holds the whole story: a table is made of its **origin** and its **events**
(ADR-006, US-166), and the events are the only thing that changes it. But they are reachable only through the database
(`saved_table`, purged after 2 hours: `TABLE_RETENTION`) or the memory of the server.

## Decision

A player of a table downloads **the table's origin and its full event log** as one JSON file. Because a table can be
rebuilt from them (`Table::replay`), the file is enough to replay the game offline, step by step, and nothing derived
needs to be stored twice. A short **summary** is added beside them so a human can read the file without replaying it.

### The file (`beelot-debug-1`)

```
{
  "format": "beelot-debug-1",
  "exportedAt": "2026-12-11T10:00:00Z",
  "server": { "version": "1.42.0" },
  "table":  { "id", "kind", "variant", "difficulty", "settings", "finished" },
  "seats":  [ { "seat", "name", "bot", "you" } ],
  "origin": { …Origin, as saved… },
  "entries": [ { "version", "at", "event" }, … ],
  "summary": { "deals": [ { "dealer", "seed", "bids", "tricks", "points" } ], "scores", "result" }
}
```

- `origin` and `entries` are the types of `beelot-table` (`Origin`, `Entry`) serialised as the table saves them, so the
  file is read back by the same code and an old file stays readable while the events keep their `#[serde(default)]`
  fields. `format` changes only when these types change incompatibly.
- `summary` is derived from the entries at export time, for reading only: a replay ignores it.
- The deals' seeds are in the `Dealt` events, so the hands are reproduced exactly; the summary lists the bids and tricks
  in readable form too (cards as `7♥`).

### What is left out (privacy)

The log holds account ids (`Joined.account`, `AccountReleased.account`), the origin's lobby holds seats' accounts, and
names are free text. The export is built from a **redacted copy**:

- Every account id is replaced by `null`; no email, passkey, session, IP address or invitation code is ever read.
- Names are kept as typed (they are what the debugger needs to recognise a seat), except those of the other humans of a
  public table, which are replaced by `Player 2`, `Player 3`… in the order of the seats. The downloader's own name is kept.
- Spectators appear only as the count of `WatcherChanged` events.

A test fails when the file holds a UUID that is not the table's or a match's own id, or any of the account's fields.

### Who may download, and how often

- `GET /api/tables/{id}/debug-file`, with the player's bearer token, as the other table routes: `authorize(id, token)`.
  A spectator's token, a missing or wrong token gets the same refusal as the other routes (401); a table that is not
  known, 404.
- **Administrators**: the admin session is scoped to `/admin` (`cookies::ADMIN`) and the table routes know only table
  tokens, so no admin path is added: an administrator who needs a game asks the player for the file. The story's
  "or an administrator" is therefore dropped; the issue is updated.
- Rate limit: the general per-client limit that the rate-limit middleware applies to every API route; no extra limit,
  because the answer is a clone of the log, with no search (a hundred-odd KB at most, about 400 events of a Contrée
  match). The account export's one-hour interval is not used: a player may download again after more moves.
- Headers: `Content-Disposition: attachment; filename="beelot-game-<variant>-<yyyy-mm-dd>.json"`, `Cache-Control:
  no-store`, `X-Robots-Tag: noindex`.

### Reading the log

`Published` holds snapshots, not the log. The log is read by a new **command of the table's task** that clones
`Table::origin()` and `Table::entries()` and returns them, so the file is exactly the state at one version, and a table
that is busy answers after its current command. No new lock, no change to what is published.

### Where the button is

- In the table's menu (the header's sheet, `TableHeader.svelte`): **"Download game file"**, available from the moment
  the table exists, so a bug can be saved while it happens, and after the match ends (`MatchEnd.svelte` shows it as a
  secondary button).
- **The history is not a place for it.** The match history keeps scores, not events, and saved tables are purged after 2
  hours: a finished game's events no longer exist. The story's "finished game of the history" is dropped; the issue is
  updated. The file can be downloaded while the table is still in memory or saved.
- The pass-and-play (`Local`) table has one actor, who may download it too.
- The client fetches with the bearer token (an `<a download>` could not send it), turns the answer into a `Blob` and
  clicks a temporary link; the content-security policy allows blob downloads (no inline script). A failure shows a
  sentence in the existing toast.

### Replaying the file offline

A new binary `replay` of the `beelot-arena` package (`cargo run -p beelot-arena --bin replay -- <file>`; the arena's own
command line has no subcommands, and `fit-estimates` is already a second binary) reads the file, refuses another `format`, rebuilds the table with `Table::replay`, and prints, deal by
deal, the bids, each trick's cards and winner, and the scores: the same numbers as `summary`, recomputed. With
`--until <version>` it stops at a version; with `--check` it exits non-zero when the recomputed scores differ from the
file's `summary` (a bug in the file or a change of rules since). That makes the file a regression fixture: it can be
dropped in `fixtures/` with its source noted in `fixtures/SOURCE`.

## Frontend texts

New texts through `t()`, with French and Dutch in `src/lib/i18n/fr.ts` and `nl.ts`: the menu entry, the button of the
match end, "Preparing the file…", the failure sentence and the accessible name ("Download the game as a file, to send
to the developers"). The button is 44 px high, and the key screens (the menu and the match end with the button) join
`e2e/key-screens.spec.ts`; a long French text is in `e2e/extremes.spec.ts`.

## Tests

- `beelot-table`: the file's `entries` rebuild a table with the same final scores (`Table::replay` of the exported
  origin and entries, on a bot-played match of each variant that has bots).
- Server (`tests/debug_file.rs`, MariaDB by Testcontainers): a player downloads the file of a finished match and reads
  `format`, the seats and the entries; the redaction (no account id, other humans renamed, the downloader's name kept);
  a spectator and a wrong token are refused; an unknown table is 404; the headers; the rate limit.
- `beelot-arena`: `replay --check` accepts an exported file and refuses one whose summary was changed or whose format is
  unknown.
- Frontend (Vitest): the download helper builds the file name and the blob. End to end (Playwright): the button starts a
  download whose content parses and has `format: "beelot-debug-1"`; layout checks above.

## Documentation

`pages/docs/debug-file.html`: what the file holds, what it leaves out, how to read it and how to replay it with
`replay`; linked from `pages/docs/develop.html`.

## Out of scope

Importing a file into the server to resume a game; a file of a game that is no longer saved; several games at once;
sending the file to a bug tracker; the browser's traces (US-158) and the server logs (US-154), which are separate; an
administrator's route.
