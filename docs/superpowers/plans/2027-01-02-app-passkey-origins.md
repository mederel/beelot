# Passkey origins for the apps: plan

1. `auth/relying_party.rs`: `android_origin(fingerprint)` turns a colon-separated SHA-256 fingerprint into its
   `android:apk-key-hash:` URL. Test with a known value and with bad input.
2. `auth/passkeys.rs`: `Passkeys::new` takes the Android fingerprints and appends one origin per fingerprint to the
   WebAuthn builder.
3. `app.rs`: pass `config.android_cert_sha256` to `Passkeys::new`.
4. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace --locked`.
5. Open the PR as `feat:` with `Part of #838`; the Apple file (#839) and the Android app call come in later PRs.
