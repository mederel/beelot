# Open the tutorial and the rules from the table (US-251): plan

1. `tests/components/help-sheet.test.ts`, failing: the link's target, its three labels, no link on a tutorial table.
2. `openHelp` takes `tutorial`; `HelpSheet` renders the link and the note; `TableView` passes `"tab"` or `"none"`; `Button`
   accepts `target` and `rel`.
3. Four texts in `fr nl de it bg hy el ar`.
4. The layout check in `e2e/key-screens.spec.ts` (runs in CI: Playwright is not run locally).
5. `npm run check && npm run lint && npm test && npm run build`; commit the rebuilt `static/`.
6. Pull request `feat: open the tutorial from the table without leaving the game (US-251)` with `Closes #579`, auto-merge on.
