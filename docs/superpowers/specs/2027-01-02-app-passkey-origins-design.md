# Passkey sign-in in the apps: the server's origins (US-310 to US-312)

Date: 2027-01-02. Issues: #838 (Android), #839 (Apple), #840 (Windows). Decision: ADR-013.

## What changes on the server

A passkey call carries the origin of the client that made it. The website sends `https://beelot.fr`. The Android app
sends `android:apk-key-hash:<base64url SHA-256 of its signing certificate>`, one per signing key. The server accepts
both, and nothing else new.

- The origins of the Android app are derived from `BEELOT_ANDROID_CERT_SHA256`, which already lists the three Play
  Console signing keys (the upload key is not one of them). No new configuration variable.
- Each is added to the WebAuthn builder with `append_allowed_origin`. webauthn-rs compares an opaque origin such as
  `android:…` by exact match only, so no subdomain or port rule applies to it.
- The relying party stays the host of `BEELOT_PUBLIC_URL`. The web origin, the rate limits, the counter check, the
  sessions and the cookie and CSRF rules do not change.

## Not in this change

- Apple: the `apple-app-site-association` file (US-311). Its own PR, because it needs the Apple team id and the bundle
  identifier, which E provides.
- Windows (US-312): no server change expected beyond the web origin; checked on a real machine.
- Device linking and the app hand-off (US-313 to US-315): thread "Add browser sign-in to apps".

## Checks

- Unit tests: an all-zero fingerprint gives the known apk-key-hash; a malformed fingerprint is refused.
- The web passkey tests stay as they are and must still pass.
