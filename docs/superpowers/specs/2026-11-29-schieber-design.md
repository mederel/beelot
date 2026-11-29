# Design: play Schieber Jass (Switzerland) with German and Italian UIs (US-220)

Issue: [#513](https://github.com/mederel/beelot/issues/513).

## Intent

Schieber is the national card game of Switzerland: the Jass cousin of Belote, played with 36 cards. Swiss players should
be able to play it in Beelot in their own words (German, Italian, or Swiss French) and with the cards they know: French
suits or the Swiss suits (Rosen, Schellen, Eicheln, Schilten). This story also lays the foundation that Coiffeur (US-221)
and Differenzler (US-222, already specified in `2026-11-26-differenzler-design.md`) build on: the 36-card deck, Jass card
values and play, and the de/it locales.

**Goals.** Schieber as Pagat describes it, with the regional choices named below; bots that play it; German and Italian
UIs; Swiss card faces.

**Non-goals.** Coiffeur, Differenzler, Slalom, Gusti, Misère, six-player Schieber, the German and Austrian Jass games.

**Anti-goals.** Any change to how the existing variants play, score or look, whether in the engine, the snapshots, the
golden files, the fixtures or the screenshots. The 36-card refactor must be invisible to them.

## Sources and the rule set chosen

- **PS**: [Pagat, Schieber Jass](https://pagat.com/jass/schieber.html).
- **PJ**: [Pagat, General rules for Swiss Jass](https://pagat.com/jass/swjass.html).
- **W**: [Wikipedia, Jack–nine games](https://en.wikipedia.org/wiki/Jack%E2%80%93nine_games), for the family only.

The product owner chose this when asked during this change: **multipliers on by default, with targets of 1500, 2500 or
3000 (2500 by default); multipliers off, with targets of 1000 or 1500 (1000 by default).** This reconciles PS, which plays
to 3000 with multipliers and to 1000 when every contract counts single, with the issue's "1000 or 1500".

The other rules below are the author's calls (marked "call"), taken from PS/PJ where they give a standard.

| Topic | Rule in Beelot | Source |
| --- | --- | --- |
| Players, cards | 4 players in 2 partnerships (partners opposite); 36 cards, 6 to Ace in four suits. | PS |
| Suits | The engine's four suits. With Swiss faces: ♥ = Schellen (bells), ♦ = Schilten (shields), ♠ = Eicheln (acorns), ♣ = Rosen (roses). | PJ's first table; it is the only mapping that agrees with PS's multipliers (see below). Call. |
| Deal | The dealer deals 3 cards at a time, 9 to each player. | PS |
| Forehand, first deal | The table draws the first dealer as for every variant, and that dealer deals. The holder of the 7 of ♣ (7 of Rosen) is forehand: they choose first and lead the first trick. | PS (7 of Flowers/Roses); the drawn dealer is the table's existing flow. |
| Later deals | The forehand of a deal deals the next one, and the player after the dealer is its forehand. Forehand always leads the first trick, whoever chose the trump. Between deals the cards are gathered from the tricks and cut, not shuffled, as in every Beelot variant (US-085). | PS ("deals the second hand"). Beelot plays every variant in one direction; PS's anticlockwise play is not modelled (as for Vida, US-217). Gathering without a shuffle is Beelot's. |
| Choosing the trump | No auction. Forehand either chooses the trump or says **"Schieben"** (shove): the choice passes to their partner, who must choose. The choices are the four suits, **Obenabe** (no trumps, Ace high) and **Undenufe** (no trumps, Six high). No shove-back. | PS. "Zurückschieben" is a PS variation, not offered. |
| Ranking | Trumps: J (Puur), 9 (Näll), A, K, Q, 10, 8, 7, 6. Plain suits and Obenabe: A, K, Q, J, 10, 9, 8, 7, 6. Undenufe: 6, 7, 8, 9, 10, J, Q, K, A. **The 10 ranks below the Queen**, unlike in Belote. | PS |
| Card points | Trumps: J 20, 9 14, A 11, K 4, Q 3, 10 10, others 0. Plain suits: A 11, K 4, Q 3, J 2, 10 10, others 0. Obenabe and Undenufe: the plain values, plus **8 points for each 8**. That makes 152 in the cards, plus **5 for the last trick: 157**. | PS. Undenufe keeps the Ace at 11 and the Six at 0; PS gives the swap as a variation. |
| Match | A team that takes all nine tricks scores **100 extra** (257 in all). The other team scores 0 for its cards. | PS |
| Play, follow and trump | You must follow suit **or** play a trump, even when you could follow. When you cannot follow, you may play any card. | PS |
| No undertrumping | When a plain suit is led and someone has trumped, you may not play a trump lower than the highest trump in the trick, unless you hold nothing but trumps. That applies whether or not you could follow. | PS ("strict" rule) |
| Puur exemption | When trumps are led and your only trump is the Jack of trumps, you need not play it; you may play any card. | PS, PJ |
| Trumps led | Follow with a trump if you can (apart from the Puur exemption). There is no duty to overtrump. | PS gives no duty: call. |
| No-trump modes | Obenabe and Undenufe: follow suit if you can, otherwise play any card. The highest card of the suit led wins, in that mode's order. | PS |
| Multipliers (on) | ♠ and ♣ (Eicheln, Rosen) ×1; ♥ and ♦ (Schellen, Schilten) ×2; Obenabe ×3; Undenufe ×4. | PS (Swiss suits; "black single, red double" with French cards). |
| Multipliers (off) | Every contract counts ×1. | PS, the issue |
| What is multiplied | Everything a team scores in the deal: card points, last trick, match bonus, Weis and Stöck. | PS |
| Weis (declarations) | The **small Weis**. Sequences of 3 score 20, of 4 score 50, of 5 or more score 100. Four 10s, four Queens, four Kings or four Aces score 100; four Jacks score 200. Four 9s are not a Weis. Sequences follow the order A K Q J 10 9 8 7 6 (6-7-8 counts). A card belongs to one Weis only. A run of 8 or 9 cards counts as a run of 5 plus a run of 3 or 4. | PJ (small Weis). Four 9s (150) and the large Weis are PS/PJ variations, not offered. |
| Which Weis scores | Only the team holding the **best single Weis** scores, and it scores every Weis of both partners. The order, from weakest to strongest: sequence of 3, sequence of 4, four 10s, four Queens, four Kings, four Aces, sequence of 5 or more, four Jacks. Between sequences of equal standing: the longer wins, then the higher top card (in Undenufe, the lower), then the one in trumps, then the one played first in trick 1 from forehand. | PJ |
| Declaring Weis | Declared with the first card each player plays, shown after the first trick, with Beelot's existing announcement flow. Weis are counted in Obenabe and Undenufe too. A private table's "announcements" switch, when it is off, turns Weis off; public tables keep them on, as for every variant. | PJ. The flow is the one Pilotta and Bazar Blot use. The switch is Beelot's. |
| Stöck | The King and Queen of trumps held by one player score 20. They are called when the second of them is played. Stöck always scores (a Weis cannot cancel it, and the announcements switch does not turn it off, as for the Belote of King and Queen) and is multiplied. There is no Stöck in Obenabe or Undenufe. | PS, PJ. "None without trumps" is implied: call. |
| End of a match | The scores are checked at the end of each deal. When only one team has reached the target, it wins. When both have, the **Stöck–Weis–Stich** order decides: whoever reaches the target with its Stöck first wins, then with its Weis, then with its tricks. If both reach it only with their tricks, the higher total wins, and on an exact tie, the team that took the last trick. | PS (Stöck–Weis–Stich). Checking only at the end of a deal, instead of PS's claim "at any time", is a call. |
| Score display | Exact points, not rounded to tens. | PS's slate shows exact totals |

## How it ships: two pull requests

The product owner chose two pull requests.

1. **`refactor: deal 36-card decks in the engine (US-220)`**. It changes no behaviour (details below), and every golden,
   fixture, contract file and screenshot stays as it is. It does not close the issue.
2. **`feat: play Schieber Jass with German and Italian UIs (US-220)`**. Everything else, with `Closes #513`.

The spec and this plan are committed in the first pull request.

## Pull request 1: the 36-card foundation (`beelot-game` only, plus whatever fails to compile elsewhere)

The product owner chose to extend the existing card type rather than add a separate Jass card model: the table, the
server, undo, rematch, history and the wire format all work with `beelot_game::Card`.

- **`Rank::Six`** goes in the `Rank` enum, with label `"6"`, wire `"SIX"` and `label_hash` 54 (the polynomial hash of
  `"6"`, which is the character code).
  - Where it goes in the enum: the natural place is before `Seven`. If that shifts ordinals that something
    observable depends on (bit positions persisted anywhere, seeded hashes, sort orders that reach a snapshot), the
    goldens will say so. Find the dependency and keep the Belote output unchanged, rather than regenerating anything.
  - `Rank::ALL` keeps the eight Belote ranks, so that every existing loop stays a 32-card loop. A new `Rank::JASS`
    lists the nine.
- **`Deck` kinds.** `DeckKind { Piquet32, Jass36 }`, with `Variant::deck_kind()`, `hand_size()` (8 or 9) and
  `trick_count()`. Every Belote variant returns `Piquet32`. `deck.rs` is parameterised by kind: `SIZE` becomes the
  kind's size, and the cut bounds and validity checks use it. The Belote shuffles and cuts must stay bit-for-bit the
  same: the fixtures replay them.
- **Boards and rules.** The hand-length checks (`len() == 8`), the last-trick detection, the trick counts and the
  "cards left" counts in the bots (`bot/arena.rs`, `bot/sampling.rs`) read the variant's hand size.
- **Bot memory.** `bot/memory.rs`'s `CardSet(u32)` becomes `u64`, with 9 bits per suit.
- **Solver and hints** stay 32-card only. `has_hints()` is false for any 36-card variant, and the solver asserts the
  32-card deck in debug builds.
- **Not in this pull request:** a 36-card `Variant` (none exists yet, so the new paths are only reached from tests), and
  any frontend change.
- **Tests.**
  - A 36-card deck shuffles, cuts and deals 9 cards each.
  - `"6S"` round-trips through `FromStr` and `Display`, and `SIX` through serde.
  - `CardSet` holds the four 6s and the four Aces at once.
  - Every existing test passes unchanged, the golden and fixture tests in particular.

## Pull request 2: Schieber

### `beelot-game`

- **`Variant::Schieber`** (`"SCHIEBER"` on the wire and in the database): 4 seats, `Jass36`, `has_hints() == false`.
  Its rule set is `SchieberRules { multipliers: bool }` (default `true`), carried like `KlaverjasRules` and
  `PilottaRules`: a table setting chosen at the setup sheet and the lobby, and sent in the snapshot.
- **Trump modes.** Obenabe is the existing `Trump::NoTrumps`. Undenufe is a new `Trump::BottomUp` (`"BOTTOM_UP"`). It
  is valid only in Jass variants: `beelot-game` refuses it elsewhere, and so does the lobby.
- **Order and points by variant.** `rules::strength` and `rules::points` today assume Belote. Rather than branching
  inside them, add Jass variants of both (for example `jass_strength` and `jass_points`, or a `CardValues` chosen per
  variant), and have the board call the right one. The Belote functions must not change.
- **Choosing.** A new choosing phase (in `bidding.rs`, or a small `choosing.rs` if that reads better):
  - Forehand (a seat) may `Choose(trump)` or `Schieben`. After a `Schieben`, the partner may only `Choose`.
  - `GameBoard::from_schieber(hands, SchieberContract { trump, chooser, pushed }, forehand, announcements)` plays with a
    new `Trumping::Jass`: the follow, trump, no-undertrump and Puur rules above.
  - The first-deal forehand is the holder of the 7 of ♣.
- **Weis.** `announcements.rs` gains the Jass values and comparison. Sequences in the Jass order run down to the 6, and
  the split of long runs is applied. The Undenufe reverse comparison is included. Who scores: the team of the best
  single Weis, all of its Weis.
- **Stöck.** The existing belote/rebelote (King and Queen of trumps) mechanism, with the Jass value and none in the
  no-trump modes.
- **Scoring.** `score_schieber`: each team's cards plus the 5 for the last trick, plus 100 for match. Each team's Weis
  and Stöck are added, then everything is multiplied. `RoundSummary` carries the multiplier and whether the deal was
  pushed (serde defaults, so existing rows read as before). There is no made or failed contract.
- **Match.** `targets(Schieber, rules)` gives 1500, 2500 or 3000 (default 2500) with multipliers, and 1000 or 1500
  (default 1000) without. The end-of-match rule is the Stöck–Weis–Stich check above, so the round summary must keep
  each team's Stöck, Weis and trick points apart.
- **Bots** (`rule_based.rs`).
  - **Choosing:** estimate each of the six modes from the hand, weighting by the multiplier. In a suit: the Puur, the
    Näll, length, side aces. In Obenabe: aces and the cards in sequence below them. In Undenufe: sixes and sevens.
    Choose the best mode if its estimate clears a threshold. Otherwise, as forehand, schieben; as partner, choose the
    best anyway.
  - **Play** is from the engine's legal cards, with the Jass points. The bots always declare their best Weis and call
    Stöck.
  - The thresholds are tuned in the arena so that the bots beat random play and push sensibly. The exact numbers are
    left to the builder.
  - **Challenging falls back to rule-based play**, as for Klaberjass. The sampling bot's solver is 32-card only, so
    `SamplingStrategy` (`bot/strategies.rs`, `bot/sampling.rs`) plays Schieber with the rule-based decisions, and never
    reaches the solver's 32-card assert. Relaxed and Challenging therefore play the same in Schieber; see "Not done".
- **Arena:** `--variant schieber`.
- **Fixtures:** `fixtures/deals-schieber.jsonl`, recorded with the rule-based bots by an ignored `record` test, plus a
  replay test, as for Pilotta.

### `beelot-table` and `beelot-server`

- **Actions.** New `Action::Schieben` and `Action::Choose(trump)`.
  - Refusals reuse `refusal.rs`: out of turn, schieben by the partner, Undenufe outside Jass, a choice after the trump
    is set.
  - Undo and rematch work through the existing table machinery.
- **Messages** (codes, with texts in the catalogue):
  - "{name} pushes to their partner." (de "{name} schiebt.")
  - "{name} chooses {trump}." with the six mode names
  - "Stöck!"
  - the Weis names
  - "Match!" for all nine tricks
- **Lobby.** The lobby checks the target against `targets(variant, rules)` and stores the rule set. The database code,
  statistics, leaderboard and the tests that list the variants learn `SCHIEBER`.
- **Snapshot.** The snapshot gains `schieberRules`, the choosing state (who chooses, whether the choice was pushed) and
  the multiplier of the deal. Cards may now be `"6…"`.

### Frontend

- **Cards.**
  - Rank `"6"` everywhere: types, `card-physics.ts` (the Jass orders), and `PlayingCard.svelte`'s pips for a six.
  - **Swiss faces** are a setting in the Me tab ("Card faces in Jass: French / Swiss"), kept in a new `beelot.*` local
    key. The privacy policy's storage list gains it (a test checks).
  - **They apply only to Jass variants** (Schieber now, Coiffeur and Differenzler later). Belote variants always show
    French suits whatever the setting. This was the product owner's choice: nobody plays Belote with Swiss cards.
  - The Swiss suits are new original silhouettes in `suit-shapes.ts`, drawn by us like the French ones: a rose, a bell,
    an acorn, a shield. Each gets a colour distinct from the others in light and dark themes. `PlayingCard`'s red or
    black colouring (from HEARTS/DIAMONDS) becomes a colour per suit and face set.
  - With Swiss faces, the figures read **U** (Under), **O** (Ober) and **K**, and the 10 reads **B** (Banner). The Ace
    stays **A**.
  - **The words follow the faces, also chosen by the product owner.** In a Jass game with Swiss faces, everything that
    names a card or a suit uses the Swiss names in the reader's language:
    - in de: Rosen, Schellen, Eicheln, Schilten, and Under, Ober, König, Banner, Ass;
    - every other language gets its own words, for example it: rose, campanelli, ghiande, scudi; fr: roses, grelots,
      glands, écus.
    
    That covers the cards' accessible names (the visible rank stays inside the name, per WCAG 2.5.3 as
    `PlayingCard.svelte` requires), the choosing panel, the messages ("{name} chooses {trump}", Stöck), the round
    breakdown and the rules page's Schieber section.
  - So `cardName`, `suitName`, the rank labels and `suit-text.ts` (which swaps suit words in text for glyphs) take the
    face set. The catalogue gains a second set of suit and rank names per language.
  - A test pins the shapes, as for the French suits. Tests check the accessible name of a Swiss card in every language,
    that a Belote table ignores the setting, and that suit-text puts a bell after "Schellen".
- **Setup sheet.**
  - The card reads "Schieber", with the subtitle "Swiss Jass: 36 cards, push the choice to your partner".
  - There is a "Multipliers" switch.
  - The target picker offers `targetsOf(variant, rules)`.
- **Lobbies, leaderboard and stats** list the variant.
- **The choosing panel** appears for the seat whose turn it is.
  - It shows the four suits, each with its multiplier when multipliers are on (×1, ×2), then Obenabe ×3, Undenufe ×4,
    and, for forehand only, "Schieben".
  - Other players see "{name} is choosing…".
- **The round breakdown** for Schieber shows card points, the last trick, the match bonus, Weis, Stöck, the multiplier
  and the total.
- **The rules page** gets a Schieber section.

### Languages

- **German (`de`)**
  - `src/lib/i18n/de.ts` holds every text of the catalogue in Swiss Standard German: "ss" instead of "ß", with
    Schieber, Weis, Stöck, Obenabe, Undenufe, Puur, Näll, Match, Trumpf and "schieben".
  - The language choice shows it as "Deutsch".
- **Italian (`it`)**: `it.ts`, every text, with the Ticino terms where they exist ("Jass", "schieber", "stöck").
  - The language choice shows it as "Italiano".
- **French**: the Schieber texts use the Swiss French terms: "Chibre" for the game, "annonces" for Weis, "stöck",
  "atout", "chibrer" for schieben. Elsewhere French stays as it is.
- **Dutch, Bulgarian, Armenian, Greek, Croatian**: the new keys, as for earlier stories.
- **Wiring.** `types.ts`, `i18n.svelte.ts`, the language list in Settings, the coverage and message-code tests and their
  fixtures (`message-catalogue.json`, `message-texts-today.json`).
- **Fonts**: none needed (Latin).
- **Layout checks.**
  - The long-text checks of `e2e/extremes.spec.ts` run in German, whose long compound words are the risk.
  - The choosing panel and the Schieber setup sheet join `e2e/key-screens.spec.ts`.
  - The home is photographed in German.
  - A Swiss-faced hand joins the screenshots.

### Docs

- `pages/docs/schieber.html`, with a nav link in every `pages/docs/*.html` and in `index.html`.
- `arena.html`'s variant list.
- The README's Schieber line and its language count (nine).

## Tests

- **Rust, foundation:** as listed under pull request 1.
- **Rust, Schieber**
  - The deal: 9 each, in threes.
  - The first forehand is the holder of the 7 of ♣.
  - Forehand and dealer rotate.
  - Choosing: schieben, a refusal when the partner tries to schieben, every mode.
  - Play:
    - may trump when able to follow;
    - no undertrump, except with only trumps;
    - the Puur exemption;
    - Obenabe and Undenufe follow and win.
  - Points: 157 in every mode; match gives 257.
  - Weis:
    - values;
    - comparison (four Aces beat a sequence of 4, a sequence of 5 beats four Aces, trumps break a tie, Undenufe
      reversed, earlier seat wins);
    - the team of the best Weis scores both partners' Weis;
    - splitting long runs.
  - Stöck: scores, is multiplied, none in Obenabe.
  - Multipliers on and off.
  - Targets per rule set.
  - The Stöck–Weis–Stich end of the match.
  - Bot rounds and matches, with the legality check.
  - The fixture replay, the database code, the table actions and refusals, undo and rematch.
- **Web**
  - The choosing panel, the setup form (multipliers and targets), the round breakdown.
  - The Swiss suit shapes, and the faces setting with its storage key.
  - i18n coverage for `de` and `it`.

## Left to the builder

- The bot thresholds and weights.
- The exact file split (`bidding.rs` or a new module), and the names of the new functions and types.
- The colours of the Swiss suits, within the existing palette and its contrast checks.
- The German and Italian wording, beyond the terms named above.

## Not done

- A native speaker's review of the German and Italian texts and of the Swiss French terms (machine-quality translation
  by the author of this change). The pull request asks for it.
- Claiming mid-deal (PS), Zurückschieben, the large Weis, four 9s, the Undenufe Ace/Six swap, and PS's anticlockwise
  play.
- Hints, the analysis of a round, and a solver-backed Challenging bot for Schieber (the solver is 32-card only).
- Slalom, Gusti, Misère, six-player Schieber, Coiffeur (US-221), Differenzler (US-222).
