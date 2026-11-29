# Design: play Differenzler Jass (Switzerland) (US-222)

Issue: [#515](https://github.com/mederel/beelot/issues/515). Built on Schieber (US-220,
`2026-11-29-schieber-design.md`) for the cards and the Jass play.

## Intent

Differenzler is the individual Swiss Jass: each player announces the card points they expect to take, and pays the
difference between that announcement and what they took. A Swiss Jass player should find it in Beelot with the cards
and words they know from Schieber, alone against two or three others, and see at any moment what each player announced,
has taken and has paid.

**Goals.** Three- and four-player Differenzler, everyone for themselves, 36 cards; bots that announce and then play to
their announcement; the three-seat table, the 12-card hand and the individual scores readable on a 375×667 phone; the
finished match in a signed-in player's history; the texts in every language Beelot has.

**Non-goals.** Rating and leaderboard for Differenzler (chosen by the product owner: history only); Pagat's variants
(hidden announcements, the bonus for an exact announcement, Stöck, the dealer's deduction, the second cut); Weis; money
or stakes; other individual Jass games; hints and the round analysis.

**Anti-goals.** Any change to how the other variants play, score, rate or look: their goldens, fixtures, contract files
and screenshots stay as they are. (The setup, public and history screens that list the variants gain one entry.)

## Sources and the rule set chosen

- **PD**: [Pagat, Differenzler](https://pagat.com/jass/differenzler.html). The
  [RulesPal page](https://rulespal.com/differenzler/rulebook) the issue also names is nearly the same text, so it
  confirms nothing independently.
- **Schieber's spec** for the ranking, card points and the Jass play rules.

The product owner chose during this change: the finished match is saved to the history with each player's points and
place, with no rating; and approved the author's calls below (marked "call") as proposed in the conversation.

| Topic | Rule in Beelot | Source |
| --- | --- | --- |
| Players | 3 or 4, each for themselves. Chosen when the table is set up; 4 unless chosen otherwise. | PD; the default is a call. |
| Cards, ranking, card points | As Schieber's trump contracts: 36 cards; 157 points a deal with the last trick. | PD |
| Deal | The whole deck in threes: 9 cards each for four players, 12 for three. The dealer is served last. | PD |
| Trump | The suit of the deck's bottom card once cut, which is the dealer's last card. Every player sees it from the deal until the first card is led; the suit stays shown for the whole round. | PD |
| The 6 of trumps | No exchange for the trump card. | PD |
| Direction, first dealer, later deals | Play goes in Beelot's one direction (PD's is anticlockwise). The table draws the first dealer; the deal then passes to the next player. The player after the dealer announces first and leads the first trick. The 7 of clubs plays no part. | PD for who speaks and leads; the direction is as for Schieber. |
| Gathering and cutting | As in every Beelot variant (US-085): the tricks are gathered and cut, not shuffled. Players' piles are stacked in seat order. | Beelot. Call. |
| Announcements | Once, in turn, dealer last: any whole number from 0 to 157. Open: everyone sees each one as it is made. No constraint on the sum. | PD |
| Following and trumping | As Schieber: follow suit or trump; if unable to follow, any card; the Puur need not be played on a trump lead when it is the only trump. | PD |
| Undertrumping | When a plain suit is led and trumped, a lower trump may be played only by a player holding no card of the suit led. **This differs from Schieber**, which also forbids it to a player holding any other non-trump card. | PD |
| Next leads | The winner of a trick leads the next. | Jass |
| Weis, Stöck, match | None. Taking every trick is worth 157, no bonus. | PD's traditional form |
| Penalty | Each player's penalty for the deal is the absolute difference between the announcement and the card points taken (with 5 for the last trick). | PD |
| End of a match | After 12 deals, so that three or four players deal equally often. No target. | PD asks for a multiple of the player count; 12 is a call. |
| Places | Lowest total first. A tie goes to the lower penalty on the last deal, then to the player who comes first in seat order after the last dealer. | Call: PD gives no tie rule. |

## Approaches

The match score, the round results, the history tables and the screens all assume North–South against East–West.

- **A. Individual scoring beside the team code** (chosen). Rounds gain an optional Differenzler record, as Coiffeur
  added its cell; the match derives each seat's total from the records and names places. Other games stay as they are.
  The cost: each place that assumes a winning team needs an explicit individual case.
- **B. Replace teams with a general list of sides.** Cleaner, and ready for other individual games; but it rewrites
  some 450 references, the saved data and the browser's data format, with a risk to every current game.
- **C. A separate Differenzler engine, table logic and screen.** Existing games barely touched; but lobbies, bots'
  turns, reconnecting and the table layout would be duplicated and drift apart.

The product owner picked A: Differenzler is the only individual game in scope.

## Design

### Two pull requests

1. **Foundation** (behaviour-neutral): a seat count of three at a table, the individual match score and its places, and
   their storage in the history. No variant uses it yet, so no screen changes; unit and database tests cover it.
2. **Differenzler**: the variant, rules, bots, table, screens, texts and documentation. `Closes #515`.

### `beelot-game`

- **`Variant::Differenzler`** (`"DIFFERENZLER"` on the wire and in the database), a 36-card Jass variant with no hints
  and no announcements.
- **Jass is split from choosing.** Today `deck_kind()`, and through it `ranking()`, follow `chooses_by_push()`. A new
  `Variant::is_jass()` (Schieber, Coiffeur, Differenzler) gives the deck, ranking, faces and sort; `chooses_by_push()`
  keeps the choosing and the 7-of-clubs first forehand, for Schieber and Coiffeur only. The frontend's `isJass` follows
  the same split.
- **Naming.** "Announcements" already means Weis and declarations in the code, so what a Differenzler player announces
  is a **prediction** in types, fields and message codes. The texts players read say what each language calls it.
- **Player count.** `Variant::seat_count()` is today fixed per variant. Differenzler's is a table setting
  (`differenzler_players`, 3 or 4, serde default 4). `Lobby`, `BiddingState` and `GameBoard` each carry the seat count
  explicitly, and every use for a table, deal, board or turn order reads it. `bidding.rs` has many `% 4`, and
  `table.rs`, `registry.rs`, `published.rs`, `task.rs` and `snapshot.rs` have `0..4` and four-element arrays: each one
  on a path Differenzler runs through must respect the count. In the frontend the count comes from the snapshot, not
  from `seatCountOf(variant)` alone, and the placement and open-hands arithmetic follows it. Seats keep play order 0 to
  `n - 1`. Guard: whole three-player matches of random legal moves, from deal to match end, asserting 12 cards each, 12
  tricks, and that a fourth seat never exists or acts.
- **Predicting.** A phase before play, in the place of the auction: the active seat `Predict`s 0 to 157; anything else,
  or out of turn, is refused with a `GameError`. After the last one the board starts.
- **Gathering.** The saved `Deck` and `DealSummary` keep their fields. Individual piles are a new `Gathering` kind with
  the two team pile sizes 0, so saved tables still read.
- **Play.** A Jass board with the trump suit and the undertrumping rule above, as a trumping rule of its own. The board
  counts card points and tricks **per seat**.
- **Scoring.** `RoundSummary` gains `differenzler: Option<DifferenzlerRound>` (serde default): predictions and card
  points per seat, and the dealer. Penalties are derived. The team fields of the result are 0 and mean nothing; code
  that reads them must check for the record first.
- **Match.** Totals per seat are derived from the rounds. The match is complete after 12 deals, has no target (stored
  as 0), and has no winning team: `winner()` is `None`, and `standings()` gives the seats in place order. Every caller
  that takes a complete match to have a winning team is revisited.
- **Bots.**
  - **Announcing:** estimate the card points the hand will take from the trumps, aces and long suits, for the player
    count.
  - **Playing:** while short of the announcement, take valuable tricks with the cheapest winning card; once at or past
    it, duck and shed high cards and points. Challenging falls back to rule-based, as for Schieber. Bots use only what
    a player sees: no other hands.
  - The arena (`--variant differenzler`, three and four players) must show a clearly lower mean penalty than a bot that
    announces the average and plays at random. Weights are the builder's.
  - Fixtures `fixtures/deals-differenzler.jsonl`, with both player counts, and a replay test.

### `beelot-table` and `beelot-server`

- **Lobby.** The player count, shown and changeable by the owner while waiting; reducing it to 3 is refused while four
  are seated. No target, rule switches, or partnership wording. Rematch keeps the count and starts new totals.
- **Actions.** `Action::Predict { points }` (tag `predict`), refusals with codes. Undo takes back a card only.
- **Messages** (codes with texts): "{name} announces {points} points.", the trump card, each player's result of a deal,
  and the final places. No team wording in a Differenzler match.
- **Public tables.** Offered, for four players only (a public table takes no settings today). Call.
- **Never rated.** `is_rated()` would accept an all-human public Differenzler match (public, no bots, full seats) and
  rate it by team parity. It must exclude the variant explicitly, with a database test showing that no rating changes.
  The leaderboard does not list the variant.
- **Snapshot.** Per seat: prediction, points taken this round, penalty total; the trump card while it is exposed; the
  deal of 12; at the end, the places.
- **History.** A migration adds each seat's score and place to `match_seat`, a table of each round's announcement and
  points per seat, and lets the team columns (`winning_team`, the two team scores' meaning, `match_seat.team`,
  `match_round.declaring_team`) be empty for individual matches. A signed-in player's history shows their place and
  the players' totals. Statistics count the match as played, and as won for first place; team contracts, coinches,
  capots and belotes do not count it. The privacy export carries the same data. Tables saved through a restart replay. Every reader of the columns that
  become empty (`StoredMatch.winning_team` and its row mapping, `statistics.rs`, `export.rs`, `rated.rs`) gets the
  individual case, and so does the seat's team name in the snapshot (`Team::of(seat).display_name()`).

### Frontend

- **Setup.** A "Differenzler" card ("Swiss Jass for yourself: announce your points and hit them") and a 3 or 4 players
  choice; no target; the summary says "12 deals". Three seat names for three players.
- **Table.** Three players sit at the bottom (the viewer), left and right. The Swiss faces and the Jass sort.
- **Prediction panel.** The player's hand stays visible with the trump card; a number from 0 to 157 set with large
  step buttons (±1, ±10) and a field, then confirm. Earlier announcements show at their seats.
- **During play.** Each seat shows points taken / predicted. The trick counter, today "Trick {0} / 8", gives the
  round's number of tricks: 9 or 12.
- **Score header and round result.** One row per player: the deal's announcement, points, penalty, and total; "Deal n of
  12". The match end ranks the players. The round review is not offered.
- **Partners elsewhere.** The home screen's resume card (yours against theirs), the goals and streaks (a win is first
  place), bot lines, reactions, celebrations and moments get an individual case or stay silent: none speaks of a partner
  or a team in a Differenzler match.
- **History, statistics, public and rules pages** list the variant.
- **Texts** in en, fr, nl, de, it, bg, hy and el (Croatian keeps its partial locale), through `t()`; no inline style or
  `{@html}`. The issue names five languages; all of them, as every story does.
- **Layout checks.** The setup choice, prediction panel, three-seat table with 12 cards (320×568 included), round
  result and match end in `e2e/key-screens.spec.ts`; long names and totals in `e2e/extremes.spec.ts`; screenshots.

### Docs

`pages/docs/differenzler.html` with its nav link in every page and the index, `arena.html`'s list, and the README.

## Tests

- **Rust:** the deal for 3 and 4; the trump from the dealer's last card; prediction order and refusals; legal cards,
  with the undertrumping difference from Schieber both ways and the Puur; per-seat points adding to 157; penalties; the
  12-deal end, places and both tie steps; an old `RoundSummary` and saved table read; bot matches with the legality
  check; fixtures; table actions, lobby count, snapshot, undo, rematch; the database round trip of an individual match
  beside a team match, statistics, export, and no rating.
- **Web:** the setup, prediction panel, score header, round result, match end and history models and components; i18n
  coverage.

## Left to the builder

Bot weights; module and type names beyond those above; the migration's exact columns; how the dealing animation shows
twelve cards; visual design within the existing theme; the wording in each language.

## Not done

Ratings and leaderboard; the variants of PD; a solver-backed bot; a native speaker's review of the texts (asked for in
the pull request).
