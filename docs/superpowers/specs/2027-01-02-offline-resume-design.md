# Resume an unfinished offline game (US-306)

Date: 2027-01-02. Issue #834. Depends on US-303 (`beelot-device`). Decision: ADR-009 (the device keeps its own games).

## Goal

A solo or pass-and-play game survives the app closing: the same hand, score and turn come back when it reopens.

## Design

- The device stores a game as its seed, difficulty, variant and the list of accepted actions, each with its time
  (`beelot_device::SavedGame`). Bots are deterministic from the seed, so replaying the actions gives the same table
  (the tests check this for the Challenging bots too).
- `LocalGame::save` builds the record after every accepted action (the app writes it to its private storage);
  `LocalGame::resume` replays it. A saved action the rules now refuse is an error, not a silent skip.
- `beelot-table`'s `Action` now derives `Serialize` so the record can go to JSON.
- Out of scope here: the storage itself, the Resume entry on the home screen, and deleting the saved game on uninstall.
  Those need the app shell (US-307) and are checked on the device then. No sync between devices (as the story says).

## Acceptance (in this PR)

- A game saved midway resumes with an identical snapshot (through JSON); a finished match resumes the same way.
- A saved game with an action the rules refuse does not resume.
