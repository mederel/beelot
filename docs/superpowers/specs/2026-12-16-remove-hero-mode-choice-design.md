# Home: remove the Classic and Contrée buttons (US-264)

Issue #681. As a player on the home page, I want only "Play now" in the hero, so that the first screen asks me for one
action and the mode is chosen in the game setup. It takes back US-248 (#576, #659).

## Goals

- No mode buttons above "Play now"; it opens the setup sheet with the remembered solo setup.
- The setup sheet and the `setup-form` model are as before US-248: `heroMode`, `rememberHeroMode`, `HERO_MODES` and
  `withVariant` (only there for the hero) go, with their tests.
- The pill hover fix of #683 and its browser check stay; the check moves to a segmented control of the setup sheet.
- The home and setup screenshots are approved again.

## Non-goals

Another way to choose the mode on the home page.

## Approaches

1. **`git revert` of #659.** Rejected: the home page and the screenshots changed since.
2. **Take #659 back by hand (chosen).** Reverse its source changes and render the screenshots again.
3. **Hide the buttons with CSS.** Rejected: dead code.

## Tests

`tests/components/home-page.test.ts`: the hero has no mode radios. `e2e/segmented.spec.ts`: a chosen pill stays readable
under the pointer.

## Delivery

Stacked on US-265 (#684), which changes the same page and images.
