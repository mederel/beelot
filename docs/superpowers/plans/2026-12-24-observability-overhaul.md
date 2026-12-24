# Observability overhaul: implementation plan (US-287)

Spec: `docs/superpowers/specs/2026-12-24-observability-overhaul-design.md` (US-287, #764). Stories US-288 to US-294
(#766 to #772) each get their own spec and plan before they are implemented; the spec lists them.

## Steps

1. Merge PR #763 (its auto-merge is on). Refresh the branch from `main` before step 2.
2. `error.rs`: add `AppError::Misconfigured { setting: &'static str }`. It answers 404 with the same body as
   `NotFound`, logs a warning with `setting` only, and inserts a `SpanFailure` response extension. Test: body unchanged,
   extension present, log line has the setting name and no value.
3. `traces.rs`: `track` sets the span to error when the status is 500 or above, or when the response has a
   `SpanFailure` extension (status `misconfigured`). Test: a 404 with the extension is an error span; a plain 404 is not.
4. `routes/daily.rs`: the `secret` check returns `Misconfigured { setting: "BEELOT_DAILY_DEAL_SECRET" }` and drops the
   handler's own warning (now in step 2).
5. `error.rs`: 503 responses (capacity, solver busy) log at warn with their status. Test with the existing log recorder.
6. Docs: `pages/docs/opentelemetry.html` states that a client fault never marks a span and that a misconfiguration does.
7. Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, and the
   `daily` e2e spec. Confirm in OpenObserve after deploy that a daily request with no secret shows an error span.

Each step is one commit, signed. Step 2 to 5 can be one PR; step 6 goes in the same PR.
