# US-252 Short Code and QR Code Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A player joins a private table by typing its code on the home page, or by scanning the lobby's QR code.

**Architecture:** Frontend only, plus one server test. Home navigates to the existing `/join/{code}` route; the lobby
opens a `Sheet` that loads `uqr` on demand and draws the matrix as one SVG path.

**Tech Stack:** Svelte 5, TypeScript, Vite, Vitest, Playwright, `uqr`.

**Spec:** `docs/superpowers/specs/2026-12-17-private-table-short-code-design.md`

## Global Constraints

- The code format (six characters of `tables/codes.rs`) and the existing links do not change.
- No inline `style="…"` and no `{@html}` (content security policy).
- Every new text goes through `t()`, translated in all nine files of `src/lib/i18n/` (ar, bg, de, el, fr, hr, hy, it, nl).
- No `assert.equal` / `deepEqual` on DOM nodes in tests (it can exhaust memory).
- `package-lock.json` is committed with `package.json`. Commits are GPG-signed.
- Paths below are relative to `crates/beelot-server/web/` unless they start with `crates/`.

## Review Focus

- The clipboard is refused or missing: the code stays on screen and "Copied" is not shown (Task 3).
- The QR chunk fails to load (offline, or a new release): the sheet says so instead of staying empty (Task 3).
- A code typed in lower case, or pasted with a dash or spaces, on the home page: it opens `/join/ABC234` (Task 2).
- The home form sent with a box empty: nothing happens, the browser asks for it (Task 2).
- A light theme or forced colours making the QR code unreadable: it is always black on white (Task 3).

---

### Task 1: Server test, a full table refuses its code

**Files:** Test: `crates/beelot-server/tests/table_routes.rs`

The story asks for create, join and expiry tests. Create and join are in this file; expiry is
`online_tables_are_capped_and_idle_tables_evicted_with_their_codes` in `src/tables/registry_tests.rs`.

- [ ] **Step 1:** Add `a_full_table_refuses_its_code`: `private(&app, "Ana", "CONTREE")`, three `join`s, then a fourth
  `POST /api/tables/join`; assert `StatusCode::CONFLICT`, `error["code"] == "table-full"`, and no `playerToken`.
- [ ] **Step 2:** `cargo test -p beelot-server --test table_routes a_full_table` passes (the behaviour exists).
- [ ] **Step 3:** Commit `test: a full private table refuses its code (US-252)`.

### Task 2: A code on the home page

**Files:**
- Modify: `src/pages/Home.svelte`, `src/lib/i18n/*.ts`
- Test: `tests/components/home-page.test.ts`, `e2e/pages.spec.ts`

**Interfaces:** Consumes `CodeBoxes` (`bind:value`, `labelledby`) and `navigate` from the router store.

- [ ] **Step 1:** In `home-page.test.ts`, add `"a code typed on the home page opens its invite"`: dispatch `input` with
  `abc-234` on the first `.join-code input`, submit the form, assert `location.pathname === "/join/ABC234"`.
  Add `"the six boxes are required"`: every `.join-code input` has `required`.
- [ ] **Step 2:** `npx vitest run tests/components/home-page.test.ts` fails (no `.join-code`).
- [ ] **Step 3:** Add `<form class="join-code glass">` before `section.modes`: title `t("Have a code?")` (the boxes'
  `labelledby`), `CodeBoxes`, submit `Button` `t("Join table")`. On submit: `preventDefault`, `navigate(`/join/${code}`)`.
- [ ] **Step 4:** The test passes; add `"Have a code?"` to the nine languages; `npx vitest run tests/i18n` passes.
- [ ] **Step 5:** In `e2e/pages.spec.ts`, add `"a friend joins by typing the code on the home page"`: the host opens
  `/online/private`, creates a table through the UI and reads the code from `.code`; a second browser context opens `/`,
  types it, presses "Join table", presses "Join table" again on the form that opens, and both lobbies show two names.
- [ ] **Step 6:** Commit `feat: join a private table by its code from the home page (US-252)`.

### Task 3: The lobby's QR code

**Files:**
- Create: `src/lib/models/qr.ts`, `src/lib/ui/QrCode.svelte`, `tests/models/qr.test.ts`, `tests/components/lobby.test.ts`
- Modify: `package.json`, `package-lock.json`, `src/table/LobbyPanel.svelte`, `src/lib/i18n/*.ts`

**Interfaces:**
- Produces: `qrPath(modules: boolean[][]): string`, one `M{x} {y}h1v1h-1z` per dark module, row by row.
- Produces: `QrCode.svelte`, props `{ text: string; label: string }`.

- [ ] **Step 1:** `qr.test.ts`: `qrPath([[true, false], [false, true]]) === "M0 0h1v1h-1zM1 1h1v1h-1z"` and `qrPath([]) === ""`.
- [ ] **Step 2:** `lobby.test.ts`, mounting `LobbyPanel` with a controller loaded from `../tests/contract/lobby_waiting.json`
  as `tests/components/table.test.ts` does: "Copy" writes the invitation code to the stubbed `navigator.clipboard` and the
  button then reads "Copied"; a rejected `writeText` leaves "Copy"; "QR code" opens a dialog holding
  `svg[role="img"] path` with a non-empty `d`; with `vi.doMock("uqr")` throwing, the dialog holds the failure text.
- [ ] **Step 3:** Run both; they fail.
- [ ] **Step 4:** `npm install uqr`. Write `qrPath`. `QrCode.svelte` does `await import("uqr")`, `encode(text, { border: 4 })`,
  and draws `<svg viewBox="0 0 {size} {size}" role="img" aria-label={label}>` with a white `rect` and a black `path`;
  on failure, `t("The QR code could not be drawn. Copy the link instead.")`.
- [ ] **Step 5:** In `LobbyPanel.svelte`, add the button `t("QR code")` after "Copy link", opening a
  `Sheet variant="dialog" backCloses` titled `t("Scan to join this table")` with
  `<QrCode text={inviteLinkUrl(location.origin, model.code)} />`.
- [ ] **Step 6:** Add the three texts to the nine languages; `npm test` passes, bundle budget included.
- [ ] **Step 7:** Commit `feat: show the invite link as a QR code in the lobby (US-252)`.

### Task 4: Layout checks, screenshots, full run, pull request

**Files:** Modify: `e2e/key-screens.spec.ts`, `e2e/screenshots/` (the home and lobby images)

- [ ] **Step 1:** In the lobby test of `key-screens.spec.ts`, as the owner: press "QR code", expect the dialog's `svg`,
  `expectLayout(page, "the lobby's QR code")`. The home page is already a key screen.
- [ ] **Step 2:** Run `npm run check && npm run lint && npm test && npm run build`, `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, then `npm run e2e` against a running server.
- [ ] **Step 3:** Regenerate the screenshots that changed (`pages/docs/layout-tests.html#regenerate-screenshots`) and look
  at each one.
- [ ] **Step 4:** Commit, push, open the PR with `Closes #580` on its own line, turn on auto-merge (squash), watch CI.
