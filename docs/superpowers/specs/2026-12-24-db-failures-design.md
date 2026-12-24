# Hidden database failures and ignored errors (US-290)

Issue #768. Part of the observability set (US-287 to US-294, spec `2026-12-24-observability-overhaul-design.md`). Builds
on US-287 (a server fault marks its span) and US-288 (the `error.type` field reaches OpenObserve).

## Problem

- `traces::db` wraps over a hundred repository calls in a child span, but the span ends with the same status whether the call
  returned `Ok` or `Err`. A failed query looks healthy in OpenObserve.
- A few places drop an error with `let _ =`, `if let Ok(..)` or `.ok()`. A failure there leaves nothing in the logs.

## Design

### Database spans

`traces::db` returns the call's output unchanged. When the output is an `Err`, the span is set to error with the fixed
description `database error`. The error's text is never put on the span. The span's attributes stay as they are
(`db.system.name`). The rule is one line in `traces.rs`: `Result::is_err` decides, through a small trait implemented for
`Result<T, E>`. Repository functions that return a plain value keep using `db` through the same trait's default (not
failed).

### Ignored errors that can hide a failure

Each place that drops a result which can carry a database or internal failure logs a warning with `error.type`, using
the kind helper already in `error.rs` (`database` for a `sqlx::Error`, `internal` otherwise). The text stays out of the
log, as for `Internal` (US-288). Places where the dropped error is a normal outcome (a table that filled up meanwhile, a
closed channel at shutdown) stay silent.

### Audit (ignored errors found by `grep` of `crates/beelot-server/src`)

| Where | What is dropped | Decision |
|---|---|---|
| `routes/daily.rs` (give the attempt back) | `daily::release` result (`let _ =`) | warn with `error.type` |
| `tables/matchmaking.rs` (join a public table) | `join_public` error (`if let Ok`) | warn when it is `Internal`; a full or closed table stays silent |
| `tables/registry.rs` (release a deleted account) | `release_account` error (`if let Ok`) | warn with `error.type` |
| `tables/store.rs` (flush) | `wait.await` (`let _ =`), a shutdown wait | silent: nothing failed, the channel closed |
| `tables/task.rs` (command, reply sends) | `send` / `reply.send` results | silent: a dropped receiver means the caller went away |
| `main.rs` (shutdown) | task join and Ctrl-C `.ok()` | silent: shutdown only |
| `auth/passkeys.rs`, `db/passkeys.rs`, `db/mistakes.rs`, `routes/tables.rs` | serde, UTF-8, time formatting | not database; silent |

The audit is in this file so it travels with the story; the issue's audit list is this table.

### Privacy

Span descriptions and log fields stay fixed texts. No new attribute, no error text, no name or identifier.

## Testing

- Unit: `db` marks a span for `Err` and leaves it unset for `Ok` (in-memory span exporter, or the decision function
  `db_span_failed`, tested directly).
- Unit: the daily give-back and the matchmaking path log `error.type` for an internal failure and nothing for a conflict.
- Existing log recorder (`error.rs` tests) for the warning fields.

## Out of scope

- Changing what a client sees. Only spans and logs move.
- Retry behaviour.
