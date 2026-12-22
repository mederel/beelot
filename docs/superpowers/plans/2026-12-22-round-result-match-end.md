# Round result and match end Implementation Plan (US-271)

**Goal:** Round result leads with the outcome and Deal next round, with a seal, counting points and moving bars; match end leads with Rematch and keeps the rest in a More menu; confetti only for a match win at Full effects.

**Spec:** `docs/superpowers/specs/2026-12-22-round-result-match-end-design.md`.

## Tasks

1. **Score model.** `src/lib/models/round-score.ts`: pure `roundScoreBars({ match, round, board, online })` returning `{ target, before, after }` or null (no target, Coiffeur, Differenzler); and `isSealed(round, board)`. Unit tests in `tests/models/round-score.test.ts`.
2. **Game state.** `game.svelte.ts`: `RoundView` gets `sealed` and `score`; `presentRound` fills them; `canReopenMatchEnd` getter; confetti in `openMatchEnd` only for `iWon` at Full.
3. **Round result view.** `RoundResult.svelte`: seal, count-up tweens, bars, visible breakdown, actions reduced to Deal next round and Review.
4. **Table menu.** `TableHeader.svelte`: Results entry when `canReopenMatchEnd`.
5. **Match end view.** `MatchEnd.svelte`: Rematch label, Back to Play, More disclosure with View table, New game, Download game file, Feedback, Report.
6. **Translations.** "Back to Play", "More", "Feedback" in `fr`, `nl`, `ar`, `bg`, `de`, `el`, `hy`, `it`.
7. **Tests.** Update `tests/components/table.test.ts` (round result buttons), add match-end and confetti unit tests; update `e2e/key-screens.spec.ts` and `e2e/extremes.spec.ts` where "Download game file" is opened from the More menu.
8. **Gates.** `npm run check && npm run lint && npm test`. Commit each task (GPG-signed).
