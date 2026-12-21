# Review: the complete experience remake (issue #707, pull request #708)

**Status:** design review of the merged program specification, first-game slice, mockup gallery and plan. Every
proposal was accepted on issue #707 on 2026-12-20 and applied to the program and slice specifications and the plan; the
idempotent-creation design and tasks moved to a [deferred specification](2026-12-20-idempotent-table-creation-design.md)
and [plan](../plans/2026-12-20-idempotent-table-creation.md).

**Artifacts:** [visual polish mockups](2026-12-20-remake-visual-polish-mockups.html) · reviewed:
[program](2026-12-19-complete-experience-remake-design.md), [first-game slice](2026-12-19-first-game-funnel-design.md),
[gallery](2026-12-19-complete-experience-remake-mockups.html), [plan](../plans/2026-12-19-first-game-funnel.md)

## Verdict

The direction is right: deal before decorating, one destination per job, one table state machine, three looks over one
system. The information architecture, the five tabs, the two-step library and the "never sacrifice an active seat"
rule are good product decisions and should stand.

Four things need fixing before implementation starts:

1. The mockups contain game-logic errors that would become wrong test fixtures and wrong screenshots (§1, fixed in this change).
2. The first slice is dominated by server work that the first-game funnel does not need (§2).
3. Three behaviour changes are presented as preserved behaviour (§3).
4. The visual craft is below what ships today; the wireframes read as flat grey forms (§4, the new mockups).

US-255 (dark mode) fits naturally into the three looks and should be delivered by this program (§5).

## 1. Game-logic errors in the gallery (fixed)

| Screen | Error | Correction |
| --- | --- | --- |
| Contrée auction | Shows an "Upturned card" and a "Take ♥" action: Contrée deals all eight cards and has no take. | The centre shows the bid to beat; the actions are Pass and Coinche. |
| Contrée auction | Luc is "Thinking…" while the history already says "Luc: pass". "80" is offered although Anna bid 80. | Luc shows Pass; 80 is struck through with the reason. |
| Contrée auction | Coinche said to appear "only when legal", while the screen shows an opponent's contract, where it *is* legal. | Coinche is offered, with the reason. |
| Play, and all three looks | Anna (West) is labelled "your team": partners sit opposite, so South's partner is Luc (North). | Luc is the partner. |
| Play | Trick 3 of 8 with three cards played, but you hold 8 cards and the others 4 or 5. | Everyone else holds 5 and you hold 6. |
| Three looks | K♥ is in the trick *and* in your hand. | The hand holds 7♥ instead. |
| Play, three looks | Hearts are trumps and K♥ was led, so only a higher trump is legal, yet K♥ is marked legal and the status says "follow hearts". | Only A♥ is legal; the status says "Trumps were led: play higher than K♥". |
| Three looks | "Classic · Trick 3/8" with a 100 ♥ contract: Classic Belote has no numeric bids. | Contrée. |
| Round review | "Your K♠ … A♠ was better … Luc's A♠ won the trick": you cannot have held the card the coach recommends. | The trick and the advice now match: your 10♠ fell under Manon's A♠. |

These matter beyond the pictures: the plan's acceptance screenshots and tests will be drawn from this gallery.

## 2. Scope: decouple the idempotency protocol from the first-game funnel

Section 5 of the slice, and Tasks 6 to 13 of the plan (8 of 23 tasks), add migration `0021`, a persistent intent table,
leases, tombstones, deterministic token derivation, a registry-wide creation mutex, write receipts, per-shard flush
barriers, revocation markers on Leave, account-erasure hooks, restore-on-demand and a mandatory post-`0021` rollback
artifact. All of this protects one case: the response to `POST /api/tables` is lost and the player retries.

- **The harm it prevents is small.** For solo and pass-and-play, a duplicate is an orphan bot table that idles out. The
  player never sees it. For a private table, the duplicate is an unused lobby. Today's Deal button has exactly the same
  exposure.
- **The cost is large and lands first.** The UI that players will notice cannot ship until the riskiest backend change
  in the program is built, reviewed, deployed and made the new rollback floor. It also turns `Idempotency-Key` into a
  new bearer secret that every reverse proxy must redact.
- **Recommendation.** Ship the first-game funnel with what the UI needs: a single in-flight request per tap (the button
  is busy and cannot submit twice), the existing 12-second timeout, and an inline Retry on the felt that creates a new
  table. Move §5 into its own story, to be taken up only if production data shows lost creations or orphan tables
  causing real harm. This removes the capability negotiation, the session intent key, `api.createTableRaw`, the
  "Continue without refresh recovery" dialog and the post-`0021` rollback pairing from Phase 1.

## 3. Behaviour changes presented as preserved

- **Tap to play.** The program says "tap once lifts a card and tap again plays it". Today a single tap plays a legal card
  (`web/src/table/Hand.svelte`). Lift-then-confirm doubles the taps of every round for experienced players, the stated
  first audience. Keep a single tap as the default; offer "Confirm before playing" as a setting for players who misclick.
- **The default theme turns light.** `comic` is today's dark Honey Night, labelled "Hive". The slice maps it to light
  Club Honey in Phase 23.1, while the six other keys stay dark as Legacy Night. So every player who never opened Settings
  (most players) gets a bright paper app overnight, and the label "Hive" moves to `midnight`. The scheme setting in §5
  solves this: Club follows the system's light or dark setting.
- **First-visit game.** The spec deals Classic Belote to every first visitor. The server landings already promise each
  language its own game: Jass to German, Klaverjas to Dutch, Bela to Croatian, Bulgarian Belot to Bulgarian, Bazar Blot to
  Armenian, Pilotta to Greek, Moroccan Belote to Arabic (`src/routes/landing.rs`). A Dutch visitor from "Belote online
  gratis: belote en klaverjassen" who taps Deal now and gets French Belote is the funnel's worst case. Choose the
  first-visit variant from the interface language, using the variant's own defaults; it uses no new data, since the
  language is already known. Show it in the summary ("Klaverjas · for Dutch") with Change one tap away.

## 4. Craft: from wireframe grey to a card table

The wireframes use one flat honey or black rectangle per action, grey pills for everything else, and text-only option
lists. Today's `Button.svelte` already has a lit gradient, an inner highlight, a glow, a sheen and a spring press, so the
mockups are a regression, not only plain. The [visual polish mockups](2026-12-20-remake-visual-polish-mockups.html) show
the alternative.

- **One material per role.** Honey brass for the one primary action of a screen: lit from above, with a brass edge the
  press closes and a suit chip for its icon. Card stock for secondary actions, cloth for actions on the felt, and
  underlined text for links. Importance reads from the material, so it survives forced colours and colour blindness.
- **One honey per screen.** The returning-player wireframe has two primaries (black Resume and honey Deal now). When a
  game can be resumed, Resume is honey and the new game steps down to card stock.
- **The table is the welcome.** The first screen shows the waiting table (three bots in their seats, your hand peeking
  from the felt), not a card describing it.
- **Every game has a face.** The library gives each variant a card-back pattern, its region, its deck and its player
  count as dots, with a favourite star, instead of eleven rows of equal text.
- **Setup as controls, not prose.** The bot level becomes radio cards, the target chips, the mode a segmented control.
  The collapsed rules show their values. The tab bar is hidden during the task and the deal button sits in a sticky
  footer. Drop the "Remember for Contrée · Solo" card: memory is automatic on success, and the card looks like an
  action that does nothing.
- **The deal is the loading state.** The pressed button becomes the deck and deals to the seats while the request runs:
  there is no spinner between the tap and the table.
- **The auction never hides the hand.** The wireframe's sheet covers it; a player bids on their cards.
- **Legal cards in words.** The legal card rises, glows and carries a tag; the others dim; the status line names the rule.
- **Earned moments.** A made contract is stamped like a seal, points count up and the score bars move toward the target.
  Confetti is kept for a match win and follows the effects setting.
- **Placeholder icons.** The wireframes use □, ⇆ and ♟. Keep the current coloured icon tiles.

All of it is static CSS on semantic tokens (§8 of the polish mockups), with no inline style, and it follows Full,
Reduced and Off effects and the OS reduce-motion request.

## 5. Three looks × Day and Night delivers US-255

US-255 (#583) asks for a theme that follows `prefers-color-scheme`, a setting to force light or dark, a dark felt with
readable cards, no flash of the wrong theme and no inline script. Rather than a fourth theme, make light or dark a second,
independent setting next to the look:

- **Settings.** Me → Appearance gets a System / Day / Night control above the seven existing swatches, grouped by family.
- **Storage.** One additive key, `beelot.color-scheme` (`system`, `light` or `dark`), declared in `storage.ts` and listed
  in the privacy policy. `beelot.theme`, unlocks and music associations do not change.
- **No flash.** With System, CSS media queries decide, so there is nothing to flash. A forced choice is applied by a small
  same-origin `/scheme.js` loaded synchronously in `<head>`; the CSP allows it without `unsafe-inline`.
- **Felt.** Each family defines its felt tokens per scheme: the Night felt is darker and less saturated, and card faces
  keep their paper white. The contrast matrix becomes 7 keys × 2 schemes.
- **Phasing.** Club Day and Club Night ship in Phase 23.1, which closes US-255 for the default key and removes the
  light-overnight problem in §3. Phase 23.6 gives Hive and Café both schemes.

The pull request that delivers it should say `Closes #583` and add the scheme to the layout checks.

## 6. Smaller points

- The links in issue #707 point at the deleted `design/complete-experience-remake` branch; they should point at `main`.
- Daily as a permanent tab is worth testing against a Home card: it is a once-a-day feature competing with Tables and
  Progress for the fifth slot.
- The round-result wireframe offers both "Review this round" and "Results"; one secondary action is enough, and the other
  can go in the menu.
- The usability evidence in the acceptance criteria should include a first visit in each of the ten languages, to check
  that the language-picked game feels right.
