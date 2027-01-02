# Shared table view: implementation plan (US-302)

Spec: `docs/superpowers/specs/2027-01-02-shared-table-view-design.md`.

1. Move `api/snapshot.rs` to `crates/beelot-view/src/lib.rs` with `git mv`; rewrite `crate::tables::*` imports to
   `beelot_table::*`. Done.
2. Add `crates/beelot-view/Cargo.toml` (no I/O dependencies) and record the lock (`cargo build`). Done.
3. Replace the server's `api/snapshot.rs` with `pub use beelot_view::*;`; add the dependency. Done.
4. Copy the purity test from `beelot-table` to `beelot-view/tests/purity.rs`. Done; passes.
5. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`
   (the golden tests compare the JSON byte for byte).
6. Open the PR with `Closes #830` and a `feat:` title (the crate is new behaviour for the apps).
