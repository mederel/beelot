# Plain-language coach texts (US-261): plan

1. Write the test `tests/i18n/coach-texts.test.ts`; it fails on the jargon (master, suit led).
2. Reword the English texts in `coach.ts` and rename their keys in the eight dictionaries; translate the three texts
   whose meaning changes (`ALSO_A_MASTER`, `CASH_MASTER_FIRST`, the `cut` goal) in each language.
3. `npm run check && npm run lint && npm test && npm run build`; commit the rebuilt `static/`.
4. Pull request `feat: speak plainly in the coach's texts (US-261)` with `Closes #619`, auto-merge on.
