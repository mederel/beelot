# Observability docs match the logs and traces (US-294)

Status: implemented with US-294 (#772). Stories 1 to 7 of phase 24 (US-287 to US-293) are merged.

## Goal

The operator docs and the privacy policy describe what the logs and traces hold now, so that the policy stays true.

## What the docs state

`pages/docs/opentelemetry.html`:

- The span rule: a 5xx marks its span, a misconfiguration the server cannot serve marks it too (US-287), and a database call
  that returns an error marks its span `database error`, without the error's text (US-290). A client fault never marks it.
- The log fields that leave: `error.type`, `http.response.status_code`, `beelot.count` and `beelot.duration_ms`, and no other
  (US-288).
- The normal events: table, game, live stream and background job lines at info with a fixed text and a count, the migration
  lines and the start-up feature line (US-289, US-291), and the warnings for ignored server failures (US-290).
- The browser traces default: on when unset, off with `false` (US-292). The configuration page says the same.

## Privacy policy

The traces paragraph (English, French, Dutch) already names the fields and the normal activity lines (US-291, #786), and the
diagnostics paragraph already states the support code and the default on (US-292, #783). The version is `2026-12-25`, bumped
by #783. This story changes no wording, so the policy needs no new approval and no new version.

## Out of scope

The OpenObserve page and the dashboard are unchanged.
