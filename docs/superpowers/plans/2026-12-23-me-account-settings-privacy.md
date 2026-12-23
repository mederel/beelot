# Me: account, settings and privacy: implementation plan (US-277, #722)

Spec: [2026-12-23-me-account-settings-privacy-design.md](../specs/2026-12-23-me-account-settings-privacy-design.md)

1. **Model** `web/src/lib/models/me.ts`: `THEME_FAMILIES`, `DAY_NIGHT_THEMES`, `hasDayNight`, `attachmentName`,
   `canConfirmDelete`, `isReviewedLanguage` (en, fr, nl).
2. **Tests** `web/tests/models/me.test.ts`: families cover `ALL_THEMES` once; Day/Night rule; export file name
   with and without `Content-Disposition`; delete confirmation; guest unlocks; storage keys unchanged.
3. **Settings** (`web/src/pages/Settings.svelte`): theme grid grouped under the family headings; Appearance note from
   `hasDayNight`; use `attachmentName` and `canConfirmDelete`; About block (version, Help, ReportLink).
4. **Privacy** (`web/src/pages/Privacy.svelte`): effective date, reviewed-language note, link to Me's "Your data".
5. **Translations**: new keys in `fr.ts` and `nl.ts`, at the end of the Me and Privacy sections.
6. **Checks**: `npm run check`, `npm run lint`, `npm test`. Then commit (signed), push, open the pull request with
   `Closes #722`.
