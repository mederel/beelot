# Mute on the table (US-298) implementation plan

Spec: `docs/superpowers/specs/2026-12-27-table-mute-design.md`.

1. Add the mute item to the table menu in `src/table/TableHeader.svelte`, calling `setMusic(!settings.music)`, with `aria-pressed` and an icon.
2. Add "Mute music" to the French, Dutch and German translation files.
3. Add a settings store test that the button's value and the Settings switch are one stored value.
4. Run `npm run check`, `npm run lint` and `npm test` in `crates/beelot-server/web/`.
5. Open the pull request with `Closes #796` on its own line, assign mederel and turn on auto-merge.
