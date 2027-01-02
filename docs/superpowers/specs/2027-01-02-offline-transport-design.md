# Offline table transport in the desktop app (US-303, part 2)

Date: 2027-01-02. Issue #831. Builds on `beelot-device` (part 1, #856) and the shell (#862). Decision: ADR-009 and ADR-010.

## Goal

In the desktop app, a solo table is created, read, played and hinted on the device, with no network. The web client and
beelot.fr do not change their behaviour.

## Design

- `beelot_device::Store` answers the web client's table calls as JSON, in the shapes the server sends: `POST /api/tables`
  (solo only), `GET /api/tables/{id}`, `POST /api/tables/{id}/actions`, `GET /api/tables/{id}/hint`. Every other route
  fails with `offline-only`. `LocalGame` takes an id and the rule options now, so each table has its own id in the
  snapshot.
- The shell (`apps/shell/src/local.rs`) exposes one command, `table_request(method, path, body)`, that calls the store.
- `web/src/lib/api/client.ts`: in the desktop app (`window.__TAURI__` present, `withGlobalTauri` on), `apiJson` sends the
  call to that command. Elsewhere nothing changes. A call the device does not answer becomes a connection problem, which
  the screens already show as offline.

## Not in this PR

- The home screen's offline state for `/api/daily` and `/api/lobby/activity`: they already fail as a connection problem;
  a dedicated offline screen needs the screens' copy (later story).
- Saving the game and the Resume entry (US-306 part 2), and the three-system build workflow (the releases thread).

## Acceptance checks here

- `beelot-device` tests: create, read, act and hint through the store; routes the device does not answer; unknown table.
- Frontend: `npm test` (131 files, 1092 tests), lint and check pass; the table page is within its bundle budget.
