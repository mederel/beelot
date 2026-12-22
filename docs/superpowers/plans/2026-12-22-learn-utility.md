# Learn utility (US-275) implementation plan

> Executed natively (superpowers:executing-plans); the user asked for no interruption before the pull request.

**Spec:** docs/superpowers/specs/2026-12-22-learn-utility-design.md
**Constraints:** every text through `t()` in all dictionaries; no inline style; size and Lighthouse budgets not raised without reason.
**Review focus:** a live table replaced by the offline page; unknown `?game=` slug; a search in another language; the help
link leaving a live game; Docs link offline.

All paths under `crates/beelot-server/web/`.

- [ ] Task 1: `src/lib/features/learn/rules-content.ts` — `rulesOf(variant): { orders: {label, ranks}[]; sections: {title, texts}[] }`,
  `searchRules(q, t): VariantEntry[]`. Test `tests/models/rules-content.test.ts` (eleven variants, 36-card orders, search).
- [ ] Task 2: `VariantRules.svelte`, `LearnTabs.svelte`, `pages/Rules.svelte`, route `/rules` as view `rules` with
  `params.variant`. Test `tests/components/rules-page.test.ts`; update route and app tests.
- [ ] Task 3: `HelpSheet` with `variant` and `rule` from `openHelp`; passed by `TableView` and `TableSetup`. Test `help-sheet.test.ts`.
- [ ] Task 4: offline: `WayOut.svelte` (Play, Learn, Docs, Retry), `OfflinePage.svelte`, disabled lesson buttons, banner text.
  Test `tests/components/offline.test.ts`; `service-worker.test.ts` pins the Learn and Rules chunks.
- [ ] Task 5: translations, e2e (`e2e/learn.spec.ts`, layout checks), checks, pull request with `Closes #720`.
