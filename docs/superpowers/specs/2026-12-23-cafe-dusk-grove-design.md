# US-280: the Café look for Dusk and Grove, with Fraunces

Issue: #725. Phase 23.6, story 23.6.3. Follows the approved remake design
(`2026-12-19-complete-experience-remake-design.md`, the European Café row and the
Fraunces paragraph) and its mockups. Club (US-278) and Hive (US-279) are out of
scope.

## Scope

The theme keys stay the same: `sunset` is Café Dusk and `forest` is Café Grove, in
Day and Night. Unlock rules, music associations and the theme names in
`models/prefs.ts` do not change.

## Tokens

- Each key has its own table felt, ring, card back and accent in
  `web/src/lib/design-system/tokens.css`. The table stays dark in both schemes, as
  in the remake: Day changes the chrome, not the felt.
  - Dusk: burgundy felt (`#4a1a26` to `#1f0a10`), cream-rose ring, burgundy card back.
  - Grove: forest felt (`#244d3a` to `#0f2419`), cream ring, forest card back.
- Night chrome is espresso ink on dark paper; Day chrome is cream paper
  (`#f2e8d5`) with espresso ink (`#302521`), burgundy (`#7a2638`) as the focus and
  mark colour and forest (`#244d3a`) for the text accents.
- Shape: 6-10px radii (`--btn-radius` is 0.5rem). Motion: 120-180ms fade and slide
  (`--cafe-fade` 150ms), no bounce.

## Materials

The Café expression in `materials.css`: the primary action is burgundy lacquer with
no sheen and no glow; card stock is cream paper by day and warm glass by night; the
busy cards use the Café card colour and 160ms timing.

## Font

Fraunces (SIL OFL 1.1, `@fontsource-variable/fraunces` 5.3.1, pinned) is self-hosted
in its Latin and Latin-ext subsets. It is loaded by a dynamic import, so it is not
in the initial script and not in the page's CSS, and only when a Café theme is
applied (`loadCafeFont` in `lib/design-system/cafe-font.ts`, called from
`applySettings`). It is used for headings only through `--font-heading`; card
ranks, seats and body copy keep the UI fonts (`--font-display`).

## Acceptance

- `sunset` and `forest` have their own felt, ring, card back and accent, and a Day
  and a Night chrome.
- Radii are 6-10px, the fade is 120-180ms, and no bounce is used.
- Ink on the felt, and ink on the Day paper, meet WCAG AA (4.5:1) for both keys.
- Fraunces loads only when Café is selected; the initial and style budgets hold.
- Tests cover the key-by-scheme matrix, contrast and the font gate.
- No new text: the names Dusk and Grove already have their French and Dutch.

## Known gaps in this PR

Components that still use the Club or Hive motion values keep them; the Café
motion token is defined and the Button and busy state read it. Lighthouse and the
device-matrix screenshots are not run here; see the pull request.
