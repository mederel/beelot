# Plan: Tables — Find game, Private and Friends (US-273, issue #718)

Companion to [the design](../../specs/2026-12-22-tables-remake-design.md). One pull request, branch from a fresh `main`, Conventional Commits title `feat: remake Tables as Find game, Private and Friends`, description with `Closes #718` on its own line. The design's open questions are answered as the spec proposes unless the owner says otherwise in review.

## Step 1 — Spec and plan (this PR, first commits)

- `docs/superpowers/specs/2026-12-22-tables-remake-design.md`
- `docs/superpowers/plans/2026-12-22-tables-remake.md`

## Step 2 — Routes (manifest, router, App)

1. `web/src/lib/models/route-manifest.json`: add `/tables` (view `tables`, tab `tables`); `/online/private` → view `tables` + `"panel": "private"`; `/online/public` → view `tables` + `"panel": "find"`; `/online/private/new` → view `tables` + `"panel": "private"` (sheet and mode unchanged); `/join/{code}` → view `join`; `/friends/add/{code}` → view `friend`.
2. `web/src/lib/models/routes.ts`: `View` = … `"tables" | "join" | "friend"` … (drop `private`/`public`); `Entry.panel?: TablesPanel`; `Route.panel?: TablesPanel`; `routeFor` reads the entry's panel, else a valid `?panel=` query, else `find`, for view `tables` only; `tabs` Tables href → `/tables`.
3. `web/src/App.svelte`: lazy loaders for `Tables.svelte`, `JoinTable.svelte`, `AddFriend.svelte` replace `loadCrew`/`loadPublic`; titles `tables: "Tables"`, `join: "Join a table."`, `friend: "Add a friend."`; render the three views; the invite banner's `joinInvite` error does `notices.set("/online/private", message)` + `navigate("/online/private")` instead of the removed `crewMessage` binding.
4. Delete `web/src/pages/Crew.svelte` and `web/src/pages/Public.svelte`.
5. `crates/beelot-server/tests/skeleton.rs`: add `"/tables"` to `SPA_PATHS` (30 → 31).

## Step 3 — The Tables feature (new files under `web/src/lib/features/tables/`)

1. `tables-model.ts` (pure): `panelPath`, `leaverWaitMinutes`, `validJoinCode`. The `TablesPanel` type and the panel parsing live in `lib/models/routes.ts`: the route reads its panel there (the `?panel=` query wins, then the entry's own panel, then Find game), and `Route.panel` is set only for the Tables view so the other views keep their exact shape.
2. `SeatQuestion.svelte`: the active-seat `Sheet`; props `open` (bindable), `message`, `confirmLabel`, `onconfirm`.
3. `OpenTablesList.svelte`: props `tables`, `loading`, `forgettable`, `onforget`; resume links, a loading skeleton and an empty note, optional Forget, optional invite-code block (code, Copy, Copy link, Share, QR in a `Sheet`).
4. `open-tables.ts`: `loadOpenTables()` (tokens → snapshots → `openTables`), `forgetOpenTable(table)` (leave if seated, forget token/resume/session).
5. `FindGamePanel.svelte`: from `Public.svelte` — name, variant `Segmented`, Quick match, `SeatQuestion`; players online + waiting/tables from `/api/lobby/activity` polled at `ONLINE_REFRESH_MS`; open tables via `OpenTablesList` (not forgettable); leaver-wait error shows the localized minutes + "Private tables, solo games and watching stay open."
6. `PrivatePanel.svelte`: from `Crew.svelte` — create card, join form (name, `CodeBoxes`, Join/Watch) with `SeatQuestion` on Join; open tables forgettable, with the invite-code block for waiting private tables (`snapshot.table.invitationCode` — extend `OpenTable` in `lib/models/small.ts` with `code: string | null` and `kind`).
7. `FriendsPanel.svelte`: from `Crew.svelte` — guest card (sign-in offer), friend link Copy/Share, requests, presence, Remove, Invite (to the active private table; disabled with a hint otherwise); loading/error/Retry via a new `error` flag on the friends store (`lib/stores/friends.svelte.ts`, additive).
8. `Tables.svelte`: header, panel `Segmented` navigating with `panelPath`, active panel, one-time notices from `/online/private`, `/online/public`, `/tables`.
9. `JoinTable.svelte` (view `join`): code from the address, inline error when invalid, name, Join (with `SeatQuestion`) and Watch, inline errors, success enters the table.
10. `AddFriend.svelte` (view `friend`): explicit Add friend → `POST /api/friends/link`, inline answer via `linkMessage`, 401 → the existing sign-in offer, other failures inline with Retry.
11. `lib/features/play/TableSetup.svelte`: in crew mode only, ask with `SeatQuestion` before `controller.deal` when `getPrivateSession()` holds a seat; confirm leaves and forgets first, as quick match does.

## Step 4 — Texts (8 dictionaries)

Append a "Tables (US-273)" section to `fr`, `nl`, `de`, `it`, `bg`, `hy`, `el`, `ar` (before each dictionary's closing `};`): "Find a game, join your crew or bring your friends.", "Private", "No open tables.", "Forget", "Open a private table to invite your friends.", "Sign in to see your friends.", "Join a table.", "A friend invites you to this table. Join with your name, or just watch.", "An invitation code is six letters and digits.", "Add a friend.", "A friend shared their link with you. Add them to your friends?", "Add friend", "This gives up your seat at your current table.", "Leave and join this table", "Leave and create a table", "Private tables, solo games and watching stay open.", "Add me as a friend on Beelot", "Loading". French and Dutch reviewed with the story; the other six listed in the PR for native review. Every literal passed to `t()` must exist in all eight (`tests/i18n/coverage.test.ts`).

## Step 5 — Tests

1. New `web/tests/models/tables-model.test.ts` (pure functions).
2. New `web/tests/components/tables-page.test.ts` (replaces `public-page.test.ts`, deleted): quick match with a seat (ask, keep, leave), without a seat, error frees the button, leaver-wait shows minutes + reassurance.
3. New `web/tests/components/join-page.test.ts`: join confirmation joins and navigates, inline error, seat question; friend confirmation adds, shows the answer, 401 shows the sign-in offer.
4. `web/tests/components/app.test.ts`: screen names, add `/tables`, `/join/ABC234`, `/friends/add/ABC234`; nav Tables href `/tables`.
5. `web/tests/page.test.ts`: manifest 22 → 23; `/join/ABC234` expects view `join`; add panel assertions for `/tables`, `/tables?panel=private`, `/online/private`, `/online/public`.
6. `web/tests/imports.test.ts`: the no-night-colour list replaces `pages/Public.svelte` with the new feature files.
7. e2e: `key-screens.spec.ts` and `phone-browser.spec.ts` crew/friends screens → `/tables?panel=friends`; `pages.spec.ts` home-join flow → the dedicated `/join/{code}` confirmation, and PATHS gains `/tables`, `/tables?panel=private`, `/tables?panel=friends`, `/join/ABC234`, `/friends/add/ABC234`; `extremes.spec.ts` long-friends screen visits the Friends panel and the Private panel separately.

## Step 6 — Gates and delivery

- Run (or, in a sandbox without cargo/npm network, state plainly that they could not be run and let CI verify): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`; in `web/`: `npm ci && npm run check && npm run lint && npm test && npm run build`.
- Push the branch, open the PR with `Closes #718`, watch the checks and fix failures with new commits. Auto-merge stays off until the owner has seen the CI result and the verification limits stated in the PR (no local gates, unsigned commits); the owner enables it or merges.
- After merge: check that issue #718 closed.
