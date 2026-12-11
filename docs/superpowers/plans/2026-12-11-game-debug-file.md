# Plan: download all the details of a game in one file for offline debugging (US-262)

Design: `docs/superpowers/specs/2026-12-11-game-debug-file-design.md`. Issue #628.

## Pull request 1 (`Part of #628`): the backend and the replay command

1. `beelot-table/src/debug_file.rs`: `DebugFile` (`format`, `table`, `seats`, `origin`, `entries`, `summary`), its
   `FORMAT` constant, `DebugFile::of(&Table, viewer)` that redacts accounts and other humans' names, and `summary` derived
   from the entries. Unit tests first: redaction, round trip through `serde_json`, replay gives the same scores.
2. Reading the log: `TableHandle::ask`, which runs on the table's task, already does it; no new command.
3. `routes/tables.rs`: `GET /api/tables/{id}/debug-file` (bearer authorisation, attachment headers; the general rate limit applies);
   the file name helper.
4. `tests/debug_file.rs` (Testcontainers): the cases of the design's "Tests".
5. `beelot-arena`: the `replay` binary (`replay <file> [--until <version>] [--check]`) and `replay.rs`; tests for `--check`.
6. `pages/docs/debug-file.html`, a link from `pages/docs/develop.html`.
7. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`.

## Pull request 2 (`Closes #628`): the frontend

1. `src/lib/api/client.ts`: `downloadDebugFile(tableId)` (fetch with the bearer token, `Blob`, temporary link) and its
   Vitest tests; type of the response in `types.ts`.
2. The menu entry in `TableHeader.svelte` and the button in `MatchEnd.svelte`; the failure toast.
3. The texts through `t()`, with French and Dutch (`fr.ts`, `nl.ts`).
4. Key screens in `e2e/key-screens.spec.ts`, a long text in `e2e/extremes.spec.ts`, the download test in Playwright.
5. `npm ci && npm run check && npm run lint && npm test && npm run build`; commit the rebuilt `static/`.

## Before the first pull request

- Edit issue #628: drop "or an administrator" and "a finished game of the history" (see the design), and say that the
  file is the table's origin and events, with a derived summary.
- `git fetch origin main:main` and base the branch on it; GPG-signed commits; title `feat: …`; `Part of #628` in
  the first pull request's description, `Closes #628` on a line of its own in the last; turn on auto-merge.
