# Log details: implementation plan (US-288)

Spec: `docs/superpowers/specs/2026-12-24-log-details-design.md`. Issue #766.

## Steps

1. `logs.rs`: the allow-list (`NUMBER_FIELDS`, `TEXT_FIELD`, `ERROR_TYPES`), `Detail`, and `DetailVisitor`. Tests in
   `telemetry.rs`: only the allow-listed fields are exported; a name, a token and an id never are.
2. `telemetry.rs`: `Record.details`, filled by `LogsLayer`, added as attributes by `OtelSink`.
3. `error.rs`: the `Internal` arm logs `error.type` and `http.response.status_code`. Test: a `sqlx` error logs its kind
   and status, not its text.
4. Docs: `pages/docs/opentelemetry.html` lists the fields a log record may carry.
5. Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -p beelot-server --lib`.
6. Privacy wording: check `privacy-policy.json` against the fields; propose text for the operator to approve. Not edited here.
