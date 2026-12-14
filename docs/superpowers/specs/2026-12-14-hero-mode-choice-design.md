# Home: choose Classic or Contrée in the hero (US-248)

Issue #576. As a visitor, I want to pick Classic or Contrée right in the hero, so that I enter a table of the mode I want
without a setup detour.

## Goals

- The hero offers the two modes as a segmented control next to "Play now".
- The chosen mode is preselected in the setup sheet, and remembered on this device.
- Reachable by keyboard, with a visible focus. An e2e test starts a game from each mode.

## Non-goals

The other games of the catalogue (the setup sheet's picker keeps them). No new text: "Classic Belote", "Contrée" and
"Game variant" already have their translations.

## Approaches

1. **A query on the route (`/play/bot?variant=CONTREE`).** Carries the choice, but the routes are the server's fixed
   `SPA_PATHS` and a second place would remember the mode.
2. **The control writes the solo setup's variant (chosen).** The setup sheet already opens with that setup (US-102), so the
   mode is carried and remembered with no new key and no new route. The hero and the sheet can never disagree.
3. **A key of its own for the hero.** Two sources of truth to keep equal.

## Design

- `setup-form.ts`: `withVariant(setup, variant)` (the change of variant and of its default target, taken from the sheet),
  `heroMode(storage)` (the solo setup's variant when it is Classic or Contrée, else none) and `rememberHeroMode`.
- `Home.svelte`: a `Segmented` (radio inputs: arrow keys, focus ring of the component) bound to `heroMode`; choosing saves
  at once. "Play now" is unchanged. When the remembered game is another variant, no pill is selected and "Play now" opens
  the sheet as it was left.
- `SetupSheet.svelte` uses `withVariant`.

## Tests

Model (`setup-form.test.js`), component (`hero-mode.test.ts`), e2e (`hero-mode.spec.ts`: keyboard choice, sheet
preselected, the created table's variant, remembered on the next visit, for each mode), layout (`key-screens.spec.ts`:
seven languages on 320 and 375 px). Home screenshots regenerated.
