# Design: hand replay, pass-and-play handoff and reconnect (US-272)

**Status:** draft for approval. Story US-272 (issue #717, Phase 23.3, story 23.3.2) within [Beelot's complete experience remake](2026-12-19-complete-experience-remake-design.md) (§5.3 and §8). The model is the [round result and match end spec](2026-12-22-round-result-match-end-design.md) (US-271). Round result and match end are out of scope here.

## 1. Intent

A player should never lose a game to a shared phone, a bad network or a replay. Today the shared hand page steps through the cards but has no full-screen layout, no explanation of what happened in a trick, and no Share action. The table already has pass-and-play covers, bot takeover and takeback toasts, a missed-moves line and a leave confirmation. Those behaviours are right, but three of them are not covered by tests of their own, and the leave confirmation sends the player to whatever page the link named, which can be the game setup rather than Play.

## 2. Scope

In (acceptance criteria of #717), with the state of each:

1. **Hand replay.** A full-screen card stepper with every hand, What if?, an explanation and Share, reusing the review player's model. *This slice:* the replay page fills the screen, names the trick's winner in words after each trick (the explanation), and offers Share (the same link as the review's Share hand). What if? already exists.
2. **Pass-and-play handoff.** The cover hides the next player's cards until an explicit confirmation. *Existing* (`handOff` in `game.svelte.ts`). *This slice:* no change; covered by the existing game tests, and a note in the pull request about its e2e coverage.
3. **Leave.** The confirmation explains the bot takeover and the seat consequences, and the confirmed leave exits to Play, not Setup. *This slice:* a confirmed leave to a setup or game library address goes to `/` (Play); the copy stays as it is (it already names the takeover).
4. **Reconnect.** A returning player sees "A bot plays your seat until the next trick", with the handover and takeback toasts, and reconnect keeps the table and shows the moves missed. *This slice:* the choice of status line moves to a pure function (`seatStatusKey`) with unit tests for connected, bot takeover, takeback and disconnected seats.
5. **Tests.** Recovery journeys (reload, offline, takeover, takeback) and handoff on every variant are e2e journeys. *Not in this slice:* they need the server and the browser suite; they are left for a follow-up and named in the pull request.
6. **Translations.** Every new text goes through `t()` with its translations in all eight dictionaries (`fr`, `nl`, `ar`, `bg`, `de`, `el`, `hy`, `it`). Layout checks (device matrix, large text, RTL, long names) are run by the e2e suite.

Out: round result and match end (US-271); idempotent table creation; the Hive and Café looks.

## 3. Design

### 3.1 Replay explanation (`hand-replay.ts`)

- `trickExplanation(hand, trickNumber)` returns `{ winner, leader }` for a trick from 1 (the seat that won it and the seat that led it), or `null` at the deal or for an unknown trick. It is pure and uses only the server's record.
- The page shows the explanation under the trick status once a trick is complete: "{0} takes trick {1}." with the seat name.

### 3.2 Full-screen replay and Share (`HandReplay.svelte`)

- The page fills the viewport height (`min-height: 100dvh`), with the stepper controls pinned to the bottom so that they stay reachable on a phone.
- Share calls `navigator.share({ url })` when available, else copies `location.href`, like the review's Share hand. The button label is the existing "Share hand".
- The What if? panel and its "Original round" action are unchanged.

### 3.3 Leave (`small.ts`, `game.svelte.ts`)

- `leaveDestination(destination)` returns `/` when the route is the game library or a game's setup (views `game-library` and `table-setup`), and the destination otherwise. `confirmLeave` navigates there.

### 3.4 Reconnect status (`reconnect.ts`, `game.svelte.ts`)

- `seatStatusKey(seat)` returns the translation key of the status line for the viewer's seat: `null` when connected, "A bot plays your seat until the next trick." when taking back, "Bot takeover" when a bot holds the seat, "Disconnected" otherwise. `game.svelte.ts` calls it instead of the inline ternary; the behaviour is unchanged.

### 3.5 Constraints

- No inline `style=""` or `{@html}`; `style:` directives only.
- New texts: "{0} takes trick {1}." in all eight dictionaries.
- The style and Lighthouse budgets must not regress; the bundle budget test runs in `npm test`.

## 4. Verification

- Vitest: `trickExplanation` (winner, leader, deal, unknown trick), `leaveDestination` (game library, setup, Play, other paths), `seatStatusKey` (each connection state), and the existing i18n coverage test for the new text.
- `npm run check`, `npm run lint`, `npm test` (which builds the frontend and runs the bundle budget).
- Not run here: the e2e recovery and handoff journeys and the device-matrix screenshots. They are the follow-up that completes #717.
