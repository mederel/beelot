# Misconfiguration alert and daily deal query: implementation plan (US-293)

Design: `docs/superpowers/specs/2026-12-24-misconfiguration-alert-design.md` (#771).

## Steps

1. `packaging/observability/beelot-alerts.json`: add `beelot-misconfiguration` (traces, custom SQL, 5 minutes).
2. `packaging/observability/beelot-daily-deal-query.json`: the saved query of `/api/daily` requests.
3. `packaging/observability/load.sh`: create the saved query when absent, best effort.
4. `observability-load.test.cjs`: the fake gains the `default` stream and the saved views; expected alerts and counts updated.
5. `pages/docs/openobserve.html`: the alert and the saved query; regenerate the search index (`node tools/docs-site.mjs`).
6. Checks: `node --test crates/beelot-server/frontend-tests/observability-load.test.cjs` and the docs-site test.
