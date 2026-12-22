# Design: Tables — Find game, Private and Friends as one feature

**Status:** draft for approval. Story US-273 (issue #718, Phase 23.4, story 23.4.1) within [Beelot's complete experience remake](2026-12-19-complete-experience-remake-design.md) (§4 route contract, §5.2 Tables). Visual reference: the "Tables" section of the [mockup gallery](2026-12-19-complete-experience-remake-mockups.html), refined by the [visual polish gallery](2026-12-20-remake-visual-polish-mockups.html). Follows #707 (US-268, Phases 23.0+23.1) and the table-core stories (US-270/271/272). The server-rendered invite preview is US-283 and stays out of scope.

## 1. Intent

Today the Tables tab opens the generic Crew destination (`pages/Crew.svelte`): create, join, friends and a link to Find a game (`pages/Public.svelte`) are one long page, an invite link `/join/{code}` redirects through it, and a friend link `/friends/add/{code}` acts immediately without a confirmation. A player looking for opponents, for their crew or for their friends hunts through one page that serves all three jobs.

Success: one Tables feature with three peer panels — **Find game**, **Private**, **Friends** — each with its own job, its own address and its own loading, empty, guest, offline, error and Retry states; invite and friend links open dedicated confirmations with inline errors; quick match, joining and creating a private table ask before replacing an active seat; a public leaver wait never blocks private tables, solo play or watching.

## 2. Scope

In (acceptance criteria of #718):

1. **Three peer panels** replace the generic Crew destination. Find game: variant, display name, players online, Quick match, open tables and the localized `leaver-wait` minutes. Private: create, six-character join, Watch, invite code with copy, share and QR, open tables and an explicit Forget. Friends: friend link copy and share, requests, presence and Invite to table.
2. **Leaver wait stays public.** Private tables, solo play and watching are not blocked by a public leaver wait (server behaviour of US-231, unchanged); the Find game panel says so when it shows the wait.
3. **Dedicated confirmations.** `/join/{code}` and `/friends/add/{code}` open their own confirmation views with inline errors, not a redirect through a generic page. Quick match, joining with a code and creating a private table ask before replacing an active seat.
4. **States.** Every panel has loading, empty, guest, offline, error and Retry states.
5. **Tests.** Invite, quick-match and leaver-wait journeys.
6. **Texts and layouts.** Every new text through `t()` with French and Dutch (the other languages through the existing process); layouts checked in the device matrix, large text, RTL and long names; size and Lighthouse budgets do not regress.

Out: the server-rendered invite preview (US-283), the lobby on the table stage (US-270), Daily (23.4.2), any backend change, clubs and tournaments UI (US-232).

### Anti-goals

- No second Tables implementation next to the old one: the panels replace `pages/Crew.svelte` and `pages/Public.svelte`, which are deleted.
- No change of API, SSE, snapshots or game rules; the server keeps answering `/join/{code}` with the invite handler and its Open Graph tags.
- No new storage key: the panels read the existing session and resume keys; Forget only removes existing records.

## 3. Approaches

**Delivery (my call): one pull request.** The three panels share one page, one panel selector and one set of states; splitting them would ship intermediate pages whose panel selector points at panels that do not exist yet. The PR carries its spec and plan, as AGENTS.md requires, and rolls back to the previous release on its own. Rejected: three PRs (A/B/C), each of which would need its own half-built Tables page.

**One page, three panels, addresses that keep working** (my call, per the program's route contract). The canonical address is `/tables` (Find game panel). `/tables?panel=private` and `/tables?panel=friends` open the other two panels; the segmented control navigates between these addresses, as Progress does between its segments (program §5.5). The existing addresses remain valid aliases that open the corresponding panel directly, not a redirect chain: `/online/public` renders the Find game panel, `/online/private` the Private panel, `/online/private/new` the setup sheet over the Private panel. The manifest gains one entry (`/tables`) and a `panel` field on the alias entries; the Rust server reads the same manifest, so `/tables` is served with no server code change. Shared table, invite, friend and hand URLs keep their exact shapes.

**Dedicated confirmation views** (my call). `/join/{code}` changes manifest view from `private` to a new `join` view; `/friends/add/{code}` from `private` to a new `friend` view. The server's invite handler is untouched (class `invite` stays; US-283 owns the preview). The join confirmation shows the code, the display name, Join and Watch, and inline errors; the friend confirmation shows an explicit Add friend button, the server's answer inline (friends now / request sent), and the sign-in offer on a 401. Both ask before replacing an active seat (join only; watching takes no seat).

**Reuse, not rewrite** (my call). The panels are built from what Crew and Public already do and from the Phase 23.0/23.1 design system (`Button`, `Card`, `Field`, `Segmented`, `Sheet`, `Skeleton`, `CodeBoxes`, `QrCode`): the quick-match form and its active-seat question move from Public into the Find game panel, the create/join/friends sections move from Crew into the Private and Friends panels, and the invite code's copy/share/QR reuses the lobby's patterns (`LobbyPanel`) against the `invitationCode` the table snapshots already carry. Pure choices (panel of an address, the panel's address, the leaver-wait minutes of an error) sit in one pure model module with unit tests.

## 4. Design

### 4.1 Routes and the page

- `route-manifest.json`: add `{ "path": "/tables", "class": "spa", "view": "tables", "tab": "tables" }`; `/online/private` and `/online/public` become view `tables` with `"panel": "private"` / `"panel": "find"`; `/online/private/new` keeps its setup sheet over view `tables`; `/join/{code}` gets view `join`; `/friends/add/{code}` gets view `friend`.
- `lib/models/routes.ts`: the `View` union loses `private` and `public`, gains `tables`, `join`, `friend`; `Route` gains an optional `panel` (`find` | `private` | `friends`), read from the entry's `panel` field, else from the `?panel=` query, else `find`. The Tables tab's href becomes `/tables`.
- `App.svelte`: three lazy chunks (`features/tables/Tables.svelte`, `JoinTable.svelte`, `AddFriend.svelte`) replace the Crew and Public chunks; the titles map gains `tables`, `join`, `friend`. The invite banner's join keeps its behaviour; its error goes to the Private panel through the existing notices mechanism instead of a bound Crew message.
- `features/tables/Tables.svelte`: the page header, the segmented panel selector (Find game / Private / Friends) that navigates between the panel addresses, and the active panel. A notice left for `/online/private`, `/online/public` or `/tables` (a table that is gone, a join that failed) shows once above the panel.

### 4.2 Find game panel

- The display name, the variant `Segmented` (all eleven variants) and Quick match move from `Public.svelte`, with the active-seat question (`Sheet`): keeping the table calls nothing; leaving runs leave, forget and quick match once.
- Players online: the `/api/lobby/activity` answer already carries `online`; the panel polls it every 30 s (`ONLINE_REFRESH_MS`) and shows the localized `players-online` count, as Home does, next to the existing waiting/tables counts (the `.activity` list keeps its markup for the layout tests).
- Open tables: the tables this tab holds tokens for (`openTables(snapshots)`), as resume links; loading shows a `Skeleton`, a failure shows the error and a Retry, an empty list says so.
- Leaver wait: a quick-match refusal carries the server's `leaver-wait` code; the panel shows the localized minutes (the API wrapper already localizes the server's message) and the line "Private tables, solo games and watching stay open." Private join, Watch and solo play never call quick match and are never blocked.

### 4.3 Private panel

- Create: the existing card to `/online/private/new`. The setup sheet (crew mode) asks before replacing an active seat, through the same shared `SeatQuestion` sheet as quick match and join; creating solo or pass-and-play tables takes no private seat and does not ask.
- Join: the display name, the six `CodeBoxes`, Join and Watch, as today; joining asks before replacing an active seat, watching does not.
- Open tables: as in Find game, plus per table an explicit **Forget** (leave the table if seated, then remove the tab's token, the device's resume record and the private-session pointer) and, for a private table that waits for players, its invitation code with Copy, Copy link, Share and QR (the snapshot's `invitationCode`; the same `inviteLinkUrl` and `QrCode` as the lobby).

### 4.4 Friends panel

- Signed out: a guest card with the sign-in offer (Settings) — friends are an account feature.
- Signed in: the friend link with Copy and Share, the requests (Accept/Decline), the friends with their presence dot and Remove, and per friend an **Invite** button that invites them to the private table this tab holds a seat at (`inviteFriend`); with no active private table the button is disabled and the panel says to open one first. Loading, error (with Retry) and empty states are explicit; the friends store gains an `error` flag so the panel can tell a failure from an empty list.

### 4.5 Confirmation views

- `JoinTable.svelte` (view `join`): the code from the address (normalized; anything that is not six letters and digits shows an inline error and a link to the Private panel), the display name, Join and Watch, inline errors, the active-seat question on Join. Success enters the table as today. No redirect through another page.
- `AddFriend.svelte` (view `friend`): an explicit Add friend button POSTs `/api/friends/link`; the answer shows inline ("You and {0} are friends now." / "Friend request sent to {0}. They need to accept it."), a 401 shows the existing sign-in offer, any other failure shows inline with Retry. Nothing is sent before the player asks.

### 4.6 Shared pieces

- `features/tables/SeatQuestion.svelte`: the active-seat `Sheet` (title and Keep button as today; the message and the confirm label are props, so quick match keeps its current words and join/create get their own).
- `features/tables/OpenTablesList.svelte`: the open-tables list (resume links, optional Forget, optional invite-code block), used by both panels.
- `features/tables/tables-model.ts`: pure functions — `panelPath(panel)`, `panelOf(entry panel, path)`, `leaverWaitMinutes(error body)`, `validJoinCode(code)` — with unit tests. No DOM, no translation.

## 5. Constraints

- Content security policy: no inline script or style, no `{@html}`; `style:` directives only. No night colour written by hand in the new components (the imports test lists them).
- Every new text through `t()`; French and Dutch are written with the story, the other six required languages (de, it, bg, hy, el, ar) are provided and listed in the pull request for native review, as the repo's translation process requires. Croatian keeps its Bela-only coverage and falls back to English.
- Import layers stay as `tests/imports.test.ts` defines them: pure choices in the feature's model module, components under `lib/features/tables/`; the design system imports no feature.
- Size and Lighthouse budgets (`build/bundle-budget.json`, the gzip check in `tests/skeleton.rs`) do not regress; the new pages are lazy chunks, and the deleted Crew/Public chunks free their bytes. Any budget raise is argued in the pull request.
- The previous release is the rollback target; the old addresses keep working as aliases, so a rolled-back client and a new shared link never strand a player.

## 6. Verification

- Unit tests (vitest) for the pure model; component tests for the journeys the issue names: quick match (seat kept, seat given up, straight match, leaver-wait shown with its minutes and the reassurance line), invite (the join confirmation joins, shows inline errors, asks before replacing a seat; the friend confirmation adds, shows the answer, offers sign-in on a 401), and the leaver-wait journey (quick match refused, private join and watch unaffected).
- `tests/page.test.ts` follows the manifest (23 entries, the new views and panels); `tests/components/app.test.ts` mounts the new screens in all eight languages; the Rust `tests/skeleton.rs` SPA list gains `/tables`.
- Playwright: the existing layout matrix keeps passing through the aliases; the screens that asserted the old Crew content (friends visible on `/online/private`, the home-page join flow) are updated to the new addresses and the dedicated join confirmation; `/tables`, both panel addresses, `/join/{code}` and `/friends/add/{code}` join the every-size layout list (`e2e/pages.spec.ts`) and the long-name/large-text extremes.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, and in `web/`: `npm ci && npm run check && npm run lint && npm test && npm run build`.

## 7. Left to the builder

The exact wording of the new texts (this spec names them; French and Dutch are written with the code), the panel's visual arrangement inside the existing page grid, and which existing e2e mocks each updated journey reuses.

## 8. Open questions for the owner

1. Forget leaves the table server-side when the player holds a seat (a bot takes over, and a public leave counts towards the leaver wait, US-231) and always removes the local records (my call, in §4.3). Should Forget instead only remove the local records and leave the seat held?
2. The six non-fr/nl translations supplied with the story are listed for native review in the PR (my call, per the repo's process). Should they instead fall back to English until reviewed?
