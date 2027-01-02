# Offline table transport: implementation plan (US-303, part 2)

Spec: `docs/superpowers/specs/2027-01-02-offline-transport-design.md`.

1. `beelot-device`: `LocalSetup`, `LocalGame::start`, `id()`; `SavedGame` keeps the id and options. Done.
2. `beelot-device::Store`: JSON routes for the solo table calls. Done; tests in `tests/store.rs`.
3. Shell: `table_request` command with the store as state; `withGlobalTauri`. Done; `cargo build` in apps/shell.
4. `client.ts`: the device branch in `apiJson`. Done; trimmed to stay within the table page budget (7 bytes over before).
5. Checks: `cargo test -p beelot-device`, `npm test`, `npm run lint`, `npm run check`.
