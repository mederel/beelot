# Plan: app version gate (US-317, US-318 server side)

1. Add `app_version.rs`: the `Version` type, the `gate` middleware, the refusals. Unit tests. Done.
2. Add `Config::app_min_version`, read from `BEELOT_APP_MIN_VERSION`, with a config test. Done.
3. Layer `gate` over the API routes in `app.rs`; add `minAppVersion` to `/api/version`. Done.
4. Integration tests in `tests/app_version.rs`; update the version expectation in `tests/skeleton.rs`. Done.
5. Configuration page row; ADR-012 and ADR-014 (Proposed). Done.
6. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -p beelot-server`. Skeleton tests that need `static/` fail without a built frontend; this container does not build it in the Rust run.
7. Pull request: title `feat: refuse installed apps older than the server's minimum`, body with `Part of #845` and `Part of #846`.
8. Later, in the app threads: send the header from each app, show the update screen on 426, and the CI address check.
