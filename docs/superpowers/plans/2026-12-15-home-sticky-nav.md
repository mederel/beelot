# Plan: home sticky navigation (US-250)

1. `lib/models/home-nav.ts` with `HOME_NAV` and `activeAnchor`; `tests/components/home-nav.test.ts` (model part first).
2. `shell/HomeNav.svelte`: sticky bar, scripted scroll, reduced motion, `aria-current="location"`.
3. `Home.svelte`: mount the bar, add the section ids and `scroll-margin-top`, remove the "Rules reference" card and its
   styles.
4. Texts "Learn", "Private tables", "Home sections" in the eight dictionaries.
5. Layout check in `e2e/key-screens.spec.ts` (320/375 px, seven languages); regenerate the home screenshots.
6. `npm run check && npm run lint && npm test`; run the e2e check against a local server.
7. Open the PR (`feat:`, `Closes #578`), auto-merge.
