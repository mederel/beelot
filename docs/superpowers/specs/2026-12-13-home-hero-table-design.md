# Home: show a game table in the hero (US-246) — design

Issue #574. A visitor sees a real deal next to the title of the home page and understands the game at a glance.

## Goals

- The hero shows a hand and the current trick next to the title, on phones as well as on large screens.
- Nothing is fetched: the scene is drawn by the site's own components, with the player's chosen card faces and theme.
- The scene has a text alternative, adds no request and does not move the LCP element.
- An optional loop (a card is played into the trick) runs only at the "full" effects level.
- The hero is covered by the layout checks at 375×667 and on a wide screen.

## Non-goals and anti-goals

- No video, no interactive demo (the tutorial covers it).
- The scene must never widen the page (US-204) or shift the layout while it animates (transforms and opacity only).
- No inline style or `{@html}` (content security policy): `style:` directives only.

## Approaches

1. **A Svelte component built from `PlayingCard` (chosen).** Follows the faces setting and the theme, costs no request,
   and the cards are real DOM so the existing card art is reused.
2. A static SVG/WebP file in `public/`: one more request, its own card art, ignores the faces setting, and an LCP candidate.
3. A canvas drawing: no text, harder to lay out and to test, nothing gained.

## Design

- `src/lib/models/hero-table.ts`: the scene's data. `HERO_HAND` (5 cards), `HERO_TRICK` (`{seat: "north"|"east"|"south"|"west", card}`
  ×4, south last) and `HERO_TRUMP`. A fixed, plausible Classic deal: no randomness, so the first paint is the same everywhere.
- `src/lib/brand/HeroTable.svelte`: a felt oval; the trick as a loose cross in the middle (each seat's card is offset and
  slightly rotated), the hand fanned along the bottom edge, the trump card in a corner. The wrapper is `role="img"` with
  `aria-label={t("A Belote table: four cards in the trick and your hand of five.")}`; its content is `aria-hidden`.
  The south card of the trick carries the loop animation (slides in from the hand, holds, resets; ~8 s), only when
  `settings.effects === "full"`; a `prefers-reduced-motion` media query also removes it. At any other level the trick is drawn complete.
- `Home.svelte`: the fan, halo and flyer are replaced by `<HeroTable />` inside `.hero-art` (height unchanged: 13.5rem on
  phones, 24rem from 900 px, the art stays clipped on x). The bee flyer stays.
- Texts: the one alternative text through `t()`, with a translation in every dictionary that has the other hero texts.

## Tests

- Unit (`tests/components/hero-table.test.ts`): the component draws 4 trick cards and 5 hand cards, has an `img` role with the
  alternative text, hides its cards from assistive technology, and runs no animation class when effects are not full;
  the data has no duplicate card and the trump is not in the hand.
- Layout (`e2e/key-screens.spec.ts`): the home at 375×667 and at 1280×800 passes `expectLayout`, the scene is inside the
  viewport and visible (`[data-hero-table]`), and with `reducedMotion: "reduce"` its computed `animationName` is `none`.
- i18n tests already require every key in the dictionaries; the new key is added to all of them.

## Left to the builder

Exact offsets, rotations and sizes of the cards (check by screenshot at 375×667 and 1280×800).
