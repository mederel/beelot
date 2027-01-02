# Plan: keep a solo game in the desktop app across launches

Spec: `docs/superpowers/specs/2027-01-02-offline-app-saved-games-design.md`. Issue #834.

1. [done] `beelot-device`: `Store::saved`, `Store::resume`, `Store::forget`, test `a_table_saved_by_the_store_resumes_in_a_new_store`.
2. [done] `apps/shell`: save after create and each action under `app_data_dir()/games`, restore at startup, drop unreadable files.
3. [done] Manual check in the Linux window (deal, restart, Resume card, same cards).
4. [done] Rebase onto main after #867 (squash merge) and open PR #875.
5. [in progress] Hide the account offer on solo tables (`table/game.svelte.ts`) and the modes that need a server in the desktop app (`PlayHome.svelte`, `client.ts` `inDesktopApp`). The table bundle budget is 56 bytes over; needs a decision on the budget (E's call) or a smaller change.
6. [todo] Android: once the emulator job gives an APK, play one round with touch in portrait without network.
