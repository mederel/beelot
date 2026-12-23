# Operator status in the Club look: implementation plan (US-285)

Spec: `docs/superpowers/specs/2026-12-23-operator-status-club-design.md`.

1. Add `crates/beelot-server/src/routes/operator.css` (the Club palette, mobile-first, no external URLs).
2. In `routes/admin.rs`: route `GET /operator.css`; the sign-in and status pages link it; restructure `render` into health cards,
   tables for the tables and recent errors, and reconnection cards. Keep every escaped figure.
3. Tests in `routes/admin.rs`: the CSS route, the link, the headers, no external URLs in the CSS.
4. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -p beelot-server admin`.
5. Commit (signed), push, open the PR with `Closes #730`, enable auto-merge.
