# Design: round result, review and match end (US-271)

**Status:** draft for approval. Story US-271 (issue #716, Phase 23.3, story 23.3.1) within [Beelot's complete experience remake](2026-12-19-complete-experience-remake-design.md) (§5.3). Visual reference: the "Round result and match end" section of the [visual polish gallery](2026-12-20-remake-visual-polish-mockups.html) and the [wireframes](2026-12-19-complete-experience-remake-mockups.html). Hand replay and What if? are US-272.

## 1. Intent

A player who has just finished a deal should understand how the points were made and play on in one tap. Today the round result hides its breakdown behind a disclosure, has two equal primary buttons (Deal next round and Results), and the match end spreads six secondary actions over the screen beside Rematch. Confetti plays for any match the viewer's team wins, including "first game" goals, and also when reduced motion is requested.

## 2. Scope

In (acceptance criteria of #716):

1. **Round result.** Outcome and Deal next round first. A made contract is stamped like a seal. The points count up, the score bars move from the previous match score toward the new one (toward the target), and the breakdown is visible straight away (no disclosure). Review is the only secondary action; Results moves to the table menu.
2. **Review.** Already shows every hand, trick stepping, per-card reasons, the costly-card summary and Share hand (US-066, US-067, US-149, US-234). No behaviour change; it is checked by the existing tests.
3. **Match end.** Rematch is the one primary action. Confetti only when the viewer's team wins the match, and only when the effects setting is Full (not Reduced, not Off). Back to Play is secondary. View table, New game, Download game file, Feedback and Report move into a "More" overflow menu. The account offer stays optional and dismissible.
4. **Tests.** Unit tests for the round-result score model and the match-end rules; the existing e2e journeys are updated to the new placement (overflow menu).
5. **Unchanged.** API, SSE, snapshots and rules. Coiffeur's slate and Differenzler's table keep their own result content.

Out: hand replay and What if? (US-272), stats pages (US-276), the Hive and Café looks (23.6).

## 3. Design

### 3.1 Round result (`RoundResult.svelte`)

- `RoundView` (game.svelte.ts) gains: `sealed` (contract made, not Coiffeur), and `score` for the variants with a target: `{ target, before: [ns, ew], after: [ns, ew] }`. `after` is the match score in the snapshot, which already includes the round (checked against `tests/contract/round_over_with_announcements.json`: East–West 302 = awarded 302). `before` is `after − awarded`, never below 0. Coiffeur and Differenzler have no bars.
- Points count up with a `Tween` from 0 to the awarded points (900 ms at Full, instant otherwise).
- Score bars: two thin bars, each a `--progress` of `score / target`, animated from `before` to `after` with the same easing. Shown only when `score` exists.
- The breakdown is always drawn (the `<p class="breakdown">`), the disclosure button and its hidden duplicate are removed.
- Actions: Deal next round (primary, when `next`), Review round (secondary, when `review`). No Results button here.

### 3.2 Results in the menu (`TableHeader.svelte`)

- A "Results" entry appears in the table menu when the match has ended and its end can be reopened (`game.canReopenMatchEnd`, true when a match end has been shown). It calls `game.reopenMatchEnd()`.

### 3.3 Match end (`MatchEnd.svelte`)

- Primary: Rematch (label "Rematch" when idle; "Accept rematch" and the waiting texts are unchanged).
- Secondary row: Back to Play (`/`, dismisses) and, for a solo table, nothing else.
- The account offer is a dismissible row (unchanged).
- "More" is a disclosure button (`aria-expanded`) that shows a list: View table, New game (the game library `/games` for a solo table, `/online/private` otherwise), Download game file (keeps `data-debug-file`), Feedback (opens the "Was this game fun?" question inline), Report a problem.
- The automatic "Was this game fun?" question keeps its cooldown and shows inline as before; Feedback in the menu opens it on demand.
- Confetti: `openMatchEnd` bursts only when `model.iWon` and `settings.effects === "full"`. The first-game/first-win sticker and its sound are unchanged.

### 3.4 Constraints

- No inline style or script; `style:` directives only for the bars.
- Every new text through `t()` with French and Dutch and the other languages of the existing dictionaries: "Back to Play", "More", "Feedback" are added to all eight dictionaries (`fr`, `nl`, `ar`, `bg`, `de`, `el`, `hy`, `it`).
- Layouts: the result stays within the device matrix; long names and large text are covered by the existing extremes checks.
- The style budget (`build/bundle-budget.json`) may need a raise, with the reason in the pull request.

## 4. Verification

- Vitest: the round-result score model (`before`/`after`/clamping, no bars for Coiffeur/Differenzler), the seal rule, the match-end confetti rule, the rematch label, and the table component tests (Review stays the only secondary action; Results is in the menu).
- `npm run check`, `npm run lint`, `npm test` (which builds the frontend and runs the bundle budget).
- e2e (`key-screens`, `extremes`, `accessibility`, `screenshots`): updated for the overflow menu; screenshots of the round result and match end need regenerating in the Docker image before merge (not run here).
