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

- The first version of the apps connects to `https://beelot.fr` only. The
  address is set at build time in each app's configuration, not by the player.
- Self-hosted servers and any other address are out of the first version.
- A CI check refuses an app build whose address is not `https://beelot.fr`.
- The server accepts the app origins listed for beelot.fr only, and serves
  `assetlinks.json` and the Apple association file for them (ADR-013).

## Consequences

- One server serves every app, the web client and the store builds, and the
  origin list stays short.
- A self-hosted server (the packages in `packaging/`) does not work with the
  apps. The web client still works on any host.
- A change of address later is a new decision and may need a new app identifier.

## Revisit when

Players ask for a self-hosted server with their own accounts, or a second
official server is needed.
