# Home hero table Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Show a drawn Belote table (a hand and the current trick) in the home hero.

**Architecture:** A data module plus one Svelte component made of `PlayingCard`s, placed in `Home.svelte`'s hero art. CSS-only loop at full effects.

**Tech Stack:** Svelte 5, TypeScript, vitest, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-13-home-hero-table-design.md`

## Global Constraints

- No inline `style="…"` or `{@html}`; use `style:` directives.
- Every new text through `t()` with a translation in every dictionary (`src/lib/i18n/*.ts`).
- Animation only transforms/opacity; none unless `settings.effects === "full"`.

## Review Focus

- Arabic (right to left): the scene must not push the page wider — covered by the Arabic home layout check.
- Large font / zoom: the art is rem-sized and clipped on x — keep `overflow-x: clip` on `.hero-art`.
- Faces setting (Swiss/Spanish/Belgian): real `PlayingCard`s are used, so every face renders.

---

### Task 1: Scene data and component

**Files:** Create `src/lib/models/hero-table.ts`, `src/lib/brand/HeroTable.svelte`, `tests/components/hero-table.test.ts`.

**Interfaces:** Produces `HERO_HAND: readonly Card[5]`, `HERO_TRICK: readonly {seat: Seat; card}[4]`, `HERO_TRUMP`; `HeroTable` (no props, root `[data-hero-table]`).

- [ ] Write the failing tests (names in the spec's Tests section) in `tests/components/hero-table.test.ts`; run `npx vitest run tests/components/hero-table.test.ts` → FAIL.
- [ ] Implement the data module and the component; run the test → PASS.
- [ ] Commit `feat: draw a game table in the home hero (US-246)`.

### Task 2: Wire into Home, translations, layout checks

**Files:** Modify `src/pages/Home.svelte`, `src/lib/i18n/*.ts`, `e2e/key-screens.spec.ts`.

- [ ] Replace the fan/halo in `.hero-art` by `<HeroTable />`; remove the unused `heroCards`, fly import if unused.
- [ ] Add the alternative text key to every dictionary.
- [ ] Add e2e tests: home at 375×667 and 1280×800 (`expectLayout` + scene visible), and reduced motion → `animationName` `none`.
- [ ] Run `npm run check && npm run lint && npm test`, then the new e2e specs on Chromium; screenshot both sizes and look.
- [ ] Commit; update `pages/docs/layout-tests.html` if it lists the screens.
