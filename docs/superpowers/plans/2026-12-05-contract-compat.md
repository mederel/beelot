# Contract check implementation plan (US-256)

Spec: `docs/superpowers/specs/2026-12-05-contract-compat-design.md`.

1. [x] `crates/beelot-server/tests/config_contract.rs` and `tests/contract/config.json` (the golden file, and the test that
   every variable `config.rs` reads is listed).
2. [x] `.github/scripts/contract-diff.mjs` and `frontend-tests/contract-diff.test.cjs` (the tests first: removed, added,
   retyped, null, configuration, title).
3. [x] `.github/workflows/pr-title.yml`: full checkout, Node, the step that compares the merge base's contract with the
   pull request's.
4. [x] `pages/docs/release.html`: "The contract check".
5. [x] Run `cargo fmt --check`, clippy, the two Rust tests and `node --test crates/beelot-server/frontend-tests/*.cjs`.
6. [ ] Open the issue (US-256) and create the label `contract-ok`; open the pull request (`feat: …`, `Closes #n`) with
   auto-merge, based on a fresh `main`.
7. [ ] Check that `pr-title` is in the repository ruleset's required checks.
