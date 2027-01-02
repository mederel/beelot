# US-309 shell checks: implementation plan

Spec: `docs/superpowers/specs/2027-01-02-shell-checks-design.md`.

1. `apps/shell/tests/home-languages.mjs`: WebDriver script for the home screen in ten languages (done).
2. Run it under Xvfb on Linux against `apps/shell/target/debug/beelot-shell` (done: all pass).
3. Open the PR with `Closes #837`, auto-merge on.
4. Later: run the Vitest i18n and motion tests inside the shell's web view; add the Windows and macOS runs with the build workflow; Android on a real phone is E's check.
