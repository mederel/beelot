# Design: the table core — one stage, unified lobby and auction sheet

**Status:** draft for approval. Story US-270 (issue #715, Phase 23.2, story 23.2.1) within [Beelot's complete experience remake](2026-12-19-complete-experience-remake-design.md) (§5.3 and §8). Visual reference: the "One table, every match state" section of the [mockup gallery](2026-12-19-complete-experience-remake-mockups.html), refined by the [visual polish gallery](2026-12-20-remake-visual-polish-mockups.html). Round result, review and match end are US-271; handoff and reconnect are US-272.

## 1. Intent

A player at a table should never lose the table, the hand or the score. Today the lobby, the auction and the play are separate panels over the felt (`src/table/TableView.svelte`, `LobbyPanel`, `AuctionPanel`, `Hand`), the account button floats over the table, an illegal card is explained only after a tap, and a disabled bid is only greyed. This story makes them one stage with one vocabulary for what is legal, what is the current call and why something is disabled.

Success: in every variant, on every device of the matrix, the scores, the variant and trick status, the seats, the central trick and the hand are visible together in lobby, auction and play; the auction sheet never covers the hand; the legal action is obvious before the player touches anything.

## 2. Scope

In (acceptance criteria of #715):

1. **Stage.** No tab bar and no floating account button at a table. One layout for portrait, landscape and desktop holds the header (scores, variant, trick status), the seats, the central trick and the hand.
2. **Lobby is the table.** Four seats, Sit here, readiness, owner rules, spectators, bot-fill countdown, Start and Start with bots, on the stage instead of a panel that replaces it.
3. **Auction sheet.** A sheet over the visible table that never covers the hand. The current high bid is highlighted in the history; a disabled bid is struck through with its reason. All actions of all eleven variants: take, suit, bid and coinche, contra and recontra, kaput, schieben, the Coiffeur slate, the Differenzler prediction.
4. **Legal cards.** Legal cards rise, glow and carry a "play" tag; the others dim; the status line states the rule in words; an illegal card explains it. A single tap still plays. A new optional setting "Confirm before playing" makes the first tap lift the card and the second play it. Enter, Space and swipe up still play.
5. **Unchanged.** Hint, declarations, reactions, bot comments, Undo and spectators keep their behaviour. API, SSE, snapshots and rules do not change.
6. **Tests and budgets.** Every variant on every device of the matrix; e2e of lobby, auction and play. Every new text goes through `t()` with French and Dutch (the other languages by the existing fallback rules); layouts are checked in the device matrix, large text, RTL and long names; the size and Lighthouse budgets do not regress.

Out: round result, review, match end (US-271), pass-and-play handoff and reconnect (US-272), the Hive and Café looks (23.6), any backend change.

### Anti-goals

- A second table implementation next to the old one, or a feature flag that keeps both. Each slice replaces what it touches.
- A change of the game flow: the order of phases, the pacing and the animations' meaning stay.
- A confirm-before-playing default: a single tap stays the default.

## 3. Approaches

**Delivery (decided by the owner on 2026-12-21): three deployable pull requests**, each one rolling back to the previous release on its own.

| PR | Content | Closing line |
|---|---|---|
| A | Characterization tests of the current table controller and view derivations; the shared stage (no tab bar or account button at a table, one header/felt/hand layout) and the lobby on the stage | `Part of #715` |
| B | The auction sheet: never over the hand, current high bid highlighted, struck-through disabled bids with their reason, all eleven variants | `Part of #715` |
| C | Legal-card affordance ("play" tag, dimming, status line rule, illegal-card explanation), the "Confirm before playing" setting with its Settings row and storage key, final matrix and budget checks | `Closes #715` |

Rejected: one large pull request (too big to review for eleven variants), and auction first (the riskiest part would then be built on a stage that is about to change).

**Layout of the stage** (my call). Keep the existing felt/seat/trick/hand components and re-arrange them with CSS grid areas, one named layout per orientation, instead of rewriting them. The 4,300 lines of `src/table/` hold years of fixes (upturned card, Coiffeur, Differenzler, coach); a rewrite would reopen them. The auction and the lobby become slots of the stage: the lobby fills the central area and the seats; the auction sheet occupies the area between the trick and the hand and its height is capped so that the hand's area is never overlapped (the stage measures the hand's area and gives the sheet the rest, scrolling inside the sheet when a variant needs more).

**Controller split** (my call, per program §8). Only what these three PRs touch is moved: pure view-model functions for the stage layout state, the auction sheet's rows (history with the high bid, disabled reasons) and the card's affordance (legal / dimmed / tagged / explanation) are extracted from `game.svelte.ts` into `src/lib/models/`, with unit tests. The connection and animation parts of `TableGame` are not split in this story.

## 4. Design

### 4.1 Stage (PR A)

- `App.svelte`: the account button and the tab bar are not rendered when `current.view === "table"` (the `at-table` class already exists). Account stays reachable from the table's menu.
- `TableView.svelte` lays out the table with named grid areas: `header`, `felt` (seats and trick), `status`, `sheet` and `hand`. Portrait stacks them; landscape puts scores and status in a side column (the existing landscape table, US-263, is the starting point); desktop centres a stage capped in width.
- The status line sits between the felt and the hand in every stage; its text stays where it is today (`game.status`), the PR C rewrites its content for card play.
- Lobby: the seats are the table's own seats; the panel shrinks to the invitation, rules, readiness and the Start buttons, placed in the `sheet` area, so the four seats stay visible. Behaviour of Sit here, owner rules, spectators, countdown, Start and Start with bots is unchanged.

### 4.2 Auction sheet (PR B)

- `AuctionPanel` becomes the sheet of the `sheet` area, with the hand area reserved below it. The sheet scrolls internally when its content is taller than its area.
- The history marks the current high bid (visually and with `aria-current`), and a disabled bid or value shows the line-through style plus its reason in the existing reason line, reachable by focus and by touch (the reason is not hover-only).
- The variants' special modes (choose, Coiffeur, predict, schieben, kaput, contra/recontra) render inside the same sheet; nothing changes in their rules.

### 4.3 Legal cards and confirmation (PR C)

- `Hand.svelte`: a legal card on the player's turn rises, glows and carries a "play" tag; the others are dimmed. The tag is text (`t("Play")`), not colour alone, and respects the effects setting for motion.
- Status line: on the player's turn it states the rule in words (the existing `table-status` model supplies the text, for example "Follow suit" or "Trump or discard"); a tap on an illegal card shows the reason (as today, `game.refuse`) in the status line and as the card's accessible description.
- Setting: `settings.confirmPlay` (boolean, default off), stored under one additive local key `beelot.confirm-play`; a Settings row in the existing preferences group. With it on, the first tap lifts the card ("Tap again to play"), a second tap on the same card plays it, a tap elsewhere or on another card moves or cancels the lift. Enter, Space and swipe up play at once, as today. No storage migration.

## 5. Constraints

- Content security policy: no inline script or style, no `{@html}`; use `style:` directives.
- Every new text through `t()` with `fr.ts` and `nl.ts`; the Settings row and the "Play" tag are in all ten languages through the existing process, and a translation to be reviewed is listed in the pull request.
- Size and Lighthouse budgets (`pages/docs/` budget files) do not regress; any new CSS is weighed against the style budget.
- The Phase 23.0/23.1 release is the rollback target of PR A; each following PR rolls back to its predecessor.

## 6. Verification

- Unit tests (vitest) for each extracted view-model function; characterization tests of the controller before the stage is changed (PR A).
- Playwright: lobby, auction and play e2e; a per-variant check (all eleven variants) that the hand is not covered by the auction sheet and that header, seats, trick and hand are inside the viewport, on every device of `e2e/devices.ts`, in large text, RTL (Arabic or Hebrew, whichever the matrix uses) and with long names (`e2e/extremes.spec.ts`); a check that no tab bar or account button is present at a table.
- Accessibility specs on the table stay green (`accessibility.spec.ts`); the layout-shift check (US-208) stays green.
- `cargo test --workspace`, the frontend commands of AGENTS.md, and the Lighthouse budget in CI.

## 7. Left to the builder

The exact grid templates per orientation, the animation of the sheet and the lift, the wording of the status line's rules where the existing model has none (to be added with French and Dutch), and which eleven-variant fixtures the e2e reuses from `e2e/mock.ts` and `e2e/fixtures.ts`.

## 8. Open questions for the owner

1. Where does the "Confirm before playing" row live: Settings' existing "Play" group (my proposal), or the table's menu too?
2. Should a returning player on a phone get the confirm setting on by default? (My call: no; one tap stays the default, as the story says.)
