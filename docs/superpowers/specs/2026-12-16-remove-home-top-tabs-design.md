# Home: remove the sticky top tabs (US-265)

Issue #679. As a player on the home page, I want no second row of tabs at the top, so that I am not shown two menus at
once: the left rail on a large screen and the bottom dock on a portrait phone. It takes back US-250 (#578, #662).

## Goals

- The sticky bar is gone at every size, with its component, model, tests and the texts "Learn", "Private tables" and
  "Home sections" in the eight dictionaries.
- The section ids `play`, `private`, `learn` and their `scroll-margin-top` go too: nothing else uses them.
- The rules stay reachable from the home page. The main navigation has no link to them and US-250 had moved the
  "Rules reference" card into the bar, so the card comes back as it was.
- The home screenshots (and the setup sheet's, which shows the home page behind it) are approved again.

## Non-goals

A new in-page navigation. Changes to the hero (US-264, US-266) or to the main navigation.

## Approaches

1. **`git revert` of #662.** Rejected: the home page and the screenshots changed since, so it conflicts.
2. **Take #662 back by hand (chosen).** Reverse its source changes and render the screenshots again.
3. **Hide the bar with CSS.** Rejected: dead code, and the acceptance criteria ask for its removal.

## Tests

`tests/components/home-page.test.ts`: the home page has no bar and no section anchors, and links to `/rules`. The
US-250 layout checks in `e2e/key-screens.spec.ts` go with the bar; the remaining layout, extremes and accessibility
checks and the screenshots cover the page.
