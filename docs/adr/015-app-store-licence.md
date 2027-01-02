# ADR-015: Can AGPL code go on Apple's App Store?

- Status: Proposed (2027-01-02), for E to accept or change; nothing is decided and the licence files are unchanged
- Date: 2027-01-02
- Decision makers: Product and engineering; legal advice needed before acceptance

## Context

Beelot is AGPL-3.0-or-later (`LICENSE`, README). Android is a Trusted Web
Activity, so it ships a link to beelot.fr and no Beelot code, and Google Play
has no conflict with the GPL. iOS has only the installable web page. The native
apps planned in ADR-010 (Tauri 2) would bundle Beelot's own interface and rules,
and then the question is whether Apple's App Store can distribute them.

The conflict is known but not settled. GPLv2 and GPLv3 (and AGPLv3 section 10)
forbid "further restrictions" on the recipient. Apple's App Store terms add
usage rules, for example on DRM and on use limits, that a recipient cannot
waive. VideoLAN's VLC was removed from the App Store in January 2011 over this
dispute. The FSF said in 2010 that the GPL does not oblige anyone to pull an app
from a store, and that it could not say whether Apple would. Nothing found in
this review is a statement from Apple that settles it.

### What the repository shows (checked 2027-01-02)

- **Copyright holders.** The git history has 441 commits by the maintainer
  under two author identities, both named for the same person, and 48 by
  `renovate[bot]`. Renovate only changes dependency versions and configuration,
  and is not treated as a copyright holder of the code. Co-authored-by trailers
  name an AI assistant, which is not a separate holder. No other human appears
  in the history. Inbound contributions are "accepted under the same licence"
  (README), so no contributor agreement exists. The maintainer should confirm
  that the two identities are the same person and that no other person wrote
  code that was merged.
- **Bundled code of the future app** (the Svelte interface, `crates/beelot-server/web`):
  Svelte (MIT), `@lucide/svelte` (ISC), `uqr` (MIT), and the fonts Bricolage
  Grotesque, Geist, Fraunces, Noto Sans, Noto Sans Arabic and Noto Sans Armenian
  (SIL OFL 1.1, from `@fontsource-variable`). All are permissive or
  OFL, and none of them is a GPL conflict. The OFL needs its licence text to ship
  with the font, and no font may be sold by itself.
- **Bundled Rust code** (the 507 packages in `Cargo.lock` that `beelot-game` and
  `beelot-table` would pull in): almost all are MIT, Apache-2.0, Unlicense, ISC,
  Zlib, BSD or Unicode-3.0. Six are MPL-2.0 (`webauthn-rs` and its
  `webauthn-*` crates, `crypto-glue`). MPL-2.0 is file-level copyleft and is
  compatible with app-store distribution, with source of the MPL files made
  available. `webauthn-rs` runs on the server, and the app would need only the
  parts it uses. The CDLA-Permissive-2.0 crates are data, with no conflict.
  Apache-2.0 crates need their NOTICE texts shipped.
- **Card art and avatars:** drawn in code (`avatar-art.ts`, the SVG card
  components), by the project. Not a third-party asset.
- **Sounds:** synthesised in code (`audio/`), no sound files.
- **Music** (`crates/beelot-server/web/public/music/*.ogg`, the older loops, and
  the 98 generated tracks released as `music-v1.zip`): generated with Stable
  Audio through the Stability AI API. Stability's terms assign the outputs to
  the account holder "to the extent permitted by applicable law", and require
  that they not be presented as human-made (`docs/music-rights.md`). The
  origin of the older `.ogg` loops is not recorded in the repository; the
  maintainer must confirm it. The music is served by the server, not bundled in
  an app, in the present design.
- **Copyright in generated material:** code written with an AI assistant, and
  audio from a generator, may not be copyrightable in some countries without
  human authorship. This does not block a licence, but the lawyer should know it.

## Options

1. **Keep AGPL-3.0-or-later and ship no iOS or macOS app through the store.**
   Distribute iOS as the installable web page, and macOS as a signed download.
   No licence change, no legal cost. It gives up the store for Apple users.
2. **Keep AGPL-3.0-or-later and add a store permission under AGPL section 7**,
   as Signal did for libsignal-protocol-c in 2016 (its "Additional Permissions
   For Submission to Apple App Store"). The permission says that an app may be
   conveyed through the store despite the store terms. Every copyright holder of
   the code must agree, and the permission must be written into `LICENSE` and the
   file headers. A later contributor would need to agree to it too.
3. **Relicense the app's code under a permissive or file-level licence** (MPL-2.0
   or Apache-2.0), keeping AGPL for the server. Same agreement of all holders.
   Puts the app's code under terms that do not conflict with the store. The
   server's AGPL obligations on network users stay as they are.

Recommendation: ask a lawyer (brief prepared in
`/mnt/project-files/apple-licence/brief-for-lawyer.md`) before choosing between 2
and 3, and do not start the iOS app's store release until the answer is in.
Option 1 stays the default until then. Option 2 is the smallest change if the
lawyer confirms the permission works for Apple, and it keeps the licence.

## Consequences

- ADR-016 (store builds and releases) waits for this decision for Apple only.
  Google Play is not affected.
- Every future contributor is asked to agree to the chosen permission or
  licence, so the decision gets harder with each outside contribution.
- The privacy and store declarations (ADR-018) are separate and not covered here.

## Not established here

- Apple's current text. The search results gave only Apple's Media Services
  Terms summary, not the App Store usage rules that apply to developers. Read
  the current Apple Developer Program License Agreement and App Review
  Guidelines, and have the lawyer confirm them.
- Whether Apple would accept an added permission in practice. No public
  statement from Apple was found.
- Whether the maintainer is the only copyright holder. This needs
  confirmation, as above.
