# Home: sticky navigation with anchors (US-250)

Issue #578. As a visitor on a long home page, I want a navigation bar that stays visible, so that I reach Play, Learn,
Rules and Private tables without scrolling.

## Goals

- A bar stays at the top while the home page scrolls, with Play, Learn, Rules and Private tables. Play, Learn and
  Private tables scroll to their section; Rules opens `/rules`.
- "Rules reminder" (French name of the "Rules reference" card) moves from the end of the page into the bar: the card is
  removed from the grid, which keeps four cards.
- At 375 px (and 320 px) the bar fits; if the words are long it scrolls sideways inside itself. After a jump, the section
  is not hidden under the bar (`scroll-margin-top`).
- The section in view is marked (`aria-current="location"`). The bar is made of links, so the keyboard reaches them.
  The smooth scroll is replaced by an instant one under `prefers-reduced-motion: reduce`.
- No inline script or style; the content security policy is unchanged.

## Non-goals

A full site menu, a redesign of the sections, a bar on other pages.

## Approaches

1. **Plain `href="#id"` links.** Rejected: the router takes `/#learn` for a visit to `/` and cancels the jump.
2. **Scripted scroll (`scrollIntoView`) on links that keep an `href` (chosen).** The jump is ours and honours reduced
   motion; the link still works as a link (copy, middle click).
3. **A stricter scroll-spy with `IntersectionObserver`.** More code for the same result: a pure function over the
   sections' tops is easy to test.

## Design

- `lib/models/home-nav.ts`: `HOME_NAV` (labels, anchors, hrefs) and `activeAnchor(tops, line, atEnd)`: the last section
  whose top passed the bar's bottom edge; the first on a tie; the last at the end of the page.
- `shell/HomeNav.svelte`: the sticky bar (`position: sticky`, under the bottom tabs' z-index), updated on scroll and
  resize.
- `Home.svelte`: `id`s `play` (hero), `private` ("Bring the crew") and `learn` ("Learn the basics").
- Texts: "Play" and "Rules reference" exist; new "Learn", "Private tables", "Home sections" in all eight dictionaries
  (French and Dutch as required; the others need a native review like earlier texts).

## Tests

Component (`tests/components/home-nav.test.ts`): entries and order, translations, `activeAnchor`, the page's ids, the
click (instant under reduced motion, marked). Layout (`e2e/key-screens.spec.ts`): the bar fits at 320 and 375 px in seven
languages, stays at the top, and the target is not under it.
