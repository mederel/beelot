# Plan: read the game in a large-text mode (US-236)

Design: `docs/superpowers/specs/2026-12-08-large-text-design.md`. Issue #562. One pull request (`Closes #562`), frontend only.

1. `models/prefs.ts`, `storage.ts`: `TEXT_SIZES`, `resolveTextSize`, key `beelot.text-size`; unit test first.
2. `stores/settings.svelte.ts`: `textSize`, `setTextSize`, `data-text-size` in `applySettings`.
3. `app.css`: the two root font sizes.
4. `Settings.svelte`: the `Segmented` control; the three texts in every `i18n/*.ts`.
5. E2E: text size cases in `e2e/extremes.spec.ts` (key screens and the auction, phone and laptop) and in
   `e2e/accessibility.spec.ts`; fix every overflow they find.
6. Docs: `pages/docs/layout-tests.html` (US-204 row) mentions the setting.
7. `npm ci && npm run check && npm run lint && npm test && npm run build`; commit rebuilt `static/`.
