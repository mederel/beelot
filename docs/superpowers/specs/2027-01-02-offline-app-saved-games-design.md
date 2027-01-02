# Keep a solo game in the desktop app across launches (US-306, app side)

Date: 2027-01-02. Issue #834. Builds on `2027-01-02-offline-resume-design.md` (engine side, PR #859) and the transport in `2027-01-02-offline-transport-design.md` (PR #867).

## Goal

A solo game played in the desktop app is still there after the app closes. The home screen offers "Reprendre ta partie", and the same table comes back with the same hands and score.

## Design

- After each accepted action, and after a table is created, the shell writes the saved game to `<app data>/games/<table id>.json`. The file is the `SavedGame` from `beelot-device`: seed, settings and the timed action log.
- At startup the shell reads every file in that folder and resumes it with `Store::resume`. A file that fails to read or to replay is removed, so one bad file cannot block the app.
- `Store` gains `saved(id)`, `resume(&SavedGame)` and `forget(id)`. Resumed tables keep their ids, so the web client's stored resume card still points at them.
- The shell writes nothing to the network. The web client is unchanged for this part.

## Out of scope

- Moving saved games between devices or into an account. ADR-009 keeps them on the device.
- Results of finished games (US-305): a finished solo game is never rated.
- Uninstall cleanup, which needs a device build and is checked by hand.

## Checks

- Unit test: a table saved by one store resumes in a new store with the same hand (`tests/store.rs`).
- Manual, Linux window: deal, close, reopen, the Resume card shows, and the cards match.
