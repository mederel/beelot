# Hero mode choice (US-248): plan

Design: `docs/superpowers/specs/2026-12-14-hero-mode-choice-design.md`.

1. `withVariant`, `heroMode`, `rememberHeroMode` in `setup-form.ts`; `SetupSheet` uses `withVariant`. Model tests.
2. The segmented control in `Home.svelte`; component test.
3. `e2e/hero-mode.spec.ts` (a game from each mode) and the layout checks in `e2e/key-screens.spec.ts`.
4. Regenerate the home screenshots; run check, lint, test, build and the Chromium specs.
5. Signed commits, PR `feat: choose Classic or Contrée in the home hero (US-248)` with `Closes #576`, auto-merge.
