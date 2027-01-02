# Design: installed apps keep working against a newer server (US-317, US-318)

Issues: #845 (US-317), #846 (US-318). Decisions: ADR-012 (versions and support window), ADR-014 (beelot.fr only).
Both are Proposed until E accepts them.

## Scope of this pull request

The server side only:

- `X-Beelot-App-Version: major.minor.patch` on every API request from an app. The web client sends nothing and is never refused.
- `BEELOT_APP_MIN_VERSION`: an app below it gets `426` with `{"error":"app_update_required","minVersion":"…"}`; a malformed version gets `400`.
- `/api/version` is always answered and reports `minAppVersion` (null when unset).
- The configuration page lists the variable.

Not in this pull request, and owned by the app threads: the update screen in each app, the header in the Rust side of the apps
(the desktop shell, `apps/shell/`, from PR #862), the build-time server address and its CI check (US-318 tasks 1 and 2).

## Behaviour

| Request | Result |
|---|---|
| no header (web client) | served |
| header at or above the minimum | served |
| header below the minimum | 426, `no-store` |
| header not `x.y.z` digits | 400 |
| `/api/version` with any header | served |
| minimum unset | served |

## Tests

- Unit: version parsing and ordering; `app_version.rs`.
- Integration: `tests/app_version.rs` covers each row of the table above.
- Config: the variable is parsed, and an invalid value is refused at start.
- `tests/skeleton.rs`: `/api/version` has `minAppVersion`.
