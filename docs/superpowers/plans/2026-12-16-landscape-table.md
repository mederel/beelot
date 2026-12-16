# A table made for a phone on its side (US-263) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Turn the table into its own landscape layout, switched on by CSS alone whenever a phone is on its side, so the played cards, the hand, the scores and every seat are visible and none covers another.

**Architecture:** One markup. A single media condition carries the layout: the header and status row become one 44 px bar, the felt takes the rest of the height, the hand fan is laid over the felt's lower edge (no layout height), seats go compact, and the cross of played cards is sized from the height that is left. The portrait layout is untouched.

**Tech Stack:** Svelte 5 (scoped CSS), TypeScript, Vitest, Playwright (`crates/beelot-server/web/`).

**Spec:** `docs/superpowers/specs/2026-12-16-landscape-table-design.md` (issue #666, US-263). Mock: `/tmp/claude-1000/s/059194641152/scratchpad/mock/compare.png` (not committed).

**Precondition:** the portrait fix `claude/fix-issue-666` (commit `1d0078a`: `expectPlayedCardsVisible` in `e2e/table-layout.ts`, trick painted above the seats) is merged into `main`, and this branch is rebased on it. If its landscape skip of the played-card check exists, Task 2 removes it.

## Global Constraints

- The one landscape condition, written exactly `(max-height: 640px) and (orientation: landscape)` (the order the three existing rules already use; the spec's order is equivalent). A tablet (1024×768) and a desktop window taller than 640 px keep today's layout.
- Targets at 667×375 and 844×390: bar 44 px, top seat 36 px, margins 8 px (`--hand-cw`, `--trick-cw` set in one place for landscape).
- Safe-area insets on the left and right (notch); Large and Extra large text (`beelot.text-size` = `large` / `extra-large`) still fit.
- 44 px touch targets; the hand never covers the trick (the four layout checks of `e2e/layout.ts`).
- No inline `style="…"` or `{@html}`; any new text through `t()` with French and Dutch (none is planned).
- No JavaScript orientation switch; orientation is never locked (US-207).
- Every commit GPG-signed (`git commit -S`) and ending with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Review Focus

- A notch on the left or right edge (safe-area inset) pushes the side seat and the "me" chip in without overlapping the trick. → Task 4.
- The longest names (`LONG_NAMES`, 30 characters) in the compact top seat and the "me" chip do not overflow or push the trick. → Task 5.
- Extra large text on 667×375: bar, seats and fan still fit. → Task 2 (the text-size loop).
- A table of two seats (Klaberjass, no side seats) and of three (Differenzler, with a trump card and a progress row). → Task 2 and Task 6.
- Rotating while a card is flying in or the trick is being gathered ends in the right place, with focus and an open sheet kept. → Task 7.

---

### Task 1: One landscape condition, guarded

**Files:**
- Create: `crates/beelot-server/web/tests/landscape-condition.test.ts`
- Modify: `docs/superpowers/specs/2026-12-16-landscape-table-design.md` (write the condition in the existing order)

**Produces:** `LANDSCAPE` (the constant string) that the landscape blocks of Tasks 3 to 6 must copy verbatim.

- [ ] **Step 1: Write the test** `tests/landscape-condition.test.ts`, in the style of `tests/source-rules.test.ts` (it scans `src/**/*.svelte`, `src/**/*.ts` and `src/app.css`): `const LANDSCAPE = "(max-height: 640px) and (orientation: landscape)"`; `landscapeQueries(text: string): string[]` returns every `@media` condition that mentions `orientation: landscape`. Tests: "every landscape rule uses the one landscape condition" (each query `=== LANDSCAPE`, and at least 3 found: `TableView`, `PredictionPanel`, `DifferenzlerResult`); "the guard catches another condition" (`landscapeQueries("@media (orientation: landscape) and (max-height: 500px) {")` yields a query that `!== LANDSCAPE`).
- [ ] **Step 2: Run** `npx vitest run tests/landscape-condition.test.ts` in `crates/beelot-server/web/`. Expected: PASS (the three existing rules already match).
- [ ] **Step 3: Edit the spec** so its Goals use `(max-height: 640px) and (orientation: landscape)`.
- [ ] **Step 4: Commit** `test: guard the single landscape condition (US-263)`.

### Task 2: The landscape layout checks, failing first

**Files:**
- Create: `crates/beelot-server/web/e2e/landscape-table.spec.ts`
- Modify: `crates/beelot-server/web/e2e/table-layout.ts` (remove the landscape skip of the played-card check, if the precondition left one)

**Interfaces:**
- Consumes: `serveApi`, `fixture`, `TABLE_ID` (`./mock`); `differenzlerTrick(snapshot)` (`./differenzler`); `expectLayout` (`./layout`); `TABLE`, `expectPlayedCardsVisible(page, step)` (`./table-layout`); `test`, `expect` (`./fixtures`).

- [ ] **Step 1: Write the spec.** `landscape(page: Page): boolean` is true when the viewport is wider than high and at most 640 px high; every test starts `test.skip(!landscape(page), "a phone on its side")`. For each of `trick_under_review` (four seats), `klaberjass_trick` (two) and `differenzlerTrick(fixture("trick_under_review"))` (three), and each text size `normal`, `large`, `extra-large` (set before load with `page.addInitScript` on `localStorage["beelot.text-size"]`): open the table, then `expectLayout(page, step, TABLE)`, `expectPlayedCardsVisible(page, step)`, and these assertions read in one `page.evaluate` (name `landscapeGeometry`):
  - `.top` (header and status row) is at most 52 px high (the 44 px bar and its margin), and the status text lies in the same row as the scores (`status.top < scores.bottom`);
  - the `.felt` bottom is at least `innerHeight - 12` (the hand takes no layout height);
  - every `.trick .who` label is reached at its centre by itself (`document.elementFromPoint`), so no card hides a name.
- [ ] **Step 2: Run** `BEELOT_URL=… BEELOT_ENGINE=chromium npx playwright test e2e/landscape-table.spec.ts --project phone-landscape-667 --project phone-landscape-844 --trace off` (the server as `pages/docs/develop.html` says, or `npx vite preview` for these mock-served specs). Expected: FAIL on the bar height, the felt bottom and the covered labels.
- [ ] **Step 3: Commit** `test: check the landscape table's layout (US-263)`.

### Task 3: The slim bar

**Files:** Modify `crates/beelot-server/web/src/table/TableHeader.svelte`.

- [ ] **Step 1:** add a block `@media (max-height: 640px) and (orientation: landscape)` that makes `.top` a flex row (`align-items: center; gap: 0.4rem`) holding `.header` and `.status-row` side by side: `.header` keeps its three parts, `.status-row` takes `flex: 1` with `min-height: 0; margin-top: 0`, and the status pill is one line with ellipsis. The bar is 44 px high; the account button keeps its fixed corner and the header's `padding-inline-end: 10rem`.
- [ ] **Step 2: Run** the Task 2 spec on `phone-landscape-667`. Expected: the bar-height assertion passes; the others still fail.
- [ ] **Step 3: Commit** `feat: one slim bar for the scores and the status in landscape (US-263)`.

### Task 4: The felt, the fan over its edge, my seat chip

**Files:** Modify `src/table/TableView.svelte` (replace its existing `@media (max-height: 640px) and (orientation: landscape)` block at line 250; remove the `.table-screen` grid rows of the portrait layout for this block) and `src/table/Hand.svelte`.

**Produces:** the CSS custom properties `--fan-room` (height of the fan that lies over the felt) and `--landscape-top` (bar plus margins), set on `.table-screen` in landscape, which Task 6 reads.

- [ ] **Step 1:** in the landscape block: `.table-screen` rows become `auto 1fr`; `.bottom` leaves the layout (`position: absolute; inset-inline: env(safe-area-inset-left) env(safe-area-inset-right); bottom: 0; height: 0`) so the `.felt` runs to the bottom margin; `.hand` is laid over the felt's lower edge with its cards hanging off it; `.me` becomes a chip at the bottom left of the felt (`left: max(0.75rem, env(safe-area-inset-left))`), beside the fan. `--hand-cw` and `--trick-cw` are set once, here.
- [ ] **Step 2: Run** the Task 2 spec on both landscape projects. Expected: the felt-bottom assertion and the layout checks pass; the hand does not cover the trick.
- [ ] **Step 3: Commit** `feat: lay the hand over the felt's edge in landscape (US-263)`.

### Task 5: Compact seats

**Files:** Modify `src/table/Seat.svelte`.

- [ ] **Step 1:** in the landscape block: the top seat is one line of 36 px (avatar `1.75rem`, name and count inline, the `.backs` stay hidden); side seats centred vertically on their edges with the avatar over the name and the count; card counts, calls and badges stay, in the smaller form. Names keep their ellipsis at 30 characters (`LONG_NAMES`).
- [ ] **Step 2: Add** a case to `e2e/landscape-table.spec.ts`: the same fixtures with every seat named `LONG_NAMES[0]` (`worstCase` from `./extremes`); `expectLayout` passes and no label is cut (`findTextFaults(page)` returns `[]`).
- [ ] **Step 3: Run** the spec on both landscape projects. Expected: PASS.
- [ ] **Step 4: Commit** `feat: compact seats in landscape (US-263)`.

### Task 6: The trick sized from the room that is left

**Files:** Modify `src/table/TableView.svelte` (`.centre`, `.upturned-card`), `src/table/Trick.svelte` only if the labels need it.

**Consumes:** `--fan-room`, `--landscape-top` (Task 4).

- [ ] **Step 1:** in the landscape block: `.centre` is centred in the usable area (the felt minus the top seat, 36 px, and `--fan-room`); `--trick-cw` is derived from that height (the cross, the points badge to the last name label, is about `4 × --trick-cw` high, tune the constant against the checks), never larger than `4.2rem`; the cards are spaced so that each name label shows; the upturned card (Classic Belote) and the Differenzler trump card stay inside the same area.
- [ ] **Step 2: Run** the Task 2 spec at the three text sizes on `phone-landscape-667` and `phone-landscape-844`. Expected: PASS, including a table of two and of three seats.
- [ ] **Step 3: Commit** `feat: size the trick from the room left in landscape (US-263)`.

### Task 7: The rotation keeps everything

**Files:** Modify `e2e/phone-browser.spec.ts` (the rotation test at line 285).

- [ ] **Step 1:** extend "the table keeps its state and its layout from portrait to landscape and back": give the focus to a hand card and open the table menu before turning; after each turn the same element has the focus and the menu is open; also `expectPlayedCardsVisible(page, "turned")`. Add a second test that turns the phone while a card is flying in (set `localStorage["beelot.effects"] = "full"` for it) and checks the final layout.
- [ ] **Step 2: Run** `--project phone-375 --project phone-landscape-667 --project iphone-390`. Expected: PASS.
- [ ] **Step 3: Commit** `test: the rotation keeps the focus, the menu and the cards (US-263)`.

### Task 8: Every panel fits the landscape frame

**Files:** Modify as the failures show among `AuctionPanel.svelte`, `CoachPanel.svelte`, `RoundResult.svelte`, `PredictionPanel.svelte`, `RoundReview.svelte`, `CoiffeurSlate.svelte`, `LobbyPanel.svelte` (all gated by the one condition, which `tests/landscape-condition.test.ts` enforces).

- [ ] **Step 1: Run** `e2e/key-screens.spec.ts`, `e2e/extremes.spec.ts` and `e2e/auction-layout.spec.ts` (needs the live server) on `phone-landscape-667`, `phone-landscape-844`, `android-landscape` and the two WebKit landscape projects. Expected: failures only on the screens that used the old squeeze.
- [ ] **Step 2: Fix** each in its component (the free middle of the felt, or the sheet it already is). `--auction-reserve` becomes the landscape budget.
- [ ] **Step 3: Re-run** Step 1 and the whole of `npx vitest run`. Expected: PASS.
- [ ] **Step 4: Commit** `feat: fit the panels to the landscape table (US-263)`.

### Task 9: Documentation, accessibility, screenshots

**Files:** Modify `pages/docs/layout-tests.html`; Test `e2e/accessibility.spec.ts`; the approved images under `e2e/screenshots/screens-phone-landscape-844/`.

- [ ] **Step 1:** in `layout-tests.html`, one paragraph: the landscape table, its single condition, `e2e/landscape-table.spec.ts` and the guard test.
- [ ] **Step 2: Run** `e2e/accessibility.spec.ts --project phone-landscape-844`. Expected: PASS.
- [ ] **Step 3: Re-approve the screenshots** of `screens-phone-landscape-844` with `.github/scripts/screenshots.sh` in its pinned container (not possible outside it; say so in the pull request if it cannot be run).
- [ ] **Step 4: Run** the checks of `AGENTS.md`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (Docker for the database tests), and in `web/`: `npm ci && npm run check && npm run lint && npm test && npm run build`. Report what ran and what could not.
- [ ] **Step 5: Commit** `docs: describe the landscape table and its checks (US-263)`; the pull request is `feat: a table made for a phone on its side (US-263)` with `Closes #666` on a line of its own.
