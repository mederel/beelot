# ADR-016: Release the apps to the stores and as signed downloads

- Status: Accepted (2027-01-02), E agreed to the plan. This accepts the plan only: nothing is published to any store until the accounts exist and E makes each upload.
- Date: 2027-01-02
- Decision makers: E (store accounts, fees, certificates, final uploads); product and engineering

## Context

ADR-010 puts the Svelte screens in Tauri 2 on every platform, and ADR-009 makes the engine run on the device. Today the release
(`.github/workflows/release.yml`) publishes the server, the packages and the containers, and builds one Android bundle
(`android-release`) that uploads to a Google Play track when the repository variables are set. The Android app in Play is still the
Trusted Web Activity that opens beelot.fr (`android/`). The desktop apps do not exist on main yet: the shell is in US-307, which the
thread "Build offline solo play in app" owns (`apps/shell/`, then `.github/workflows/desktop.yml`).

Each store and each download has its own signing, review and account rules. Some steps cost money or need E's identity, and
those stay with E.

## Decision

1. **Targets and channels**
   - **Google Play:** the Android app, as an Android package built by Tauri, under the application id and signing key in ADR-017.
   - **Microsoft Store:** the Windows app as an MSIX package, plus a signed installer (`.msi` or `.exe`) on the GitHub release.
   - **macOS:** a signed and notarized `.dmg` on the GitHub release. Needs the Apple Developer Program (E pays the fee).
   - **Linux:** a Flatpak on the GitHub release, and the `.deb` and `.rpm` already built by the server release.
   - **Apple App Store (iOS and macOS):** **not built** while US-319 (ADR-015, the licence question) is open. iOS stays the installable
     web page until then.
2. **Who does what.** CI builds, signs with keys in secrets, tests and attaches the artifacts. E alone holds the store accounts, pays
   the Apple and Windows certificate costs, and makes the final upload or promotion in each console. No job publishes to a store
   unless E has set its credentials and asked for it; until then the job is skipped with a warning, as `android-release` already is.
3. **Updates for desktop downloads.** The Tauri updater checks a signed update manifest on the GitHub release. The updater key pair is
   generated once; the private key is a CI secret, the public key is built into the app. Store installs (Play, Microsoft Store)
   update through their own store, so the updater is disabled in those builds.
4. **Versioning.** Every target takes the version from the release tag, as the Android bundle does. The desktop and Android builds
   keep the same version number as the server release they ship with.
5. **Review checklist.** Each release has a checklist in `docs/` (store review notes, the test account, the privacy text of US-129,
   and the ADR-013 sign-in note). A release is not promoted in a store before its checklist is ticked.
6. **Build and test before publish.** Each desktop target is built in CI on its own runner (Windows, macOS, Linux). The Linux build is
   smoke-tested (the window opens, the home screen renders). The Android build is checked by the emulator job (ADR-010) before it
   goes to Play.

## Consequences

- The desktop release jobs wait for `apps/shell/` to land and for the three-OS workflow of US-307. They are written on top of it, not
  beside it.
- The Microsoft Store and macOS notarization need paid or identity-bound accounts. Until E has them, the release publishes the
  unsigned or self-signed artifacts only if E says so; otherwise the release skips them.
- The Apple route depends on US-319. If the licence question goes against a store build, the macOS download stays and only the
  App Store listing is dropped.
- Store review can reject an app that only wraps a website (ADR-010). Each store listing needs the native features the app has
  (offline solo play, the system's sign-in sheet).

## Revisit when

A store changes its packaging or signing rules, the updater key is lost, or a target fails its review twice.
