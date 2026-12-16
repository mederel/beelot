# Plan: remove the hero's mode choice (US-264)

1. `tests/components/home-page.test.ts`: no mode radios in the hero; see it fail.
2. `Home.svelte`: drop the segmented control. `setup-form.ts`, `SetupSheet.svelte`, `setup-form.test.js`: reverse #659.
3. Delete `hero-mode.test.ts`, `e2e/hero-mode.spec.ts` and the hero checks of `e2e/key-screens.spec.ts`; move the hover
   check to `e2e/segmented.spec.ts`.
4. `npm run check && npm run lint && npm test`; browser checks against a local server.
5. Render the screenshots in the pinned container and look at them.
6. After #684 merges, rebase on `main` and open the PR (`feat:`, `Closes #681`), auto-merge.
