# ADR-018: What the installed apps keep on the device, and what the store forms say

- Status: Proposed (2027-01-02), for E to accept or change. The crash-report point is decided (no crash reports). The published policy (`crates/beelot-server/web/public/privacy-policy.json`) is unchanged until E approves the text in `docs/privacy/app-policy-draft.md`.
- Date: 2027-01-02
- Decision makers: E (approves the policy text and submits the store forms); product and engineering.

## Context

ADR-009 puts the game engine and the screens of the installed apps on the device. ADR-013 keeps sign-in keys on the device or in the user's password manager. The current policy (version 2026-12-25) was written for the web: it describes the server's data, the browser's two cookies and the keys of the browser's local storage. Installed apps add new places where data can sit: a local game in progress (US-303 to US-306), the system keychain that holds the session (US-315), and the app's own settings.

Store forms (Google Play's data safety form, Apple's privacy nutrition labels) ask what leaves the device. Those answers must match the policy.

## Facts from the code (checked 2027-01-02 on `main`, PR #858)

- **Browser storage.** `crates/beelot-server/web/src/lib/storage.ts` lists every key the web app writes. The apps' webview uses the same code, so the same keys exist there. No other file writes a `beelot.*` name (a test checks it).
- **Push notifications.** None. `crates/beelot-server/web/src/lib/notifications.ts` shows a notice from the open tab only, while the tab is hidden. No service worker, no push, no third-party service.
- **Crash reports.** None. Nothing in `crates/` or the web sources sends a crash report, and the word "crash" appears in no code file. The story US-322 asks the policy to name "opt-in crash reports": this is not in the code, so the policy does not name them (see Consequences).
- **Diagnostics.** The browser's traces (US-158) go to the server's own `/api/telemetry/spans` only when the operator turns them on; the server forwards them to the operator's collector. The policy already describes this in its "data" section.
- **Offline play (planned).** US-303 to US-306 keep an unfinished local game on the device. It is not sent to the server, not rated, not in tournaments and not in the daily deal (US-305). Whether the app writes it to disk is part of US-306; this ADR assumes yes and the policy says so only after US-306 is merged.
- **Sign-in (planned).** US-310 to US-315: the passkey's private key stays in the platform's authenticator; the session token is kept in the system keychain (US-315), not in a browser cookie.

## Decision

1. The app policy is the existing policy plus one section, "On your device" (draft in `docs/privacy/app-policy-draft.md`). It does not replace the web text; the server keeps the same retention and rights.
2. The section names, for each app: the browser-storage keys that apply, the unfinished local game, the session in the system keychain, and that the app reads no contacts, location, photos, microphone or camera.
3. No push notifications are named as absent. Beelot sends no push, so the policy says that.
4. No crash reports. E decided this on 2027-01-02 (answer to the coordinator's question). The apps send none, and the policy says so. A crash report would be a later decision: it needs an opt-in setting, a named service, a retention period and a policy change made before the first release that sends one.
5. Store forms answer from the policy, not from memory. The answers are drafted in `docs/privacy/store-forms-draft.md`. E submits them; no Claude session submits a form.
6. Review follows the US-129 rules: a policy change is reviewed before it goes live, and E approves the text.

## Consequences

- The store forms must declare the server's account and match data, which the apps send. The local-only data (settings, unfinished offline game) is not sent anywhere and is declared as not collected only if each store's definition agrees. The drafts in `docs/privacy/store-forms-draft.md` list both. Nothing is final until E submits the form.
- Any new data the apps keep (for example a crash report, or a store receipt) changes this ADR first.
- Until US-306 and US-315 are merged, the "on your device" section describes planned behaviour. It must not be published before then.
- The real-device checklist (`docs/release/device-checklist.md`, ADR-019) checks each claim in the section on a real phone before a store release.

## Open points for E

- Approve the wording of `docs/privacy/app-policy-draft.md` before it goes live (PR #861; this ADR does not depend on it).

Decided: no crash reports (E, 2027-01-02).
