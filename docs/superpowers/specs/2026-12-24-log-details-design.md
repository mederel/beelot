# Log details reach OpenObserve without names or ids (US-288)

Issue: #766.

## Problem

The OTLP log export sends only the time, the severity, the target and the `message` of an event. Every other field is
dropped on purpose (`telemetry.rs`: the fields "may hold names, tokens or addresses"). So a failed request logs only
`request failed`, and the operator cannot tell from OpenObserve whether it was a database error or something else.

## Goals

1. The export keeps a fixed allow-list of fields: an error's kind, a status code, a count and a duration. Every other
   field is still dropped.
2. A failed request logs its error kind, not its message.
3. A name, a token or an identifier passed as a field never reaches the exported record.

## Design

- `logs.rs` defines the allow-list: the numeric fields `http.response.status_code`, `beelot.count` and
  `beelot.duration_ms`, and the text field `error.type`. `error.type` takes only one of the fixed kinds `database` and
  `internal`; any other text is dropped, so a message can never pass as a kind.
- `DetailVisitor` reads the `message` and the allow-listed fields. A numeric field is kept only as a number, so a
  string under a count's name is dropped.
- `telemetry::Record` carries the kept fields as log attributes. The OTLP sink adds them to the record.
- `AppError::Internal` logs `error.type` (`database` when the error is a `sqlx::Error`, otherwise `internal`) and
  `http.response.status_code` with the fixed message `request failed`. The error's text stays in the local log, which
  is not exported.

## Privacy

The records gain three kinds of value only: a fixed kind, a status and numbers. The text of an error is never exported.
The trace paragraph of the privacy policy (`web/public/privacy-policy.json`) does not yet mention these log fields. Its
wording is approved by the operator, so the paragraph needs an update before this change merges (see the PR).

## Out of scope

- Logging refused (4xx) requests: US-287 (#764) covers it.
- Logging hidden failures and normal activity: stories 4 and 5 of the set, which build on this one.
- New metrics or dashboards.

## Testing

- Unit: a field outside the allow-list, or a value of the wrong kind or text, never reaches a record; a test passes a
  name, a token and a player id and checks that none of them appears in the record.
- Unit: a failed database call logs `error.type=database` and status 500, and not the message of the error.
