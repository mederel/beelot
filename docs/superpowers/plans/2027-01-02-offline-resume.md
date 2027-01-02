# Resume an unfinished offline game: implementation plan (US-306)

Spec: `docs/superpowers/specs/2027-01-02-offline-resume-design.md`.

1. `Action` derives `Serialize` in `beelot-table`. Done.
2. `beelot-device`: `SavedGame`, `SavedAction`, `save`, `resume`, `play_for`. Done.
3. Tests: `tests/resume.rs` (midway, after a match, refused action). Done.
4. Checks: fmt, clippy for beelot-table and beelot-device, `cargo test -p beelot-table -p beelot-device`.
5. Storage, Resume entry and uninstall: US-307 shell.
