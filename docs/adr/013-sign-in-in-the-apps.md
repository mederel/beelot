# ADR-013: Sign in to the apps with passkeys, linked through the account

- Status: Accepted (2027-01-02); E agreed in the project thread, with the open points below
- Date: 2027-01-02
- Decision makers: Product and engineering

## Context

ADR-005 makes passkeys the only sign-in. Inside a browser this works. An
installed app adds three questions:

1. **Does the system offer passkeys to the app?** Android (Credential Manager)
   and Apple systems (the authorization and associated-domain APIs) do, with
   platform code. Windows offers them through WebAuthn. Linux has no standard
   passkey service yet, and WebKitGTK does not support WebAuthn in the version
   Tauri uses here, so a Linux app needs another route.
2. **Which origin does the passkey belong to?** Native Android sends its own
   origin (`android:apk-key-hash:...`), so the server must accept it next to
   `beelot.fr`. Apple needs an `apple-app-site-association` file on the server.
   `auth/relying_party.rs` currently accepts one origin.
3. **Can a passkey leave the device?** Yes, but only through a password manager
   and in encrypted form. The FIDO Alliance's Credential Exchange Format (CXF,
   status: proposed standard, March 2026) defines how a manager exports and imports
   passkeys. Managers sync passkeys between a user's own devices. A passkey is not
   a plain file that can be copied, and Beelot must not create or accept a file
   holding a private key.

## Native libraries (checked 2027-01-02)

- **Android:** `androidx.credentials` (Credential Manager). Stable 1.6.0 per the
  Android release notes; a 1.7 alpha exists, not used here. Needs a Digital Asset
  Links file for the app.
- **Apple (iOS and macOS):** AuthenticationServices, with
  `ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest`. Apple's "Supporting
  passkeys" page is the reference. Needs the associated-domains entitlement.
- **Windows:** the WebAuthn API (`webauthn.h`, `webauthn.dll`, Windows 10 1903 and
  later), with Windows Hello as the platform authenticator.
- **Linux:** no stable platform library. `libwebauthn` (Rust) and `credentialsd`
  (the "Credentials for Linux" D-Bus portal) are in development. Treat Linux as the
  fallback path in option 3.
- **Tauri plugins:** `tauri-plugin-webauthn` (Linux and Windows, last released May
  2025, no macOS or iOS), `tauri-plugin-macos-passkey` (macOS 15 and later), and
  `tauri-plugin-p256-signer` (Android and iOS). None covers all five systems, and
  none is from the Tauri project. A plugin would still need review before use.

Tried in the throwaway shell (`claude/tauri-shell-experiment`): none. The shell
has no passkey code yet. The Linux route (option 3) would need a system-browser
redirect back to the app; that has not been built.

## Options

1. **Passkey in each platform's own API**, with the origin list on the server.
   Used on Android, Apple, Windows. Needs platform code on each.
2. **Link a new device from a signed-in one.** On a device that has no passkey,
   the app shows a code or QR code; a signed-in device approves it with its own
   passkey. Works on Linux and in places with no passkey API.
3. **Sign in through the system browser** and receive the session back to the
   app through a custom address or a loopback port. Used as the fallback on Linux.
4. **An exported key file for the app.** Rejected: it gives the private key to
   whoever holds the file, and it lives outside the platform's protection.

## Decision

Option 1 where the system offers passkeys, option 2 to add a device to an
account, and option 3 as the fallback on Linux. Option 4 is not used.

- Tokens are kept in the system keychain, and requests to the server are made
  from the app's Rust side, not from browser cookies.
- The server accepts several origins, and serves `assetlinks.json` and the Apple
  association file. Each app's identifier is fixed at build time.
- Every route that links a device asks for a passkey from a device already
  signed in. Codes expire quickly and are used once.
- The privacy text (US-129) must say that sign-in keys stay on the device or in
  the user's password manager.

## Consequences

- The Linux fallback is the weakest path. It is checked against the threat
  model before release.
- Linking a device needs a signed-in device. A player who has only one device and
  loses it has no recovery route. Decided by E on 2027-01-02: no recovery
  method. Passkeys stay in sync through a passkey-capable password manager, and
  sign-up tells players so (as the web sign-up already does, ADR-005).
- Three paths to test per platform.

## Experiment results (2027-01-02)

- The shell runs on Linux with WebKitGTK 4.1. Whether WebKitGTK accepts a WebAuthn
  call from a Tauri page was not tested; the WebAuthn plugins listed above cover
  only part of the platforms.
- Sign-in through the system browser (option 3) was not built.

## Open (revisit if any fails)

- Whether the Linux fallback is enough for a public release.
