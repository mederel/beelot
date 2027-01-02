# ADR-012: Installed apps and the server: the version header and the support window

- Status: Proposed (2027-01-02), for E to accept or change
- Date: 2027-01-02
- Decision makers: Product and engineering

## Context

The apps (ADR-009, ADR-010) keep their installed code when the server changes.
A server change can then break an app that was installed a month earlier, and
nothing tells the player why. The web client is always the current one, so it
needs no rule. The apps need one.

## Decision

- Every API request from an app carries its version in the header
  `X-Beelot-App-Version`, as `major.minor.patch` (for example `1.4.0`). The web
  client sends no header and is not checked.
- The server has a minimum version, `BEELOT_APP_MIN_VERSION` (unset: every app
  is served). An app below it gets `426 Upgrade Required` with
  `{"error":"app_update_required","minVersion":"…"}` and must not load tables; it
  shows its update screen. A malformed version gets `400` with
  `{"error":"bad_app_version"}`.
- `/api/version` is always answered and reports `minAppVersion`, so an old app can
  read the minimum.
- The API is not renumbered. A change that an old app cannot use raises the
  minimum version in the same release; a change an old app can still use ships
  without one.
- **Support window:** an app is supported for the current minor release and the one
  before it. When a release raises the minimum, the release page says which
  version it is and until when older apps keep working. Until the first store
  release (US-320), `BEELOT_APP_MIN_VERSION` stays unset, so no app is refused, test builds below
  `1.0.0` included. The first real minimum is set with that release.
- Automatic updates are out of scope: the stores and the desktop release pages
  deliver new versions.

## Consequences

- Each app must send the header on every request, including from its Rust side
  (ADR-013 keeps requests there).
- A refused app shows the update screen; it never shows a half-working table.
- The server keeps the rule only while it knows the minimum. The operator sets
  `BEELOT_APP_MIN_VERSION` in `/etc/beelot/beelot.env`.

## Revisit when

A change needs a different API for old and new apps at once, or the support
window of two minor releases is too short for the stores' review times.
