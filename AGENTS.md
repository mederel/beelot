# Repository Guidelines

## Project status

This repository holds Beelot's Rust backend and its frontend
(`docs/adr/001-rust-platform.md`). The design is in
`docs/superpowers/specs/2026-10-23-rust-backend-design.md`. The Cargo workspace is in
`crates/`: `beelot-game` (rules and bots), `beelot-table` (the rules of a table, with no I/O: seats, lobby,
actions, bots' turns, undo and rematch), `beelot-arena` (the bot arena CLI) and
`beelot-server` (the axum server, which serves the frontend in its `static/`
folder). The frontend's sources are in `crates/beelot-server/web/` (Svelte 5, TypeScript, Tailwind CSS 4, Vite;
`docs/adr/007-svelte-frontend.md`) and its build writes `static/`, which is not committed (`docs/adr/008-build-the-frontend-in-ci.md`). `fixtures/` holds recorded deals
(see `fixtures/SOURCE`).

Build the frontend once (`npm ci && npm run build` in `crates/beelot-server/web/`), then run the server with
`docker compose up -d --wait && cargo run -p beelot-server`; `cargo test` reads the built `static/` too;
its configuration variables are listed in `pages/docs/configuration.html` (the site's configuration page).

## Build, test and format

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

The frontend (Node 22 or later), in `crates/beelot-server/web/`:

```sh
npm ci && npm run check && npm run lint && npm test && npm run build
```

CI (`.github/workflows/ci.yml`) runs the same commands, in jobs that run only when the change needs them, the Rust tests
under `cargo llvm-cov nextest` to report their coverage on the pull request; on `main` it then calls `release.yml`. The
required check is the `ci` job: a new job goes in its `needs`. The server's database tests start MariaDB with
Testcontainers: Docker must be running (or set `BEELOT_TEST_MARIADB_PORT`, see `pages/docs/develop.html`).

`crates/beelot-server/static/` is generated and ignored by git: never edit it. CI builds it once (the `frontend` job, the
artifact `static`) and the release publishes it as `beelot-static-<version>.tar.gz`, which the Arch and Gentoo packages
fetch. `npm test` builds it first. The content
security policy allows no inline script or style: no `style="…"` attribute or `{@html}` in components (use `style:`
directives). Every new text goes through `t()` with its French and Dutch in `src/lib/i18n/fr.ts` and `nl.ts`.

`Cargo.lock` is committed and the packages are built with `--locked`: whoever changes a `Cargo.toml` commits the lock with it. When
the `check` job's step "Check that Cargo.lock is up to date" fails, the lock's change is printed in its log between the
`LOCKDIFF` markers: strip the log's time prefixes and `git apply` it.

## Working conventions

- Keep changes focused on the requested task.
- User stories are GitHub issues, the source of truth: the title starts with the US number (`US-nnn — …`), with the labels
  `user-story` and `phase:N`. Open one with the "User story" issue form, taking the next free number.
  `docs/product-backlog.md` is a frozen snapshot of US-001 to US-210; do not edit it.
- The pull request description of a user story must contain `Closes #n` on a line of its own, `n` being the story's
  issue number (not the US number): GitHub closes the issue on merge only for a closing keyword in the description (the
  squash commit's message does not count). A story delivered in several pull requests puts `Closes #n` in the last one
  and `Part of #n` in the others. Check the issue number before opening the pull request, and add the line to the
  description if it is missing; after the merge, check that the issue is closed.
- Every user story (US-nnn) implementation has a spec file AND an implementation plan, both
  committed with it: the design in `docs/superpowers/specs/YYYY-MM-DD-<topic>-design.md` and the
  plan in `docs/superpowers/plans/YYYY-MM-DD-<topic>.md`. Write them before the code; a story
  without both is not ready to open as a pull request.
- Prefer clear, idiomatic code and small, reviewable commits.
- Every commit is GPG-signed: set `commit.gpgsign=true` (the signing key is `user.signingkey`, `31AF284B`) or commit with
  `-S`.
  Never turn signing off for a commit: no `-c commit.gpgsign=false`, no `--no-gpg-sign`. If a commit is refused, fix the
  signing and commit again, and tell the user; do not commit unsigned. Before pushing, check that every new commit shows as
  verified on GitHub (`gh api repos/<owner>/<repo>/commits/<sha> --jq .commit.verification.verified` is `true`). To sign commits already on a branch, rebase them with
  `git rebase --exec 'git commit --amend --no-edit -S' <base>` and force-push the branch.
- Do not modify generated files unless the task explicitly requires it.
- Pull request titles are Conventional Commits (`feat:`, `fix:`, `docs:`, `ci:`, ...):
  PRs are squash-merged, the title becomes the commit, a `feat:` commit makes the
  next release a minor one, and a `!` before the colon (`feat!:`) a major one. The `pr-title` workflow enforces it.
- Preserve existing user changes; avoid destructive Git operations.
- Turn on auto-merge when a pull request is opened (`gh pr merge <number> --auto --squash`), unless the task says not to.
  It merges only once the required checks pass; never use `--admin` or bypass the repository's rules. Keep watching the
  checks and fix a failure with a new commit.
- Before opening a pull request, refresh the local `main` from upstream
  (`git fetch origin main:main`, or `git switch main && git pull --ff-only`), and
  make sure the branch is based on that fresh `main`: the repository requires
  branches to be up to date and the history to be linear.

## Bug fixes

- A bug fix is a Conventional Commit with the `fix:` prefix, and its pull request title uses the same prefix,
  because the squash-merge makes the title the commit.
- Prefer one commit per bug fix. The commit holds the fix and its regression test together.
- Name the bug in the title in plain words, for example `fix: keep bids and played cards readable on phones`.
- The pull request description gives the behaviour seen, the expected behaviour and the device or viewport it was
  seen on. For a layout bug, add a before and after screenshot at 375×667, a common phone size.
- A bug fix needs no spec or plan (those are for user stories), but it needs a test that fails before the fix.
- For a layout bug, that test is its viewport added to the device matrix (`e2e/devices.ts`) or its screen added to the
  layout checks (`e2e/key-screens.spec.ts`, or `e2e/extremes.spec.ts` for a long text or a large number): see
  `pages/docs/layout-tests.html`.

## Before submitting changes

- Run the relevant formatter, tests, and build once they are available.
- Report commands that were run and any checks that could not be run.
- Document new setup steps or developer workflows in the README when it is a quick start, and in the matching page of `pages/docs/` otherwise.
