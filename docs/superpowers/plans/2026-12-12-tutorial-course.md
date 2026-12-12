# Tutorial Course Implementation Plan

**Goal:** replace the quiz and the six scripted fragments with a six-lesson course that ends each lesson on a won round (US-257, issue #615).

**Spec:** `docs/superpowers/specs/2026-12-12-tutorial-course-design.md`

## Tasks

- [x] 1. Search deals: for each lesson, random deals played by the Relaxed bot on four seats; keep a deal whose first coached play has the lesson's reason and whose round the player's side wins. (Throwaway script, not committed.)
- [x] 2. `beelot-table/src/tutorial.rs`: the six lessons with their full scripts; tests for the reasons, the legal script and the win (`every_lesson_is_won_by_the_players_side`).
- [x] 3. Update the table and server tests (`tutorial_tests.rs`, `registry_tests.rs`, `tests/table_routes.rs`) to the new ids.
- [x] 4. `coach.ts` lessons; `Tutorial.svelte` without the quiz; `coach.test.ts`.
- [x] 5. i18n: remove the quiz and old lesson texts and add the new ones in fr, nl, de, it, el, bg, hy, ar.
- [x] 6. Layout check of the tutorial page with lessons done (`e2e/key-screens.spec.ts`).
- [x] 7. `npm run build` and commit the rebuilt `static/`.
- [ ] 8. Open the pull request (`feat:`, `Closes #615`), turn on auto-merge.

## Verification

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, then in `crates/beelot-server/web`: `npm run check && npm run lint && npm test && npm run build`.
