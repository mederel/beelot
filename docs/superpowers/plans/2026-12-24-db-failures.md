# Hidden database failures: implementation plan (US-290)

Spec: `docs/superpowers/specs/2026-12-24-db-failures-design.md`. Issue #768.

## Steps

1. `traces.rs`: an `Outcome` trait (`failed`) implemented for `Result<T, E>`, `db` takes it and sets the span to error
   with `database error` when it fails. Tests: `Err` marks, `Ok` and plain values do not.
2. `error.rs`: a `error_kind` helper (`database` or `internal`) used by the `Internal` arm and the new warnings.
3. `routes/daily.rs`, `tables/matchmaking.rs`, `tables/registry.rs`: log at warn with `error.type` where the audit says.
   Tests: the warning carries the kind and no text.
4. Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`.
5. Docs: none beyond the spec, since no field or attribute is new. If `pages/docs/opentelemetry.html` lists the spans'
   status rules, add the database case there and run `node tools/docs-site.mjs`.

Each step is one signed commit.
