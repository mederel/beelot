# Open the tutorial and the rules from the table (US-251)

Issue #579. A new player who arrived by a shared link can learn without leaving the game.

## What exists

The table's menu already has "Help", which opens the help sheet (US-123): the hint, the rules reference and a
"Learn the basics" link to `/tutorial`. The sheet is an overlay: the table, its stream and the other players' game go on
behind it.

## What is missing, and what changes

| Criterion | Now | Change |
|---|---|---|
| The tutorial can be started or resumed from there | The link always says "Learn the basics" | It says "Start the 3-minute tutorial", "Resume the tutorial: n of 6 lessons done" or "Replay the tutorial", from the lessons stored by `lessonsDone` (read each time the sheet opens, since lessons are finished in another tab) |
| Opening it does not leave the table; the player can come back | The link navigates in the same tab: the table's view is torn down and its stream closed, so a seat at an online table misses its turns | From a table the link opens a new tab (`target="_blank" rel="noopener"`) and a line says so: "The tutorial opens in a new tab: your game goes on here." |
| Reachable by keyboard and on phones; a layout check covers the open panel | No check | `e2e/key-screens.spec.ts`: the help sheet opened from a table, on every size, with the four layout invariants, the link focused by keyboard and Escape closing the sheet over an intact table |

From the home page (`/rules`) and the setup sheet the link stays in the page, as before. A tutorial table shows no link
(it is the tutorial).

`openHelp({ tutorial: "here" | "tab" | "none" })` carries the choice (`stores/sheets.svelte.ts`); the table passes `"tab"`,
or `"none"` on a tutorial table. `Button` accepts `target` and `rel` for its link form.

## Out of scope

New tutorial content, a visible Help button in the header (the header has no room for it beside the score, the hint and the
account button, see `e2e/key-screens.spec.ts`): the menu entry stays the way in.

## Tests

- `tests/components/help-sheet.test.ts`: new tab and the line from a table, in place from home, no link on a tutorial
  table, and the start, resume and replay labels.
- The layout check above (runs in CI).
- Four texts in the eight languages (`coverage.test.ts` checks the dictionaries).
