# ADR-008: Build the frontend in CI instead of committing it

- Status: Proposed
- Date: 2026-12-13
- Decision makers: Product and engineering
- Amends: ADR-007 (decisions 3 and 4: the build output is no longer committed, and CI no longer checks that it matches)

## Context

ADR-007 committed `crates/beelot-server/static/`, the frontend's build output, so that the Debian, RPM, Arch, Gentoo and
container builds need no Node, and made CI fail when a rebuild differs from the committed files.

The check cannot be met by an update bot. The bundle holds the code of the frontend's dependencies (Svelte, Vite's runtime,
the libraries) and copies the font packages' files, and the service worker lists them, so almost every update of a frontend
package changes `static/`. Renovate edits `package.json` and the lock and never runs the build: each of its frontend pull
requests failed the `web` job until a person rebuilt and committed `static/` (December 2026: the grouped update and every
later one). Committed build output also fills every pull request's diff with minified code, and makes two pull requests that
touch the frontend conflict on files nobody wrote.

## Decision

1. **`static/` is not committed.** It is in `.gitignore`. `npm test` and `npm run build` write it; a clone needs one build before
   `cargo run` or `cargo test`.
2. **CI builds it once.** A `frontend` job runs `npm ci && npm run build` and uploads the artifact `static`; the jobs that
   serve or pack the frontend (the Rust tests, the browser tests, the screenshots, Lighthouse, the packages, the container,
   Arch, Gentoo, the release) download it. The check that the committed files match the build goes.
3. **The release publishes the built frontend** as `beelot-static-VERSION.tar.gz`, beside the tarball, the Debian packages
   and the RPMs. The Debian and RPM packages and the container image take it from the CI run, as before.
4. **The Arch and Gentoo packages fetch it as a second source.** They build from the tag's source tarball, which no longer
   holds `static/`, and still need no Node: the PKGBUILD and the ebuild list the release asset in `source` / `SRC_URI`
   (with its checksum and its Manifest entry) and install it from there.
5. **Lighthouse's baseline** (main's page, served beside the change's) is built from main's `web/` in the job instead of
   read from the committed files.

## Considered options

### Keep committing it and rebuild it on the update bot's pull requests

A workflow would push the rebuilt files to each `renovate/*` branch. It needs a token that can trigger CI, signed commits
(the repository requires GPG signatures), and it fights the bot's own rebases. Every other pull request would still carry
generated code.

### Build it in the Arch and Gentoo packages

No second source, but both would need Node, and Gentoo builds in a network sandbox. Rejected in ADR-007 and still true.

## Consequences

- A frontend dependency update is a plain pull request that CI can check and merge; no one rebuilds anything by hand.
- Pull requests no longer carry generated files; the `web` job no longer fails on a stale `static/`.
- A first clone needs Node 22 or later and one `npm run build` before the server or the Rust tests run.
- The Arch and Gentoo packages depend on a release asset: the release must publish it before an AUR or overlay update (the
  release workflow does, in the `publish` job, before the overlay job).
- The tag's source tarball alone no longer builds a complete server: anyone building from it builds the frontend first.
