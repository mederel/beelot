# Table core Implementation Plan (US-270)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the lobby, auction and card play one table stage, in three deployable pull requests (A: stage and lobby, B: auction sheet, C: legal cards and the confirm setting).

**Architecture:** Keep the existing felt, seat, trick and hand components. The stage is `TableView.svelte`'s grid (`header`, `felt`, `bottom`); each pull request moves one panel from an overlay into that grid. View derivations go into pure functions in `src/lib/models/` with unit tests; `TableGame` keeps the connection and animation code.

**Tech Stack:** Svelte 5, TypeScript, Tailwind CSS 4, Vite, vitest, Playwright (`crates/beelot-server/web/`).

**Spec:** `docs/superpowers/specs/2026-12-21-table-core-design.md` (program: `2026-12-19-complete-experience-remake-design.md` §5.3, §8).

## Global Constraints

- No inline script or style, no `{@html}` in components: use `style:` directives.
- Every new text through `t()` with its French and Dutch in `src/lib/i18n/fr.ts` and `nl.ts`.
- API, SSE, snapshots and rules do not change; no migration.
- Pull request titles are Conventional Commits; commits are GPG-signed (`-S`) and carry the Claude trailers.
- PR A is `Part of #715`; PR B is `Part of #715`; PR C is `Closes #715`.
- Size and Lighthouse budgets do not regress (style budget file; run `npm test`, which builds first).
- The formatter is Biome, never prettier. Cap memory on vitest runs (`NODE_OPTIONS=--max-old-space-size=2048`); no `assert.equal` on DOM nodes.

## Review Focus

- A table opened on a phone in landscape (height ≤ 640): the lobby seats and the Start buttons stay on screen (landscape-table specs).
- A lobby of two seats (Klaberjass) or three seats (Differenzler): only the seats of the variant are drawn, none empty beyond its count.
- A guest who is not seated yet sees "Sit here" on each free seat of the felt and can still reach it by keyboard.
- Long names and Arabic (RTL) on the felt seats of a lobby do not overlap each other or the invitation code.
- A spectator at a lobby sees the seats and no Sit here/Ready/Start controls.

## PR A — stage and lobby (this pull request)

### Task 1: no account button at a table

**Files:** Modify `src/App.svelte` (the `{#if current.view !== "home" && !settingUp}` block); Test `tests/components/app.test.ts` (next to "Home has no floating account button").

**Interfaces:** Produces: `<AccountButton />` is rendered unless `current.view` is `"home"` or `"table"`, or the setup is open.

- [ ] **Step 1: Write the failing test** `"a table has no floating account button and no tab bar"`: navigate to `/online/private/table/T1` with the mocked API used by the neighbouring test, `await vi.waitFor(() => assert.ok(document.querySelector(".table-screen")))`, then `assert.ok(!document.querySelector("a.account"))` and `assert.ok(!document.querySelector("nav"))`.
- [ ] **Step 2: Run** `cd crates/beelot-server/web && NODE_OPTIONS=--max-old-space-size=2048 npx vitest run tests/components/app.test.ts` — Expected: the new test FAILS on the account button.
- [ ] **Step 3: Implement**: add `&& current.view !== "table"` to the condition.
- [ ] **Step 4: Run the same command** — Expected: PASS.
- [ ] **Step 5: Commit** `feat: remove the floating account button from the table`.

### Task 2: lobby seats on the felt

**Files:** Modify `src/table/TableView.svelte` (render the lobby's empty seats and give `Seat` the lobby data), `src/table/Seat.svelte` (a lobby presentation: team label, "Empty seat", `Sit here` button, ready/connection line), `src/table/LobbyPanel.svelte` (remove the `.seats` grid and its CSS); Test `tests/components/lobby.test.ts`, `tests/table/game.test.ts`.

**Interfaces:**
- Consumes: `game.lobby.model.seats: LobbySeat[]` (`src/lib/models/lobby-model.ts`), `game.onlineAction({ type: "seat", position })`.
- Produces: `Seat.svelte` takes an optional prop `lobbySeat?: LobbySeat`; when set it renders the lobby presentation of that seat (also for an empty seat, which has `seat.name === ""`). The felt draws a seat slot for every lobby seat of the variant's seat count, not only named ones.

- [ ] **Step 1: Write the failing tests** in `tests/components/lobby.test.ts`: (a) `"the free seats of the lobby are on the felt, each with a Sit here button"` — mount the table with the `lobby_waiting` fixture shape the file already builds; assert `.felt .seat-slot` count equals the table's seat count and `.felt button.sit` exists for each free seat; (b) `"Sit here sends the seat's position"` — click it and assert the `seat` action body; (c) `"the lobby panel no longer lists the seats"` — `assert.ok(!document.querySelector("section.lobby .seats"))`; (d) `"a spectator sees the seats and no Sit here"`.
- [ ] **Step 2: Run** `npx vitest run tests/components/lobby.test.ts` — Expected: FAIL.
- [ ] **Step 3: Implement** as in Interfaces; the seat names, avatars, ready and connection lines come from `LobbySeat`; keep the existing accessible names (`Sit here, seat {0}` / `Sit here, {0} seat`). Delete the panel's seat CSS.
- [ ] **Step 4: Run** the lobby tests and `tests/table/game.test.ts` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: seat the lobby at the table's own seats`.

### Task 3: the lobby sheet sits under the felt, not over it

**Files:** Modify `src/table/TableView.svelte` (render `LobbyPanel` inside `.bottom` instead of after it), `src/table/LobbyPanel.svelte` (drop the absolute positioning; `max-height: min(50dvh, 26rem)`, scroll inside); Test `e2e/key-screens.spec.ts` ("a private table's lobby"), `e2e/extremes.spec.ts` ("the lobby, with a long code"), `e2e/layout.ts` (the `section.lobby` modal exemption stays), a new check in `e2e/table-layout.ts`.

**Interfaces:** Produces: `expectLobbySeatsVisible(page)` in `e2e/table-layout.ts`: every `.felt .seat-slot` of the lobby is inside the viewport and none overlaps `section.lobby`.

- [ ] **Step 1: Write the failing check** `expectLobbySeatsVisible` and call it from the owner's and the guest's lobby tests and the Arabic lobby test.
- [ ] **Step 2: Run** `npx playwright test e2e/key-screens.spec.ts -g "lobby" --project=iphone-390` (project names from `e2e/devices.ts`) — Expected: FAIL (the panel covers the seats).
- [ ] **Step 3: Implement** as listed; the felt keeps `min-height: 0` so it shrinks above the sheet.
- [ ] **Step 4: Run** the same command plus the `landscape-table`, `extremes` ("the lobby, with a long code") and `layout-shift` specs on a phone and a desktop project — Expected: PASS, with screenshot baselines of the lobby regenerated only where the layout changed (`e2e/screenshots`, via the repository's documented command in `pages/docs/layout-tests.html`).
- [ ] **Step 5: Commit** `feat: show the lobby under the table instead of over it`.

### Task 4: characterization of the stage and the pull request

**Files:** Test `tests/table/game.test.ts`; Modify `pages/docs/layout-tests.html` (one line: the table has no tab bar or account button; the lobby seats check).

- [ ] **Step 1: Write characterization tests** pinning today's controller: stage is `"lobby"` for a waiting table and `"play"` for a trick fixture; `game.status` for each; `game.seats.length` for four-, two- and three-seat tables.
- [ ] **Step 2: Run** `npx vitest run tests/table` — Expected: PASS (they describe current behaviour, so they pass before and after Tasks 1–3; run them against `main` first with `git stash` to confirm).
- [ ] **Step 3: Run the full gates** `npm run check && npm run lint && npm test && npm run build` in `web/`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (Docker for MariaDB).
- [ ] **Step 4: Commit** `test: characterize the table stage`.
- [ ] **Step 5: Open the pull request** `feat: remake the table stage and lobby` with `Part of #715` and the Claude footer; turn on auto-merge (`gh pr merge <n> --auto --squash`) after `git fetch origin main:main` and checking the branch is on fresh main.

## PR B — auction sheet (own plan section, written when PR A has merged)

Tasks, in order: (1) `src/lib/models/auction-sheet.ts` gains `highBid` and per-entry `current` flags (unit tests for all eleven variants' histories); (2) the sheet takes the `bottom` area above the hand with a capped, internally scrolling height (`e2e/auction-layout.spec.ts` extended: hand never covered, every variant, every device); (3) disabled bids are struck through with their reason, reachable by focus and touch; (4) the pull request, `Part of #715`.

## PR C — legal cards and the confirm setting (own plan section, written when PR B has merged)

Tasks, in order: (1) `src/lib/models/card-affordance.ts` (pure: legal, dimmed, tag, explanation) with tests; (2) `Hand.svelte` tag and dimming, status line rule in words; (3) `settings.confirmPlay`, key `beelot.confirm-play`, Settings row, tap-twice behaviour with Enter/Space/swipe immediate; (4) final matrix and budget checks; (5) the pull request, `Closes #715`.
