# Plan: remove the home page's sticky top tabs (US-265)

1. `tests/components/home-page.test.ts`: no bar, no anchors, a link to `/rules`; see it fail.
2. `Home.svelte`: drop the bar and the section ids, restore the "Rules reference" card and its styles.
3. Delete `shell/HomeNav.svelte`, `lib/models/home-nav.ts`, `tests/components/home-nav.test.ts`, the three texts and the
   bar's layout checks.
4. `npm run check && npm run lint && npm test`; browser checks against a local server.
5. Render the screenshots in the pinned container and look at them.
6. Open the PR (`feat:`, `Closes #679`), auto-merge.
