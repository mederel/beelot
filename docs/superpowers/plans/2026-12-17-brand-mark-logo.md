# Plan: the brand mark next to the name (US-267)

1. `e2e/key-screens.spec.ts`: the visible wordmark has a loaded `favicon.svg` mark, at the top left; see it fail.
2. `Logo.svelte`: the `<img>` in place of `Bee`.
3. `npm run check && npm run lint && npm test`; the browser test on phone and desktop sizes.
4. Regenerate the screenshots in the pinned container and look at them.
5. Open the PR (`feat:`, `Closes #680`), auto-merge.
