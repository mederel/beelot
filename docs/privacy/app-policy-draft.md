# Draft: "On your device" section for the installed apps

Status: DRAFT, not published. It is not in `privacy-policy.json`. E approves the wording before it goes live (ADR-018, US-129 rules). Written in English; the French and Dutch texts come after approval, as the other sections do.

Sections that depend on unmerged work are marked, and must be removed or confirmed before approval.

---

## On your device (installed apps)

The Beelot apps for computers, phones and tablets run the game on your device. Everything the web version says about your account, your matches and the server applies to the apps too. This section adds what the apps keep on the device itself.

**Kept on the device, and only there**

- **Your settings**: language, sound, music volume, vibration, text size, card faces, the theme and the colour scheme. They are kept in the app's own storage, under the same names as in the browser (for example `beelot.language`).
- **The game in progress, when you play offline**: the cards dealt, the calls, the cards played and the pseudonyms at the seats. It stays on your device until the game ends or you leave it. It is not sent to Beelot, is not recorded, is not rated and is not part of a tournament or the daily deal. *(Depends on US-304 and US-306.)*
- **Your session**: when you sign in to an account, the app keeps the session token in your system's keychain (Keychain on Apple systems, Credential Manager on Android and Windows, the Secret Service on Linux). It does not keep your passkey's private key: that stays in your device's own passkey store or your password manager. *(Depends on US-310 to US-315.)*

**Not done by the apps**

- The apps send no push notifications and hold no push token. A notice appears only while the app is open and in the background, on your device.
- The apps read no contacts, location, photos, microphone or camera.
- The apps use no advertising identifier and no third-party analytics.
- The apps send no crash reports. *(Remove this line if E chooses to add an opt-in crash report: ADR-018, open point.)*

**What leaves the device**

The apps talk only to beelot.fr, in the same way as the web version: your sign-in, your matches and the moves of a table you play online, as described above. A game played offline sends nothing.

**Removing it**

Uninstalling the app removes the settings, the unfinished offline game and the keychain entries that belong to the app. The account stays on the server until you delete it from Settings → Delete my account.

---

### Notes for the reviewer (not part of the policy)

- "Kept on the device": the list matches `crates/beelot-server/web/src/lib/storage.ts`. A test in that file already checks that every key is listed somewhere, so add any new key there and here.
- Removing a device's app data: the keychain entry and the app's storage are deleted by the operating system on uninstall. This is the platform's standard behaviour and should be confirmed on each device (US-323).
- The passkey's own deletion is in the device's settings, as the web policy already says.
