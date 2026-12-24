# Start-up line: implementation plan (US-289)

Spec: `docs/superpowers/specs/2026-12-24-startup-feature-summary-design.md`. Issue #767.

## Steps

1. `startup.rs`: `Features` (daily deal, product counters, browser traces, the three OTLP signals) and `line(database,
   server)`. Tests: all off gives the exact line; all on gives the exact line and no secret value; a blank daily deal
   secret is off.
2. `db/mod.rs`: `version(pool)` runs `SELECT VERSION()`.
3. `telemetry.rs`: `Telemetry::exported()` returns whether the logs, the metrics and the spans are exported.
4. `main.rs`: after the database connects and before the tables are restored, read the version, build `Features` and log
   the line once. A failed version read logs a warning and uses `unknown`.
5. Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`.

Each step is one signed commit; the spec and plan are in the first commit.
