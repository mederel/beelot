# Bot timing on the device (US-304)

Date: 2027-01-02. Issue #832. Depends on US-303 (`beelot-device`). Budget: the Challenging bot's search budget, 200 ms
(`DEFAULT_BUDGET` in `beelot-game`'s sampling strategy, from the backlog).

## Goal

Measure how long the bots take on a device's solo table, so the phone check (E, on one mid-range Android phone) has a
number to compare with the budget. Measured here on the container in release builds, as an indication only.

## Design

- `LocalGame::play_match` returns, for each accepted action, its time and the number of bot turns it let play.
- `examples/bot_timing.rs` plays seeded matches and prints the time per action and an estimate per bot turn (an action's
  time split over its bot turns). The estimate is rough: a turn may carry non-search work too.

## What is not claimed

- The phone measurement (E) and the desktop/Android runs (US-307). The container's numbers say nothing about a phone.
- That the budget holds. The container's slowest estimated bot turn is around the budget, so the real check is the phone.
