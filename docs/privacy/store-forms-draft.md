# Draft: answers for the store forms

Status: DRAFT. Nothing is submitted. E submits each form (US-322). Each answer follows the policy in `docs/privacy/app-policy-draft.md` and the web policy (version 2026-12-25). Where an answer depends on unmerged work, it says so.

The server holds the account data for every app, so the answers below cover the server as well as the device.

## Google Play: Data safety

| Question | Answer | Basis |
|---|---|---|
| Does the app collect or share user data? | Yes, collected. Not shared with third parties. | The server stores account and match data (web policy, "What we store"). No third-party SDK is bundled. |
| Data types collected | Name (the pseudonym chosen by the player), User IDs (account and session identifiers), Gameplay data (match history, cards of finished matches, ratings), Other (friend links, answers to "Was this game fun?") | Web policy, "What we store". |
| Personal info: email, address, phone | Not collected | Web policy, "What we do not hold". |
| Location, contacts, photos, microphone, camera | Not collected | App policy draft, "Not done by the apps". |
| Encrypted in transit | Yes (HTTPS only) | Check the server's TLS setting before submitting. |
| Can users request deletion | Yes, in the app: Settings → Delete my account | Web policy, "Your rights". |
| Data on the device only (offline game, settings) | Not collected by Beelot: it stays on the device. Declare it as not collected if Google's definition matches (it does not leave the device). | App policy draft. *Depends on US-304 and US-306.* |
| Device passkey | Not a data type Beelot collects: the private key stays on the device. | ADR-013, web policy. |
| Ads | None | No advertising SDK. |
| Data safety review: policy link | The public privacy policy page on beelot.fr | Must show the approved text. |

## Apple: App Privacy ("nutrition label")

| Question | Answer | Basis |
|---|---|---|
| Data linked to the user | Contact info: none. User content: gameplay content (matches). Identifiers: user ID (the pseudonym, the account). Usage data: none collected by the app itself. | Web policy. |
| Data used to track the user | None | No tracking. No ATT prompt needed. |
| Data not linked to the user | Diagnostics: only if the operator turns on traces (the web policy describes it). Declare as not linked, if traces are on for the release. | Web policy, "Diagnostics". Confirm the operator's setting. |
| Privacy policy URL | The public privacy policy page | Must show the approved text. |
| Sign in with passkey | Declare the passkey use under sign-in, not as a separate data type. | ADR-013. |

*Apple: no App Store build is allowed until the licence question in ADR-015 is answered.*

## Microsoft Store and Flathub (desktop)

- Privacy policy URL: the public page.
- Data collected: the same as Google Play, without the mobile permissions.
- Declare that the app sends no crash reports, unless E adds one (ADR-018).

## Points to confirm before submitting

1. The Android app's data safety answers must match what the app does on a real phone (US-323).
2. Whether traces are on for the release (`BEELOT_BROWSER_TRACES`, and the server's collector). This changes the "Diagnostics" answer.
3. The TLS setting on the server, for "encrypted in transit".
4. The approved policy text is live on beelot.fr before any form is submitted.
