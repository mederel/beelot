# Me: account, settings and privacy (US-277, #722)

**Story:** [#722](https://github.com/mederel/beelot/issues/722), Phase 23.5, story 23.5.2. Part of the
[complete-experience remake](2026-12-19-complete-experience-remake-design.md), section 5.6.

## Starting point

Most of Me already exists on `/settings` (`web/src/pages/Settings.svelte`): the optional passkey account, display
name, avatar, language, Day/Night choice, theme, effects, pace, text size, card suits, sound, music, volume,
vibration, reactions, confirm-play, bot comments, notifications, leaderboard visibility, and "Your data" (export and
delete). `/privacy` is the policy page (`web/src/pages/Privacy.svelte`).

Missing against the story's acceptance criteria:

1. Themes are one flat grid. They must sit under the three families (Club, Hive, Café) of the design.
2. The Appearance note is a hard-coded `theme !== "comic"` test, not a rule the code can reuse or test.
3. There is no About block: no version, no Help link, no "Report a problem".
4. The privacy page has no effective date, and does not say when a language is shown in English because it is not
   reviewed yet. It has no link to the export and delete controls.
5. The Me helpers have no tests: storage keys, unlocks, guest state, the export file name and the delete confirmation.

## Decisions

- **Theme families** live in a new pure module `web/src/lib/models/me.ts`. Club: `comic`, `classic-green`. Hive:
  `midnight`, `ruby`, `gilded`. Café: `sunset`, `forest`. Every stored key stays as it is (no migration). A test
  checks that the families list each of `ALL_THEMES` exactly once.
- **Day/Night availability** is `DAY_NIGHT_THEMES` in the same module, which holds `comic` only until US-278 to
  US-280 add the others (PR #745 changes this list). The Appearance note shows when the selected theme is not in
  that list. The note text is the existing "The Day version of this theme arrives later."
- **About** on Me shows the running version (`/api/version`, via `versionView`), the Help link to Learn (`/tutorial`)
  and the existing `ReportLink`. No new route is added.
- **Privacy page** shows "Effective date: {version}" (the policy's `version` is its date) and a note when the page's
  language has no reviewed text yet (only `en`, `fr` and `nl` are reviewed today), plus a link to "Your data" on
  Me. The text falls back to English as before.
- **Helpers tested**: `attachmentName` (export file name from `Content-Disposition`), `canConfirmDelete` (the word
  check, case-insensitive, trimmed, as the page does), `unlockedThemes` for guests (no ledger, so only remembered
  unlocks) and the Me storage keys (`beelot.*`, unchanged).

## Not in this story

- Day and Night colours of the themes (US-278 to US-280).
- Any new storage key, any server change, any change to the export or delete API.

## Verification

- `npm run check`, `npm run lint`, `npm test` in `web/`.
- New texts go through `t()` with French and Dutch entries.
- Layout of Me and Privacy is checked by the existing device matrix and layout tests; the bundle budget is not raised.
