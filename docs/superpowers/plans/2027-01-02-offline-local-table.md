# Local table without a server: implementation plan (US-303)

Spec: `docs/superpowers/specs/2027-01-02-offline-local-table-design.md`.

1. `crates/beelot-device`: `LocalGame::new`, `act`, `snapshot`, `hint`. Tests: same seed gives the same JSON; a full
   seeded match plays out with `act` only; the purity test.
2. Transport swap and the Tauri commands: in the shell PR (US-307), once the shell exists in the repo.
3. Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -p beelot-device -p beelot-view`.
