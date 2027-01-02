# US-309: the desktop shell shows the same text, layout and motion in every language

Issue #837 (phase 26). Design of the check that runs inside the desktop shell (`apps/shell/`, PR #862).

## What the check does

`apps/shell/tests/home-languages.mjs` starts the built shell through tauri-driver (WebDriver) and opens the home screen in each of the ten languages of the app (fr, nl, en, de, it, bg, hy, el, hr, ar). For each language it checks:

- the page's language and direction (`ar` is right to left, the others left to right);
- no sideways scroll;
- no label wider than its box, and nothing off the screen (visually hidden labels are skipped);
- the frame rate over two seconds, reported as a number.

It exits with 1 when a language fails a layout check.

## What it does not cover

- The Vitest unit tests of the dictionaries and the motion code run in Node in CI, not inside the shell. Running them inside the shell's web view is a later step.
- The frame rate depends on the machine. On a container without a GPU (software rendering under Xvfb) it reads about 13 to 15 frames per second. It is a number to compare on one machine, not a device measurement.
- Android: no shell exists for Android yet; the smoothness judgement and the frame rates on a real phone are E's checks.

## Checks

- The script runs here against the built shell under Xvfb: all ten languages pass, with no sideways scroll and no clipped label.
