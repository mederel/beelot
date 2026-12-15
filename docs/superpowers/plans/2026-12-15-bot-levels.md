# Plan: explain the two bot levels (US-249)

1. Extract `BOT_LEVELS` to `lib/models/bot-levels.ts`; make `SetupSheet.svelte` use it.
2. Add the description list to `Home.svelte` (`data-testid="bot-levels"`) with its styles.
3. Component test `tests/components/bot-levels.test.ts` (home lines, setup descriptions, fr/nl).
4. Extend the home hero layout check to assert the list is inside the viewport.
5. Regenerate the home screenshots; run `npm run check && npm run lint && npm test`.
6. Open the PR (`feat:`, `Closes #577`), auto-merge.
