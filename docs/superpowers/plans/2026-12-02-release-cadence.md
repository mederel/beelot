# Release cadence implementation plan (US-226)

Spec: `docs/superpowers/specs/2026-12-02-release-cadence-design.md`.

1. [x] Create the `breaking` label (`gh label create breaking`).
2. [x] `.github/scripts/check-pr-title.sh` and `test-pr-title.sh` (the test first: `!` without the label fails, with it passes).
3. [x] `.github/workflows/pr-title.yml` calls the script with the title and labels, and also runs on `labeled`/`unlabeled`.
4. [x] `.github/renovate.json`: move the frontend rule above the majors, add the two major groups with the fortnightly
   schedule, fix `dependencyDashboard`.
5. [x] `ci.yml` `lint` job: run `test-pr-title.sh` and `renovate-config-validator --strict`.
6. [x] `pages/docs/release.html`: the definition of a major, the windows, the label.
7. [x] Run the script test and the Renovate validator, open the pull request with auto-merge.
