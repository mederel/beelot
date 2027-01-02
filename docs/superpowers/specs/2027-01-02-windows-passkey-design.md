# Passkey sign-in in the Windows app (US-312, #840)

Date: 2027-01-02. Decision: ADR-013 (option 1: the platform's own passkey API, here the Windows WebAuthn API).

## What it does

The desktop shell (`apps/shell`) gets two commands, `passkey_create` and `passkey_get`. Each takes the options the
server sent (the JSON webauthn-rs writes for the browser) and answers the JSON the server reads for a registration or an
assertion. The call goes to `webauthn.dll` with the shell's window handle, so Windows Hello or a security key shows its
prompt over the app.

- The relying party is `beelot.fr` and the origin `https://beelot.fr`, as on the web, so the server needs no change.
- The client data is built in the shell, with the server's challenge and that origin.
- The calls run on a blocking thread; a sign-up asks for a resident key and user verification, as the server does.
- Off Windows each command answers that passkeys are Windows-only, so the shell's other platforms are unaffected.

## Not in this change

- The web screens do not call these commands yet. Wiring the sign-up and sign-in screens to use them when they run in
  the shell is the next step.
- `excludeCredentials` is not passed to the API (sign-up starts a new account, so none is needed yet).
- Device linking (US-313 to US-315): the browser-sign-in thread.
- Checking Windows Hello on a real machine: E.

## Checks

- The conversions (options to requests, answers to JSON) are unit tested on every platform.
- The Windows calls are type-checked against the Windows target here, and their unit tests run on a Windows runner in CI
  (`shell-windows`).
