# ADR-019: Test each installed app on real devices before a store release

- Status: Proposed (2027-01-02), for E to accept or change.
- Date: 2027-01-02
- Decision makers: E (runs the checklist on the devices); engineering (CI smoke tests).

## Context

The apps (ADR-009, ADR-010) run the same screens as the web on Linux, Windows, macOS, Android, iOS and tablets. CI cannot see everything that a real device shows: touch, the system's sign-in sheet (passkeys, ADR-013), the keychain, the soft keyboard, notches, the system back gesture, battery-saving limits, and how the app starts after a reboot.

Two experiments so far ran on an Android 14 emulator and on Linux only (`claude/tauri-shell-experiment`). Nothing has run on a real phone, tablet, Windows, macOS or iOS.

## Decision

1. **Checklist.** `docs/release/device-checklist.md` lists what is checked on each system: the launch, the sign-in, an offline solo match and an online match. Each row has a name and a date column. E fills it in.
2. **Gate.** A store release is not published until its checklist row for each system has a name and a date. The gate is a step in the release notes, not a CI check, because E runs the devices.
3. **Smoke tests in CI.** Every build runs an automated smoke test per system where the runner allows it: the app starts, shows the home screen and plays one solo bot turn with no network. Real sign-in and touch stay on the checklist. Emulator and desktop smoke tests are the only automated part; device farms are out of scope (US-323).
4. **Phones first.** Phones in portrait and landscape are checked before tablets, because they are the most common.
5. **Bot timing.** The phone test for US-304 (the bot's turn timing on a real device) uses the same checklist row, so one run covers it.

## Consequences

- A release waits for E's hands on the devices. This is deliberate: it is the only check that sees touch and the system sign-in sheet.
- The smoke tests add runner time to each build. They run only when the app's files change.
- A failing row blocks the store release, not the server release. The server keeps serving the web app and older apps (US-317).

## Open points for E

- Which phone, tablet and computers E has, for the checklist's "Device" column.
- Whether the Apple rows wait until the licence question in ADR-015 is answered, since no Apple store build is allowed before then.
