# ADR-014: The apps connect to beelot.fr only in the first version

- Status: Proposed (2027-01-02), for E to accept or change
- Date: 2027-01-02
- Decision makers: Product and engineering

## Context

Passkeys are bound to an origin (ADR-013). An app's passkey is valid for the
server it was created on, and the server lists the origins it accepts
(`auth/relying_party.rs`). Letting each player point an app at another server
would make the origin list open-ended, and a player could be sent to a server
that copies their passkey sign-ins.

## Decision

- The first version of the apps connects to one server, beelot.fr. The address
  is given to the build in CI, as `VITE_BEELOT_API_BASE` (`https://beelot.fr`,
  set in the app workflows), and is not written in the code. The player cannot
  set it.
- The web build of an app (`vite build --mode app`) and the desktop shell's Rust
  build (`apps/shell/build.rs`) read that one value. Each refuses a build that has
  no address, or one that is not an https origin (scheme, host, optional port; no
  path, query or user name). Nothing falls back to beelot.fr.
- The passkey's host and origin come from the same value, so one build talks to
  one server and its passkeys belong to that server (ADR-013).
- Self-hosted servers and any other address are out of the first version.
- The server accepts the app origins of beelot.fr only, and serves
  `assetlinks.json` and the Apple association file for them (ADR-013).

## Consequences

- One server serves every app, the web client and the store builds, and the
  origin list stays short.
- A self-hosted server (the packages in `packaging/`) does not work with the
  apps, unless its own app build is made with its address. The web client still
  works on any host.
- The Content-Security-Policy of the app is the shell's (`csp: null` in
  `apps/shell/tauri.conf.json`): it names no address. The server's policy covers
  only the pages it serves.
- A change of address later is a new decision and may need a new app identifier.

## Revisit when

Players ask for a self-hosted server with their own accounts, or a second
official server is needed.
