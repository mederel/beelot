# Hand replay, handoff and reconnect (US-272) implementation plan

Spec: [2026-12-22-hand-replay-handoff-reconnect-design.md](../specs/2026-12-22-hand-replay-handoff-reconnect-design.md). Issue #717.

1. **Model.** Add `trickExplanation` to `src/lib/models/hand-replay.ts`; test it in `tests/models/hand-replay.test.ts`.
2. **Leave.** Add `leaveDestination` to `src/lib/models/small.ts`; use it in `confirmLeave` (`src/table/game.svelte.ts`); test it in `tests/models/` (a new `leave.test.ts`).
3. **Reconnect.** Add `seatStatusKey` to `src/lib/models/reconnect.ts`; use it in `game.svelte.ts` where the status line is set; test it in `tests/models/reconnect.test.js`.
4. **Replay page.** `src/pages/HandReplay.svelte`: full-height layout, the explanation line after each complete trick, and Share.
5. **Translations.** Add "{0} takes trick {1}." to `fr`, `nl`, `ar`, `bg`, `de`, `el`, `hy`, `it`.
6. **Checks.** `npm ci && npm run check && npm run lint && npm test && npm run build` in `crates/beelot-server/web/`.
7. **Pull request.** Title `feat: replay explanation, leave to Play and seat status`; description `Part of #717` (the e2e recovery journeys and device-matrix checks remain).
