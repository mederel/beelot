# Windows passkey bridge: plan

1. `apps/shell/src/passkey.rs`: options parsing (sign-up and sign-in), client data, answers in the server's JSON; the
   Windows calls to `webauthn.dll` in a `native` module, with an off-Windows stub.
2. `apps/shell/src/lib.rs`: the two Tauri commands on a blocking thread; the window handle on Windows only.
3. `apps/shell/Cargo.toml`: base64, serde_json, and windows-sys with the WebAuthn feature on Windows.
4. `.github/workflows/ci.yml`: the `shell-windows` job builds the web frontend and runs the shell's unit tests on a
   Windows runner; added to the `ci` gate.
5. Checks: the conversions' unit tests pass on Linux; the Windows code type-checks against the Windows target; the
   Windows runner's tests pass in CI.
