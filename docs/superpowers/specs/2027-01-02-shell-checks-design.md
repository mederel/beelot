# US-309: the desktop shell shows the same text, layout, motion and sound in every language

Issue #837 (phase 26). Part of the story; the rest is listed on the issue (Windows and macOS, and E's real-phone check).

## What the check does

`apps/shell/tests/shell-checks.mjs` starts the built desktop shell (`apps/shell/`) through tauri-driver (WebDriver) and, in each of the ten app languages (fr, nl, en, de, it, bg, hy, el, hr, ar), goes through the five main screens of the bottom navigation. On each screen it checks:

- the page's language and direction (Arabic is right to left, the others left to right);
- no sideways scroll, no label wider than its box, nothing off the screen (visually hidden labels are skipped);
- the animations run at real speed: over two seconds their clock advances within 10% of the wall clock;
- the frame rate, reported as a number.

Once per run, the audio context's clock is compared with the wall clock. A suspended context (some headless machines give one) is reported and not failed.

The script exits with 1 when a layout or animation check fails.

## What it does not cover

- The Vitest i18n and motion tests run in Node in CI. They are not run inside the shell's web view; the check above covers what the story asks for on the screens, not every unit.
- The frame rate depends on the machine. On a container without a GPU it is software rendering under Xvfb. It is a number to compare on one machine, not a device measurement.
- Windows and macOS: the same script runs there once the desktop builds of PR #868 are on main, on GitHub Actions runners.
- Android: no shell exists for Android yet. Smoothness and frame rates on a real phone are E's check.

## Checks

- Run here against the built shell under Xvfb (WebKitGTK 4.1): 50 of 50 screen-language pairs pass, and the audio context was suspended here.
