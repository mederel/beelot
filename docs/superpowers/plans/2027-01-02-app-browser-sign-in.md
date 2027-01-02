# App browser sign-in, server side: implementation plan

Spec: `docs/superpowers/specs/2027-01-02-app-browser-sign-in-design.md`.

## Steps

1. [done in this PR] Bearer sessions: `sessions::bearer` reads `Authorization: Bearer`; `MaybeSession` takes it before the
   cookie. CSRF keeps reading the cookie only (`sessions::token`).
2. Loopback hand-off rules as pure functions with tests (`auth/native.rs`): loopback redirect check, PKCE S256 check,
   one-time code store (`Handoffs`, in memory, 60 seconds). Lands with its routes, so the build has no dead code.
3. Routes: `GET /api/app/authorize` (validates the redirect and challenge, sets a short cookie naming the request, then
   sends the browser to the sign-in page); the passkey `sign_in` answer, when that cookie is present, returns the loopback
   redirect with the code instead of 204 (a change to `routes/passkeys.rs`, agreed with the passkey thread first);
   `POST /api/app/token` (code + verifier + redirect to a bearer token); `DELETE /api/app/session` (ends the bearer session).
4. Database tests (MariaDB via Testcontainers): a bearer request is a session, an expired bearer session is ended and
   recorded once, sign-out ends the session, a redeemed code cannot be redeemed twice.
5. Device link (US-314): `device_link` table migration, `POST /api/link` (new device, no session, returns the code),
   `POST /api/link/{code}/approve` (signed-in device plus passkey assertion), `GET /api/link/{code}` (new device polls;
   answers once the link is approved, with a bearer token, then the code is gone).
6. Docs: `pages/docs/configuration.html` gets no new variables; `pages/docs/` gets a page for the app sign-in routes once
   they exist.

## Checks

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (MariaDB running).
- No real-device check is claimed here: Linux browser, Android and Apple keychains and device linking are E's to try.
