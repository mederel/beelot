# Start-up line: which optional features are on (US-289)

Issue #767. Part of the observability set (US-287 to US-289).

## Problem

An operator cannot tell from the logs whether an optional feature is on: the daily deal secret, the product counters,
the browser traces or each OpenTelemetry signal. The server logs only the bind address and the restored tables, so a
misconfigured deploy is found by its effects, not by its start.

## Goal

One info line at start-up lists each optional feature as on or off, with the database version and the server version.
It shows no value: a secret, a URL or a token never reaches the line, only whether it is set.

## Design

- A new module `startup` (`crates/beelot-server/src/startup.rs`) holds `Features` and the line's text. It takes the
  features as plain values, so a test checks the line for an all-off and an all-on configuration without a database.
- The line is one `tracing::info!` event whose message is the whole text. The OpenTelemetry export keeps only the
  message (`telemetry.rs`), so the line is readable in OpenObserve as it is, whichever of US-288 or this story merges
  first, and no field is needed.
- The features are read in `main` once the database answers: the daily deal is on when `BEELOT_DAILY_DEAL_SECRET` is not
  blank; the product counters and the browser traces come from the configuration (the browser traces are read through
  `browser_traces::active`, so they are on only when exported); each OTLP signal is on when `telemetry::Telemetry`
  exports it (`Telemetry::exported`).
- The database version is `SELECT VERSION()` (`db::version`). If it cannot be read, the line says `unknown` and a warning
  names the error; the start does not stop for it.
- The server version is `routes::version::VERSION` (`dev` for a build outside a release).

## Line format

    start-up features: daily deal on|off, product counters on|off, browser traces on|off, OTLP logs on|off,
    OTLP metrics on|off, OTLP traces on|off; database <version>; server <version>

## Privacy

The line adds no player, table, token, address or query string, and no configuration value. The database and server
versions are not personal data. The privacy policy's paragraph on traces and logs needs no change.

## Out of scope

- Changing the export of structured fields (US-288).
- A status page entry for these features (the operator status page, US-152).
- The start-up warning for a missing daily deal secret (PR #763).

## Testing

- Unit (`startup.rs`): every feature off gives the exact line; every feature on gives the exact line and does not show
  the secret's value; a blank daily deal secret counts as off.
