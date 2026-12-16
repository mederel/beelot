# Home: bring back the fan of cards in the hero (US-266)

Issue #682. As a visitor, I want the fan of five cards with its golden halo back in the hero, so that the page looks like
a card game again. It takes back US-246 (#574, #657).

## Goals

- The hero shows the fan (J♥ 9♣ A♠ 10♦ K♥) and halo, floating at full effects and still otherwise.
- `HeroTable.svelte`, `models/hero-table.ts`, its tests and its text in the eight dictionaries go. The bee stays.
- The fan is neither clipped nor wider than the page at 320 px, on a tablet, on a phone on its side, at Extra large text
  and right to left.
- The home and setup screenshots are approved again.

## Non-goals

Changes to the players-online line (US-247) or the bot levels (US-249).

## Approaches

1. **`git revert` of #657.** Rejected: the home page and the screenshots changed since.
2. **Take #657's source changes back (chosen).** Reverse them for the sources and render the screenshots again.
3. **Keep `HeroTable` and draw a fan inside it.** Rejected: the story removes it.

## Tests

`tests/components/home-page.test.ts`: five cards in the hero's fan, floating at full effects only, no drawn table.
`e2e/key-screens.spec.ts`: no card is cut at the sides or reaches the text below, at the sizes above. At 320 px with Extra
large text the old fan was cut, so the card width is also capped by the viewport's (`22vw`).
