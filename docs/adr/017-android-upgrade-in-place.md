# ADR-017: Android: the new app replaces the current one in place

- Status: Accepted (2027-01-02), E agreed to the plan; guest progress is not carried over and the app says so. Nothing is uploaded to Google Play until E makes the upload.
- Date: 2027-01-02
- Decision makers: E (Play Console, signing keys, the guest-progress choice); product and engineering

## Context

The Android app in Google Play (`fr.beelot.app`, from `android/`) is a Trusted Web Activity that opens beelot.fr. Players have it
installed. The new app (ADR-010, Tauri 2) is an Android package built from the same screens and engine. Google Play only replaces an
installed app with an update that has the same application id and is signed with the same key. Otherwise the new app is a second app
and the players lose their install.

Two things change with the new app and need a decision:

- The signing. Play App Signing holds the app signing key; the upload key (26:43:2A…07:75 in the project notes) is what the bundle is
  signed with. Both must stay the ones Play already uses, so the update is accepted.
- Browser storage. The TWA keeps a guest's progress in Chrome's storage for beelot.fr. The Tauri app has its own web view storage,
  so guest progress held in the browser is not carried over. This is not covered by the update.

## Decision

1. **Same application id and keys.** The new app keeps `fr.beelot.app` and the same signing. The Play App Signing fingerprints listed
   in the project notes (the three in `BEELOT_ANDROID_CERT_SHA256`) stay valid, so `/.well-known/assetlinks.json` does not change.
2. **Version code above the last Play build.** `versionCode` comes from the release tag, as `android-version.sh` does, and must be
   higher than every build already on Play. A build with a lower code is refused by Play.
3. **Guest progress (E's choice, open).** Options:
   - a. **Explain the loss in the app.** On first launch the app says that guest progress from the browser is not kept, and offers to
     sign in. Simple; no data moved.
   - b. **Move the data.** A one-time bridge from the TWA's storage to the app. Not possible with the sandbox as it is; would need
     a browser-side export, which does not exist. Not recommended.
   - Recommendation: a.
4. **Upgrade test.** On an emulator with Google Play, install the current Play build, then update it with the new bundle through the
   internal testing track (or a signed APK with the same key). A side-loaded APK signed with the upload key cannot replace a build
   Play signed with its app signing key, so the test runs through Play, not adb. E uploads and checks the result.
5. **Track.** The new build goes to Internal testing first. Promotion to production stays a manual step in Play Console.

## Consequences

- Until E accepts this, the release job keeps uploading only what it uploads today (the TWA bundle, if its variables are set).
- The upgrade test needs the emulator job and a Play-enabled image, which CI does not have yet; the emulator test is run by E or in a
  separate job (ADR-010 names the emulator job as the place).
- Players who never sign in lose nothing that the server holds; only browser-only guest progress is at stake.

## Revisit when

Google changes the update rules for a Trusted Web Activity to Tauri handover, or the emulator test cannot run through Play.
