# Local table without a server (US-303)

Date: 2027-01-02. Issue #831. Depends on US-302 (`beelot-view`). Decision: ADR-009 (solo and pass-and-play run on the device).

## Goal

A solo or pass-and-play table runs with no server, and its snapshot is the one the web client reads from
`/api/tables/{id}`, built by the same code (`beelot-view`).

## Design

- New crate `crates/beelot-device`. `LocalGame` wraps a `beelot_table::Table` made with `Table::local` (the same
  constructor the server uses for solo tables), a seed, a variant and a difficulty. It has no I/O.
- Table calls take the JSON body the web client already sends (`beelot_table::Action` derives `Deserialize`), so the
  transport is a thin pass-through: the app's Tauri commands (added with the shell in US-307) call `LocalGame::act`
  and `LocalGame::snapshot` and return the same JSON.
- Snapshot: `beelot_view::snapshot(table, Viewer::Device, now)`, the viewer the local table already uses.
- The home-screen calls that need the server (`/api/daily`, `/api/lobby/activity`) are not answered here; the app shows
  an offline state for them (the transport swap in US-307).
- Out of scope: online tables, ratings and the daily deal (ADR-009).

## Acceptance

- Two `LocalGame`s with the same seed and the same actions give byte-identical snapshot JSON.
- A seeded solo game plays to a finished match through `act` alone, within the action budget (as the headless
  experiment on `claude/tauri-shell-experiment` did).
- The crate passes the I/O purity test (as `beelot-view` does).
