# Design: play Coiffeur Jass (Switzerland) (US-221)

Issue: [#514](https://github.com/mederel/beelot/issues/514). Built on Schieber (US-220,
`2026-11-29-schieber-design.md`).

## Intent

Coiffeur ("hairdresser") is the Swiss Jass in which each team plays every contract exactly once and writes the result
in its column of a score slate, as players do at the table. Swiss players should find it in Beelot with the cards, words
and choosing (with the push to the partner) they already know from Schieber, and see the slate fill up deal by deal.

**Goals.** Four-player Coiffeur in two teams with ten contracts; a slate readable on a 375×667 phone; bots that fill
their slate sensibly; the texts in every language Beelot has.

**Non-goals.** Pagat's three-player Coiffeur (individual slates, sticks and potatoes); variants of the slate (the number
of rounds, house contracts, other multiplier tables); Weis and Stöck in Coiffeur; Konter (doubling).

**Anti-goals.** Any change to how Schieber or the other variants play, score or look: their goldens, fixtures,
contract files and screenshots stay as they are.

## Sources and the rule set chosen

- **PC**: [Pagat, Coiffeur](https://pagat.com/jass/coiffeur.html). Its main game is for three players with ten
  contracts; its four-player game has eight contracts (no Slalom, no Gustav) with multipliers ×1 to ×8, and divides the
  points by 10.
- **Schieber's spec** for everything Coiffeur shares with Schieber.

The issue asks for a team slate **and** the ten contracts of PC's three-player game. **The product owner chose (during
this change): four players in two teams, with the ten contracts of the issue, the push to the partner kept, multipliers
×1 to ×10 in the issue's order, and each cell holding the full points times its multiplier.** The rest is the author's
calls (marked "call"), approved by the product owner as a whole.

| Topic | Rule in Beelot | Source |
| --- | --- | --- |
| Players, cards, deal, ranking, card points, play rules | As Schieber: 4 players in 2 partnerships, 36 cards, 9 each in threes; follow or trump, no undertrumping, the Puur exemption; 157 points a deal with the last trick, 257 with a match. | Schieber's spec |
| First forehand, later deals | As Schieber: the holder of the 7 of ♣ is forehand on the first deal; then the forehand of a deal deals the next. Forehand always leads the first trick. | Schieber's spec |
| The ten contracts and multipliers | ♠ (Eicheln) ×1, ♣ (Rosen) ×2, ♦ (Schilten) ×3, ♥ (Schellen) ×4, Obenabe ×5, Undenufe ×6, Slalom ×7, Gustav ×8, Joker 1 ×9, Joker 2 ×10. | The suit order is PC's four-player table (acorns, flowers, shields, bells) with Schieber's suit mapping; the rest follows the issue. Call. |
| Slalom | No trumps. The tricks alternate between the Obenabe order and the Undenufe order; the declarer chooses which comes first. | PC |
| Gustav | No trumps. Tricks 1 to 5 in one order, tricks 6 to 9 in the other; the declarer chooses which comes first. | PC splits its 12 tricks six and six; the 5–4 split of 9 tricks is a call. |
| Joker | The declarer plays any of the eight other contracts (a suit, Obenabe, Undenufe, Slalom or Gustav, with its starting order), chosen before play, and the result goes into that joker's cell at the joker's multiplier. | PC |
| Card points in the no-trump contracts | Slalom and Gustav use Obenabe and Undenufe's points (the 8s count 8), which are the same in both orders: 157 a deal. | PC |
| Choosing | Forehand chooses one of their **team's open cells** (with its play: the start order of Slalom or Gustav, the contract a joker plays), or says "Schieben": their partner must then choose an open cell of the same team. No push back. | PC (a contract once per team); the push is Schieber's, kept by the product owner. |
| A full slate | When forehand's team has filled all ten cells, the choice goes to the next player (the opposing team), who may in turn push to their partner. Forehand still leads. Since forehand moves one seat a deal, the teams choose in turn and each fills ten cells in twenty deals, so this only guards against a broken alternation. | PC ("they pass throughout"). Call. |
| Scoring a deal | Only the team that chose scores: its card points (with the 5 for the last trick, 257 for a match, 0 if it took no trick) **times the cell's multiplier**, written in that cell. The other team's points are not written. | PC (the choosing team writes its points), without PC's division by 10, as the product owner chose. |
| Weis, Stöck | Not played. The announcements switch does not apply to Coiffeur. | PC counts card points only. Call. |
| End of a match | After 20 deals, when both teams have filled their ten cells. No target. The higher total wins; on an exact tie, the team that took the last trick of the last deal. | PC (the totals decide); the tie rule is Schieber's. Call. |

## Design

### The approach

Coiffeur is a new `Variant` that reuses Schieber's choosing and play. The considered alternatives were:

- **A rule set of Schieber** (`schieberRules.coiffeur`): rejected; the issue asks for a variant, and the end of a match,
  the slate and the choosing are different enough that every Schieber code path would grow a branch.
- **New `Trump` modes for Slalom and Gustav**, with every rule function taking the trick number: rejected; it touches
  every Jass rule function and the Belote dispatch.
- **Chosen:** the board keeps a Coiffeur play and works out **each trick's mode** (`Trump::NoTrumps` or
  `Trump::BottomUp`) from the play and the trick number. The Jass rule functions (`jass.rs`) keep taking a `Trump`
  and do not change.

### `beelot-game`

- **`Variant::Coiffeur`** (`"COIFFEUR"` on the wire and in the database): 4 seats, `Jass36`, no hints, no rule set,
  no announcements. It is a Jass variant (`isJass` in the frontend, the Swiss faces, the Jass sort).
- **Contracts.**
  - `CoiffeurCell` names the ten cells (`Spades, Clubs, Diamonds, Hearts, Obenabe, Undenufe, Slalom, Gustav, Joker1,
    Joker2`; wire upper snake case), with `multiplier()` 1 to 10 and `ALL` in slate order.
  - `CoiffeurPlay` is what is played: `Suit(Suit)`, `Obenabe`, `Undenufe`, `Slalom { first: Order }`,
    `Gustav { first: Order }`, where `Order` is `TopDown` or `BottomUp`.
  - A `CoiffeurChoice { cell, play }` is valid when the play matches the cell (the suit cells their suit, Obenabe and
    Undenufe themselves, Slalom and Gustav any start), or the cell is a joker and the play is any play.
- **The slate** is not stored on its own: it is derived from the match's rounds (`RoundSummary` gains
  `coiffeur: Option<CoiffeurChoice>`, serde default). `CoiffeurSlate` (per team, the ten cells, each `None` or its
  score) is built from the rounds by `MatchScore::coiffeur_slate()`, and the choosing phase receives it.
- **Choosing.** Schieber's choosing phase with Coiffeur's choices: the choosing seat is forehand, or the next seat when
  forehand's team's slate is full; it may `ChooseCoiffeur(choice)` or `Schieben`; after a push the partner may only
  choose. A choice of a filled cell, a play that does not match the cell, or a push by the partner is refused with a
  `GameError` (new kinds where none fits).
- **Play.** `GameBoard::from_coiffeur(hands, CoiffeurContract { choice, chooser, pushed }, forehand)` plays with
  `Trumping::Jass`. `trump()` returns the mode of the **current trick**: the suit, `NoTrumps`, `BottomUp`, or for
  Slalom and Gustav the mode of that trick number. No announcements, no belote.
- **Scoring.** `score_coiffeur`: the choosing team's card points plus the last trick (257 with a match, 0 with no trick)
  times the multiplier; the other team scores 0. `RoundSummary.multiplier` is `Some(cell multiplier)`, `pushed` as in
  Schieber.
- **Match.** A Coiffeur `MatchScore` has no target (the lobby and the setup send none; the stored target is 0) and is
  complete after the round that fills the last of the twenty cells. `winner()` is the higher total; on a tie, the team
  of the last trick of the last deal (kept as `decided_winner`).
- **Bots.**
  - **Choosing:** estimate each open cell's play from the hand (Schieber's estimates for suits, Obenabe and Undenufe;
    Slalom and Gustav from both, choosing the better start; a joker as the best play of all), weighted by the multiplier
    and against what the cell is expected to score on an average hand, so that a team does not spend its high cells on
    weak hands. Forehand pushes when no open cell is good enough; the partner always chooses. Thresholds tuned in the
    arena; the numbers are the builder's.
  - **Play:** rule-based on the legal cards, with the current trick's mode. Challenging falls back to rule-based, as
    for Schieber.
  - The bots never choose a filled cell (tested over full matches).
- **Arena:** `--variant coiffeur`. **Fixtures:** `fixtures/deals-coiffeur.jsonl` with its replay test, as for Schieber.

### `beelot-table` and `beelot-server`

- **Actions.** `Action::Schieben` (reused) and a new `Action::ChooseCoiffeur { cell, play }` (camelCase tag
  `chooseCoiffeur`, as the other actions). Refusals with codes: a filled cell, a play that does not fit the cell,
  outside Coiffeur. Undo takes back a card only, as for Schieber; rematch starts a new slate.
- **Messages** (codes, with texts): "{name} chooses {contract}." for the ten cells (with the start order for Slalom and
  Gustav and the played contract for a joker), the push reused from Schieber.
- **Lobby.** Coiffeur has no target and no rule set; the lobby refuses a target for it. Database, statistics,
  leaderboard and the variant lists learn `COIFFEUR`.
- **Snapshot.** `coiffeurSlate` (two teams × ten cells, each its score or null, with the totals and the number of deals
  played of twenty), the chooser and `pushed`, the current play and the mode of the current trick (in `trump`, so the
  existing trick display and the hand sort follow it).

### Frontend

- **Setup.** A "Coiffeur" card ("Swiss Jass: play every contract once and fill your slate"); no target or multiplier
  choice; the summary says "20 deals".
- **The choosing panel** lists the chooser's team's open cells with their multipliers (filled ones shown disabled), then
  "Schieben" for forehand. Slalom and Gustav ask for the start order in a second step; a joker asks for the contract to
  play (the eight others, Slalom and Gustav with their start) in a second step.
- **The slate** is a sheet opened from the score header and shown at the end of each deal and of the match: one row per
  cell (the contract's name in the reader's language and faces, its multiplier), one column per team, the score or a
  dash, the just-filled cell marked, and the totals. It must fit 375 px wide without scrolling sideways, with scores up
  to 2,570 and totals up to five digits.
- **The score header** shows the totals and "Deal n of 20" instead of the target.
- **The round breakdown** shows the contract, the card points, the multiplier and the cell's score.
- **The rules page** gets a Coiffeur section; **lobbies, leaderboard and stats** list the variant.
- **Texts** in every language of the app (en, fr, nl, de, it, bg, hy, el; Croatian keeps its partial locale), through
  `t()`, with no inline style or `{@html}`.
- **Layout checks.** The choosing panel, its second step and the slate join `e2e/key-screens.spec.ts`; the slate with
  the largest numbers in German joins `e2e/extremes.spec.ts`; the slate joins the screenshots.

### Docs

`pages/docs/coiffeur.html` with its nav link in every page and the index, `arena.html`'s list, and the README's line.

## Tests

- **Rust:** the ten multipliers; choice validity (every cell, a joker with each play, a mismatched play refused, a
  filled cell refused, the partner may not push); the chooser when forehand's slate is full; each trick's mode for
  Slalom (both starts) and Gustav (5–4, both starts); scoring (cell score, 257 × multiplier for a match, 0 with no
  trick, the other team 0); the slate derived from the rounds; the match ends after 20 deals and the winner (with the
  tie rule); an old `RoundSummary` reads with `coiffeur: None`; bot matches with the legality check and no filled cell;
  the fixture replay; table actions, refusals, the snapshot's slate, undo and rematch; the database round trip of the
  variant and its rounds.
- **Web:** the choosing panel (open and filled cells, the two second steps, Schieben for forehand only), the slate model
  and component, the setup form, i18n coverage.

## Left to the builder

The bot weights and thresholds; module and type names beyond those above; the slate's visual design within the existing
theme; the wording in each language.

## Not done

Three-player Coiffeur; the slate's variants; Weis and Stöck; Konter; hints and a solver-backed bot (32-card solver); a
native speaker's review of the texts (asked for in the pull request).
