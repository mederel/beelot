# ADR-010: Tauri 2 around the existing Svelte screens for every platform

- Status: Accepted (2027-01-02); E agreed in the project thread, with the open tests below
- Date: 2027-01-02
- Decision makers: Product and engineering

## Context

The apps must run on Windows, Linux, macOS, Android, iOS and tablets (ADR-009).
The interface is the Svelte 5 app from ADR-007, already tested in browsers.
Writing the screens again would duplicate that work in one or more other
languages.

Candidate options, from the native-apps decision note of 2026-12-19:

- **Tauri 2**: the Svelte screens in the system web view (WebView2 on Windows,
  WebKit on macOS and iOS, WebKitGTK on Linux, Android System WebView on Android),
  with Rust for the engine and the device-side code.
- **Flutter with a Rust bridge**: its own renderer, same look everywhere, but
  every screen, animation and translation is rewritten in Dart.
- **A Rust-only UI** (Slint, Dioxus, egui): a full rewrite and doubtful support
  for right-to-left and screen readers on the targets here.
- **Native per platform** (SwiftUI, Compose and desktop toolkits): the best feel,
  but two to four interfaces to keep in step.

## Decision

Tauri 2, with the current Svelte screens, and Rust for the engine and the
platform code. Accepted; the tests below are still open.

## Tests still open (revisit if any fails)

A throwaway shell must show the current screens on each target:

- text, animations and sound behave as in the browser, and Arabic and other
  right-to-left text lays out correctly;
- the table fits a phone screen and a tablet in both orientations;
- the passkey call works (see ADR-013);
- the Challenging bot finishes its turn within the time budget on a mid-range
  Android phone.

If a test fails on a target, that target gets a separate decision
rather than a different framework for all of them.

## Experiment results (2027-01-02)

Run in a throwaway shell on branch `claude/tauri-shell-experiment`
(`experiments/tauri-shell/`, not on main). The shell is Tauri 2 with
WebKitGTK 4.1 (2.52.6) on Ubuntu 24.04, showing the built Svelte screens from
`crates/beelot-server/static` under Xvfb.

- **Worked:** the home screen renders in WebKitGTK with fonts, the table
  illustration, the bottom tiles and the French text, at 1280x800.
- **Did not work:** the home screen calls `/api/daily`, `/api/lobby/activity`
  and other server routes. The shell has no server, so those calls fail. Solo
  play is server-backed today (no WebAssembly engine in the web client), so the
  offline solo path in ADR-009 needs a local adapter for these calls.
- **Not tested here:** Windows, macOS, iOS and Android rendering; right-to-left
  text; touch behaviour; animation smoothness; the bot time budget on a phone.
  No Android SDK or emulator was available in this container.
- **Android** could be tested in the project's GitHub Actions emulator job (used
  for the launch check of the current Android app), on a throwaway branch.

## Consequences

- Rendering depends on each system's web view. WebKitGTK on Linux is the
  weakest, so Linux is checked first and its minimum version is stated in the
  build.
- The screens remain web technology. Apple's review may reject an app that only
  wraps a website, so the iOS app must have native features of its own (local
  play, the system's sign-in sheet) and the review risk is accepted explicitly.
- Store, signing and update choices belong to a later ADR.

## Revisit when

A test above fails on a target that matters, or Apple rejects the app.
