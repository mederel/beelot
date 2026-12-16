# Plan: bring back the hero's fan of cards (US-266)

1. `tests/components/home-page.test.ts` and `e2e/key-screens.spec.ts`: the fan's tests; see the unit test fail.
2. Reverse #657 in `Home.svelte` and the dictionaries; delete `HeroTable.svelte`, `models/hero-table.ts`, their test and
   the table's browser checks.
3. `npm run check && npm run lint && npm test`; browser checks against a local server; fix any clipping.
4. Render the screenshots in the pinned container and look at them.
5. Open the PR (`feat:`, `Closes #682`), auto-merge.
