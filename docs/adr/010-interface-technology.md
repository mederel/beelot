# ADR-010: Tauri 2 around the existing Svelte screens for every platform

- Status: Proposed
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
platform code. This is a proposal: it stands only if the experiment below passes.

## Experiment before acceptance

A throwaway shell must show the current screens on each target:

- text, animations and sound behave as in the browser, and Arabic and other
  right-to-left text lays out correctly;
- the table fits a phone screen and a tablet in both orientations;
- the passkey call works (see ADR-013);
- the Challenging bot finishes its turn within the time budget on a mid-range
  Android phone.

If the experiment fails on a target, that target gets a separate decision
rather than a different framework for all of them.

## Consequences

- Rendering depends on each system's web view. WebKitGTK on Linux is the
  weakest, so Linux is checked first and its minimum version is stated in the
  build.
- The screens remain web technology. Apple's review may reject an app that only
  wraps a website, so the iOS app must have native features of its own (local
  play, the system's sign-in sheet) and the review risk is accepted explicitly.
- Store, signing and update choices belong to a later ADR.

## Revisit when

The experiment fails on a target that matters, or Apple rejects the app.
