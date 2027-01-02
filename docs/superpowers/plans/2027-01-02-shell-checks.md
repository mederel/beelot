# US-309 shell checks: implementation plan

Spec: `docs/superpowers/specs/2027-01-02-shell-checks-design.md`.

1. Home screen in ten languages (PR #869, merged).
2. Extend the script to the five main screens and add the animation clock and the audio clock (this PR).
3. Run it under Xvfb on Linux against `apps/shell/target/debug/beelot-shell` (done: all pass).
4. Later: the same script on Windows and macOS runners, once the desktop builds of PR #868 are on main.
5. Later: the Vitest i18n and motion tests inside the shell's web view, if they are wanted there.
6. E: smoothness and frame rates on a real Android phone.
