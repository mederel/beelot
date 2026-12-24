# Design: an alert for misconfigurations and a daily deal query (US-293)

Issue #771. Depends on US-287 (#764, the misconfiguration span: a 4xx answer whose span is in error) and US-291 (#781).

## Goal

An operator is told when the server answers a misconfiguration (a missing secret), without reading the logs, and can list
the daily deal's requests with their status.

## Design

- **Alert `beelot-misconfiguration`** (`packaging/observability/beelot-alerts.json`): a custom SQL alert on the traces
  stream `default`. It fires when a span of service `beelot` has status `ERROR` and an HTTP status from 400 to 499. Only a
  misconfiguration can produce that pair: a client fault never marks its span (US-287), and a database error has no HTTP
  status. The period is 5 minutes, the silence 10 minutes. It has no recovery companion, since the companion pattern of
  the other alerts is PromQL on metrics.
- **The existing error-share alert is unchanged**: it counts only 5xx.
- **Saved query `beelot-daily-deal-requests`** (`packaging/observability/beelot-daily-deal-query.json`): the requests of
  `/api/daily` with method, status, span status and operation name, the latest 200, over the last day. `load.sh` creates it
  when absent. A refusal by OpenObserve is logged and does not stop the setup, since no alert depends on it.
- **Docs**: `pages/docs/openobserve.html` lists the new alert and the saved query.

## Not in this story

- New metrics or dashboard panels.
- A recovery message for the misconfiguration alert.
- Changes to the Beelot server code: the span and its status come from US-287.

## Testing

- `crates/beelot-server/frontend-tests/observability-load.test.cjs`: the fake OpenObserve now has the `default` stream and
  the saved views; the alerts loaded are seven (the misconfiguration one included), and a second run reports each as
  already there.
- Not run here: a real OpenObserve (no Docker in this container). The SQL's column names (`span_status`,
  `http_response_status_code`, `service_name`, `http_route`) follow the dashboard's existing names and need one check
  against OpenObserve after deploy.
