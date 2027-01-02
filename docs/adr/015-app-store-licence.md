# ADR-015: Can AGPL code go on Apple's App Store?

- Status: Proposed (2027-01-02), for E to accept or change. The licence files are unchanged until E approves the permission text in "Proposed permission".
- Date: 2027-01-02, updated the same day after E said there is no lawyer available.
- Decision makers: E (sole copyright holder as far as the repository shows); product and engineering.

## Context

Beelot is AGPL-3.0-or-later (`LICENSE`, README). Android is a Trusted Web Activity that opens beelot.fr, so it carries no Beelot code, and Google Play has no conflict with the GPL. iOS has only the installable web page. The native apps in ADR-010 (Tauri 2) would bundle Beelot's interface and game engine, and then the question is whether Apple's App Store can distribute them.

GPLv3 and AGPLv3 section 10 forbid "further restrictions" on a recipient. Apple's usage rules and store terms add restrictions that a recipient cannot waive, so a straight AGPL app conflicts with the store. VideoLAN withdrew VLC from the App Store in January 2011 over this; it returned in 2013 with its iOS code under MPL-2.0. The FSF said in 2010 that the GPL does not oblige anyone to pull an app from a store. Nothing found is a statement from Apple that settles the question.

### Facts established from the repository (checked 2027-01-02)

- **Copyright holders.** 441 commits come from one maintainer under two commit identities (both named for E). 48 come from `renovate[bot]`, which changes dependency versions and configuration only. Some commits carry an AI-assistant co-author trailer. No other human author appears. E confirmed that the old music loops and the code were written by E with Claude Code, with at most small pieces from other AI tools (Mistral, JetBrains). No contributor agreement exists: the README says contributions are accepted "under the same licence".
- **Bundled front-end** (`crates/beelot-server/web`): Svelte (MIT), `@lucide/svelte` (ISC), `uqr` (MIT), and the fonts Bricolage Grotesque, Geist, Fraunces, Noto Sans, Noto Sans Arabic and Noto Sans Armenian (SIL OFL 1.1). These need their licence notices shipped with the app. Not checked yet: whether any font's Reserved Font Name applies.
- **Bundled Rust** (507 packages in `Cargo.lock`, the ones `beelot-game` and `beelot-table` would bring): mostly MIT, Apache-2.0, Unlicense, ISC, Zlib, BSD and Unicode-3.0. Six MPL-2.0 crates (`webauthn-rs` family, `crypto-glue`) need their MPL source kept available; the repository already provides it. Apache-2.0 crates need their NOTICE files shipped. CDLA-Permissive-2.0 crates are data.
- **Card art, avatars and sounds**: drawn or synthesised in code by the project. No third-party image or sound files.
- **Music**: the 98 tracks in `music-v1.zip` are Stable Audio output from the Stability API; Stability's terms assign outputs to the account holder "to the extent permitted by applicable law" and forbid presenting them as human-made (`docs/music-rights.md`). The tracks are served by the server, not bundled in an app. The older `.ogg` loops in `crates/beelot-server/web/public/music` came from the Python script in the repository, written with Claude Code. They are code-generated audio, not third-party files.

## Why the store is a problem, and the fix that needs no lawyer

AGPL's section 7 lets a copyright holder add "additional permissions" to the licence. Signal used this for libsignal-protocol-c in 2016: an exception that lets executable versions be conveyed through the Apple App Store, with the store terms not treated as further restrictions. Signal's exception is on a library, not on its iOS app, and the iOS app is AGPL as far as the repository shows (not verified in its LICENSE file).

As sole copyright holder, E can add such a permission to Beelot's own code without anyone else's agreement. The permission only helps with the code E holds. It needs to be in the `LICENSE` file and in a notice that travels with the code. Once a contributor has code in the repository, that code needs that contributor's agreement too, so the permission has to be in place, with contributor terms, before outside code is merged.

## Options

1. **Keep AGPL and ship no Apple store build.** iOS as the web page, macOS as a signed download. No legal work. Gives up the App Store for Apple users.
2. **Keep AGPL and add an App Store permission under section 7** (recommended). Smallest change, keeps the licence, needs only E's decision while E is the only holder.
3. **Relicense the app's code under MPL-2.0** (as VLC's iOS app was), keeping AGPL for the server. Also workable for E alone today, but it splits the licence in two and is more work than option 2 for the same result.

**Recommendation:** option 2, with the permission text below, added when E says yes. Before any outside contribution is merged, add contributor terms to `CONTRIBUTING.md` (contributions are licensed under AGPL-3.0-or-later and the store permission; a developer sign-off line per contribution). Keep option 1 as the default until then.

## Proposed permission (draft, not in LICENSE yet)

> **Additional permission under section 7 of the GNU Affero General Public License, version 3, for distribution through the Apple App Store.**
>
> The copyright holders of Beelot grant you an additional permission: you may convey, and make available to users, object code versions of the Program, including as part of an application bundle, through the Apple App Store, even where the App Store terms, Apple's usage rules or the licensed application end-user licence agreement would otherwise impose restrictions that section 10 of this License forbids.
>
> This permission applies only if the Corresponding Source of the same version is available under this License at the same time, for example in the public repository named in the application's "About" screen. Every recipient keeps all rights under this License, and nothing in these terms limits their right to obtain, modify or redistribute the source.
>
> This permission applies to the Program as distributed by its copyright holders and to contributions accepted under CONTRIBUTING.md. You may remove this permission from your copy under section 7.

The permission is a draft for E and a lawyer-free review. It has not been checked against Apple's current terms. Its wording on the EULA is the part most likely to need changing, and it should be compared with the Signal text before it is merged.

## Consequences

- ADR-016 (store builds and releases) waits for this decision for Apple only. Google Play is not affected.
- The permission adds nothing for the Android app, which is a web page in the store.
- Contributor terms must be in place before any outside code lands.
- Privacy and store declarations (ADR-018) are separate.

## Residual risks (not legal advice)

- **Apple may still reject the app**, or change its terms. The permission cannot force Apple's hand. Option 1 is the fallback.
- **Bundled libraries.** MIT, ISC, Apache-2.0, OFL and MPL-2.0 all allow this, but each needs its notices shipped in the app (an "open source licences" screen is the usual place) and the MPL source kept available. This is work, not a blocker.
- **AI-written code.** The US Copyright Office's January 2025 report (Part 2) says purely AI-generated material is not protected, while human-authored expression, including arrangement and modification of AI output, can be. So some code may be unprotected, which means no licence is needed for it, and the human-written parts are E's to license. The risk of a third party claiming copyright in code the AI reproduced is low but real; a licence-scan of the bundled code (for example with ScanCode) would catch the obvious cases. The terms of the AI tools that wrote the code (Claude Code, and the small Mistral and JetBrains parts) should be checked for output ownership. Not checked here.
- **Music.** Not bundled in the app, so no store question arises. If a later version bundles tracks, the Stability terms and `docs/music-rights.md` apply.
- **Later contributors.** The real risk rises with the first outside contribution. Contributor terms (see Recommendation) must come first.

## Free help (no lawyer)

- The FSF Licensing and Compliance Lab (licensing@fsf.org) answers general GPL questions. It does not give legal advice, and consultation is mostly a paid or corporate-patron service. It is a good place to ask whether the section 7 wording is sound.
- University IP law clinics may take open-source licensing questions. Not checked for France.
- FSFE and other free-software groups were not checked for a licensing help service.

## Not established

- Apple's current App Store terms (Developer Program License Agreement, App Review Guidelines, Usage Rules). Only a summary of the Media Services Terms was reached. Read the current versions before merging the permission.
- Whether Apple accepts an AGPL app with a store permission in practice. No public statement from Apple was found.
- Whether the iOS or macOS apps need any code from outside the repository that is licensed otherwise.
