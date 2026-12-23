# US-280 plan: Café Dusk and Grove, with Fraunces

1. Set the `sunset` and `forest` felt, ring, card back and accent to the Café values
   in `tokens.css`, and add the Café Night and Day chrome blocks.
2. Add the Café expression to `materials.css` (burgundy lacquer, 8px corners,
   150ms fade and deal timing).
3. Add `--font-heading`, used by headings, with Fraunces only for Café.
4. Self-host Fraunces with a `cafe-font.css` (Latin and Latin-ext) and a
   `loadCafeFont` dynamic import called from `applySettings`.
5. Tests: key-by-scheme matrix, WCAG AA contrast, radii and timing, font gate.
6. Run `npm run check`, `npm run lint`, `npm test` (the bundle budget) and `cargo fmt`.
7. Commit the spec, plan and changes (signed), push, open the PR with `Closes #725`
   on its own line, and turn on auto-merge.
