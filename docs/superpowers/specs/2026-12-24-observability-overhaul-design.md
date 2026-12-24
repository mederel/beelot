# Observability overhaul: errors that show in logs and spans (US-287)

## Problem

The production logs hold only the start-up and shutdown lines. A request that fails shows as an error on the page, but
its span in OpenObserve is not in error. Two causes, both in the code today:

- `traces::track` marks a server span as failed only for a status of 500 and above.
- `AppError::into_response` writes a log line only for `AppError::Internal`. Every other refusal, including the 404 of
  `/api/daily` when `BEELOT_DAILY_DEAL_SECRET` is missing, leaves no trace.

PR #763 (issue #762) already logs every 4xx at info and warns at start-up and on each Daily request when the secret is
empty. This story builds on it and covers what it leaves out.

## Goals

1. A failed request is visible in OpenObserve: its log line and its server span say what failed, with the route and the
   status, and no more than that.
2. A server-side fault is an error span even when the HTTP status is below 500 (a misconfiguration answered as 404).
3. A client fault (a wrong code, a missing sign-in, a rate limit) is logged but never marks a span as failed.
4. Logs and spans keep their present privacy rule: a fixed set of attributes, with no name, token, address, identifier
   or query string.

## Design

### Two kinds of failure

- **Client fault (4xx except 409 conflict of a table, which is normal play):** logged at info, inside the request's span
  (already in #763). The span keeps its status unset.
- **Server fault:** a status of 500 and above, or a response that the handler marks as a server fault. The span is set to
  error and the log is at error (for 5xx) or warn (for a misconfiguration).

### Misconfiguration: how it is marked (proposal for the decision)

A missing secret is a server fault answered with a client status. Options:

- **A (recommended): keep the 404 and mark the span.** A new `AppError::Misconfigured { setting }` answers 404 with the
  same body as today, logs a warning that names the setting, and sets a response extension `SpanFailure`. `traces::track`
  reads the extension and sets the span to error. The API contract does not change, and the Daily page keeps its
  message.
- **B: answer 503 with a message.** The status tells the truth, and the page can show the setting's name. It changes what
  a client sees, so the Daily page and any test on the 404 move with it.

**Decision (2026-12-24, option A):** keep the 404 and mark the span. The alternative, a 503 with a message, is kept on record here in case the API contract changes later.

### Attributes

Spans keep the attribute list written in `traces.rs`. This story adds no new attribute. The error status carries a fixed
description (`server error` or `misconfigured`), never the error's text.

### Logs

- 5xx: already logged with the error text, but the text is kept out of the response (`internal` stays opaque).
- 503 from capacity or solver saturation: logged at warn with the status, so an overloaded server shows up.
- Misconfiguration: logged at warn with the setting's name only, never its value.

### Privacy

No log line or span gets a player, a table, a token, an address or a query string. `Misconfigured` carries a setting name
(a `&'static str`), not a value. The privacy policy already has a trilingual paragraph on traces (`crates/beelot-server/web/public/privacy-policy.json`,
added in PR #755 and in version 2026-12-24). This story keeps it true: it must be updated if a span gets a new attribute
or a log line carries a new field.

### Out of scope

- New metrics or dashboards in OpenObserve.
- Sampling changes.
- Browser-side spans (US-158 keeps its own rules).

## Testing

- Unit: a 404 from `Misconfigured` sets the `SpanFailure` extension; a plain 404 does not; a 409 does not.
- Unit: `track` sets error status for a 500 and for a `SpanFailure` response, and leaves a 404 unset.
- The OpenObserve CI check (`pages/docs/openobserve.html`) also checks that a span with error status is searchable.

## The set of stories (phase 24)

This spec covers US-287 only. The other stories each get their own spec and plan before they are implemented.

| Story | Issue | Subject | Depends on |
|---|---|---|---|
| US-287 | #764 | Misconfiguration and refusals marked correctly (this spec) | PR #763 |
| US-288 | #766 | Log details reach OpenObserve without names or ids | none |
| US-289 | #767 | Start-up line shows which optional features are on | none |
| US-290 | #768 | Hidden database failures and ignored errors show up | US-287, US-288 |
| US-291 | #769 | Normal activity is logged at info | US-288 |
| US-292 | #770 | A page error carries a support code the server logs; browser traces on by default | US-287, US-289 |
| US-293 | #771 | An alert for misconfigurations and a daily deal query | US-287, US-291 |
| US-294 | #772 | Docs and privacy policy match the logs and traces | US-287 to US-293 |

US-292 turns browser traces on by default. `BEELOT_BROWSER_TRACES=false` turns them off. Its privacy text in English,
French and Dutch ships in the same pull request as the default, and that text is reviewed before the pull request merges.

## Splitting

1. PR #763 (merge first; this story depends on its `error.rs` change).
2. US-287 implementation: `Misconfigured`, `SpanFailure`, the 503 warning, the daily route, tests, and the docs rule
   in `pages/docs/opentelemetry.html`.
