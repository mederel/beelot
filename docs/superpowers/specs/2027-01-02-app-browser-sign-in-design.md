# Sign in to the installed apps through the browser and a linked device: design

- Stories: US-313 (system-browser sign-in on Linux), US-314 (add a device from a signed-in one), US-315 (session in the
  system keychain), US-316 (sign-up warning, app side only; the server has no recovery route, ADR-013)
- Decision: ADR-013. Passkeys where the system offers them; this design covers the two other routes and the token.

## Scope of this change (server side only)

The apps' own code (the Tauri shell, keychain calls, the sign-up text) waits for the app shell on main. This change
adds what the server needs so that the apps can use it:

1. **Bearer sessions.** A request with `Authorization: Bearer <token>` is a signed-in request. The token is the session
   token of the existing `session` table: same hash in the database, same idle (7 days) and absolute (30 days) limits,
   same expiry records. Signing out of the app ends the session on the server (`DELETE /api/app/session`).
   - A bearer token is never read from a cookie, and a cookie is never read as a bearer token.
   - CSRF rules keep keying on the cookie only. A browser does not send a bearer token by itself, so a bearer request
     needs no CSRF header, and a cookie session still needs one.
2. **Loopback hand-off (US-313).** The app opens the system browser at the sign-in page with a loopback redirect address
   (`http://127.0.0.1:<port>/callback` or `http://[::1]:<port>/callback`), an S256 PKCE challenge and a state value.
   After the passkey sign-in, the server gives the browser a one-time code (60 seconds, used once, bound to the challenge
   and redirect address) and sends it to the loopback address. The app exchanges the code and its verifier for a bearer
   token at `POST /api/app/token`. Codes live in memory, as passkey ceremonies do.
   - Only http with a port, host `127.0.0.1` or `[::1]`, path `/callback`, no query, fragment or user name.
   - Only S256. The verifier must be 43 to 128 unreserved characters.
3. **Device link (US-314).** A device with no passkey shows a code (8 characters, no look-alikes, 5 minutes, used once).
   A device that is signed in approves it. Approval needs a fresh passkey assertion from the approving device, so a
   stolen session alone cannot add a device. Link state lives in the database, in a `device_link` table.
   - A refused or expired code answers the same way, and records one failure event.
4. **Recovery.** None. No route sends a code by email, resets a passkey or lets support add a device (E, 2027-01-02).

## Not in this change

- The Linux app's loopback listener and keychain storage (US-313, US-315 app side).
- The sign-up warning in the apps (US-316 app side, reusing the web's French, Dutch and English text).
- Any change to `relying_party.rs`, `assetlinks.rs` or the Apple association file (the passkey thread, ADR-013 option 1).

## Checks before release

- The Linux route is reviewed against a threat-model note (US-313). Threats considered: a local program binding the
  loopback port first (the code is useless without the verifier, which only the app holds), code interception (one use,
  60 seconds, bound to the redirect address), and a stolen bearer token (idle and absolute limits, sign-out on the server).
- Real devices are E's: Linux with a real browser, Android and Apple keychains, a second device approving a link.

## App side: the desktop shell (`apps/shell`)

- `sign_in::sign_in_with_browser` (US-313 on Linux, Windows and macOS): a random PKCE verifier and state, a listener on
  `127.0.0.1` with a free port, the system browser opened at `/api/app/authorize`. The code comes back to the listener,
  is checked against the state, and is exchanged with the verifier at `/api/app/token` from the shell. The listener
  answers other requests with 404 and waits five minutes at most.
- The token is kept only in the system keychain (`keyring`: Secret Service here, Keychain and Credential Manager on
  the other desktops). `sign_out` ends the session on the server first; an unreachable server keeps the token.
- `has_session` tells the screens whether a session is kept; the screens' sign-in path and the sign-up warning (US-316)
  come in the next change, with one path for every system.
- Checks: the PKCE vector of RFC 7636, the authorize address, the state check, the request line (unit tests). Real
  sign-in on each system is E's to try.
