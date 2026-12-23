# Marketing surfaces (US-282) implementation plan

Spec: `docs/superpowers/specs/2026-12-23-marketing-surfaces-design.md`.

1. **Landing content model.** Add `games_heading`, `host_heading`, `host_text`, `host_link`, `source_link`, `releases_link` to `Landing` and fill them for all ten languages. Add one shared `GAMES` list of game names.
2. **Landing page.** `page()` renders the game list after the sections, then the host band, then the footer with the source and releases links next to the language links.
3. **Landing tests.** Add unit tests for the game list, the host band, the footer links and the scriptless rule (`routes/landing.rs`). Keep the existing tests passing.
4. **GitHub Pages.** Add the game list to the play band of `pages/index.html` in EN, FR and NL.
5. **Verify.** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -p beelot-server landing`, the site tests (`node --test crates/beelot-server/frontend-tests/site.test.cjs`).
6. **Ship.** Signed commits, PR with `Part of #717`-style line for #727 (`Closes #727`), assignee, review request, auto-merge (`gh api`).
