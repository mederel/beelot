# US-279: the Hive look for Neon, Ruby and Gold

Issue: #724. Phase 23.6, story 23.6.2. Follows the approved remake design
(`2026-12-19-complete-experience-remake-design.md`) and its mockups
(`2026-12-19-complete-experience-remake-mockups.html`,
`2026-12-20-remake-visual-polish-mockups.html`). Club and Café are out of scope.

## Scope

The theme keys stay the same: `midnight` is Hive Neon, `ruby` is Hive Ruby and
`gilded` is Hive Gold. Unlock rules and music associations do not change.

## Tokens

Each key gets its own table felt, ring, card back and table accent, written in
`web/src/lib/design-system/tokens.css`, following the palette in the remake design:

- Hive is indigo night (Night) or lavender glass (Day), with violet `#8b6cff` and
  luminous honey `#ffc22e` as the shared accents.
- Neon: indigo felt, violet ring, honey back line.
- Ruby: deep wine felt with a rose ring, violet-shaded back.
- Gold: near-black indigo felt with a honey ring and gilt back line.

The table felt is a table surface, so it stays dark in Day too. Each of the three
keys has its own Day felt, lighter than its Night felt in both colours, as the
remake design gives every key. Day changes the felt and the chrome around it.
The Day felts are `#102242` and `#0a1029` for Neon, `#8f1437` and `#370414` for
Ruby, and `#24221d` and `#0f0f0b` for Gold. Neon's and Gold's lower felts were
lifted from `#050814` and `#070705` so that they are lighter than the Night felt.

Radii are 20-26px and the spring is 240-360ms. Glow and particles honour the
effects setting.

## Materials and busy state

Primary, secondary, felt and link actions use the Hive expression of the shared
materials in `materials.css`. The busy state that deals three cards is in the
Hive expression too.

## Acceptance

- Each key has Day and Night felt tokens, with 20-26px radii and a 240-360ms spring.
- The action materials and the busy state exist in the Hive expression.
- Unlock rules and music associations are unchanged.
- Tests cover the key-by-scheme matrix, contrast, and reduced motion.
- All new text goes through `t()` with French and Dutch translations.
- The bundle budget does not regress.

## Known gaps in this PR

If something from the acceptance list is not finished here, the PR says so
explicitly and the plan lists it as a follow-up.
