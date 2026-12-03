# Release cadence: fewer majors (US-226)

Issue: #551.

## Problem

Nine majors in 30 days, eight of them a single Renovate `feat(deps)!:` pull request released alone, for bumps that change
nothing for someone who runs or plays Beelot (CI images, actions, JDK, Gradle plugin, TypeScript). Only the event-sourced
tables (ADR-006) broke Beelot. The cause: `next-version.sh` makes any `!` commit a major, and `renovate.json` made every
dependency major `feat(deps)!:`, one pull request each.

## Design

The branching model stays trunk-based; `next-version.sh` is unchanged. What changes is what produces a `!`.

- **Definition** (`pages/docs/release.html`): a major is a break for operators or players (a required MariaDB version, a
  configuration or database migration step, an API or save-data break, a removed feature). A dependency major is not one.
- **Renovate** (`.github/renovate.json`), on a fortnightly window (cron `* 0-5 1,15 * *`, the 1st and 15th before 6am),
  merged by a person, never automerged:
  - *build and tooling majors* (everything that is a major and not a runtime dependency, including the frontend's npm
    packages, which the frontend rule groups for minors and patches): one pull request, `chore(deps): …`, a patch release;
  - *runtime majors* (`mariadb`, `openobserve/openobserve`, `node`): one pull request, `feat(deps)!: …`, a major release.
  - The `typescript` and runner-image exceptions stay. The frontend rule moves above the major rules so that the last
    matching rule gives majors the tooling group.
- **`pr-title`**: the check moves to `.github/scripts/check-pr-title.sh`, which also rejects a `!` title unless the pull
  request has the label `breaking`. The workflow also runs on `labeled` and `unlabeled`. The label is created in the
  repository.
- A hand-written breaking change waits for the next window unless urgent (documented).
- Rejected: a long-lived `next` branch (see the issue).

## Tests

- `.github/scripts/test-pr-title.sh` (run in the `lint` job): `!` with and without the label, and the Conventional Commit
  pattern.
- `renovate-config-validator --strict` in the `lint` job. It found an invalid `dependencyDashboard` (an object, a boolean is
  expected), fixed here.
- There is no test of `next-version.sh` in the repository; it is unchanged.

## Not done

The Renovate grouping itself can only be seen when Renovate runs on the repository; the first window after merging shows it.
