# Design: play Pilotta (Cyprus) and Vida (Greece) with a Greek UI (US-217)

Issue: [#510](https://github.com/mederel/beelot/issues/510).

## Problem

Pilotta ("Πιλόττα") is the Belote of Cyprus, and Vida ("Βίδα") its Greek cousin: the 32 cards and card points of
Belote, an auction of bids in tens of points (80, 90, …) naming the trump suit, a double that closes the auction, the
King and Queen of trumps called "Pilotta" and "Re-Pilotta", and a score kept in tens to 351. Beelot cannot play them, and
its UI has no Greek.

## Sources and the rule set chosen

- **W** — [Wikipedia, Pilotta](https://en.wikipedia.org/wiki/Pilotta) (rev. 1343386366): the deal, the bidding, the
  play, the declarations and their values, the targets (351 usually; 151, 251 or 400).
- **P** — [pilotta.com.cy, academy](https://pilotta.com.cy/academy): a vendor's rules, in tens: card points, the
  scoring, double ("Κλειστό") ×2 and redouble ("Ανοιχτό") ×4, capot 25 for 16, reverse capot, the "Pilotta" and
  "Re-Pilotta" calls, targets 101 to 401, 351 by default.
- **EP** — [Greek Wikipedia, Πιλόττα](https://el.wikipedia.org/wiki/Πιλόττα): the auction, the play, the declarations'
  order and ties, the rounding to tens, the formula of a made and a failed contract, the capot (250).
- **EV** — [Greek Wikipedia, Βίδα (παιχνίδι)](https://el.wikipedia.org/wiki/Βίδα_(παιχνίδι)) and **B**, the Thessaloniki
  rules it links ([civil2006.blogspot.com](http://civil2006.blogspot.com/2006/12/blog-post_12.html)): Vida, "similar to
  the Cypriot Pilotta", with its doubling ladder.

P, the issue's source, is a vendor's site; W, EP and EV/B are independent of it and agree with it on the cards, the
points, the bids, the declarations and the calls. Where they differ, EP wins on the scoring (it gives the formula P
leaves ambiguous) and P on the units (tens) and targets. **A native speaker should review the rules and the Greek
texts** (see "Not done").

The product owner chose, when asked during this change: only the team holding the best declaration scores, and an
unresolved tie cancels both (P, EP, B); a contract is made only when the takers reach the bid **and** beat the defence
(EP, B); a reverse capot wins the match at once (P); the targets are 101 to 401 by fifties, 351 by default.

| Topic | Rule in Beelot | Sources |
| --- | --- | --- |
| Players, cards | 4 players in 2 partnerships, the 32 cards from 7 to ace. | all |
| Deal | The player before the dealer cuts; the dealer deals 3, 2, 3 cards to each player. Every card is dealt before the auction; none is turned up. | W, EP (3-2-3); B deals one at a time (same hands, not modelled). |
| Card order, points | Trumps: J 20, 9 14, A 11, 10 10, K 4, Q 3, 8, 7. Plain suits: A 11, 10 10, K 4, Q 3, J 2, 9, 8, 7. 152 in the cards, 10 for the last trick: 162. | P, EP, W (order). |
| Bids | From the player after the dealer, each player in turn bids or passes, or says double (below). A bid is a number of tens from **8 to 25** and a suit: it promises at least number × 10 points. A bid must carry a higher number than the last; a player may raise their partner; a pass does not stop a player bidding later. No no-trumps, no all-trumps. | W, P, EP, B (80 and up by 10, suits only); the cap of 25 (the capot's 250) is Beelot's: no source gives one. |
| End of the auction | Three passes after a bid end it; the highest bid is the contract. If all four pass without a bid, the cards are gathered and the next player deals. | EP, B (three passes); the redeal is Beelot's (no source). |
| Double (Pilotta) | An opponent of the highest bidder may say **double** ("Κλειστό", closed) on their turn: the bidding stops. Then the bidding team, in turn, may **redouble** ("Ανοιχτό") or pass; a redouble or two passes end the auction. | P. |
| Doubling ladder (Vida option) | The table may play the **Vida** rules: the double is "βίδα", the redouble "κόντρα βίδα", and the ladder goes on: after a κόντρα βίδα the defence may say "τρίτη βίδα" (third), then the takers "τέταρτη βίδα" (fourth), which ends the auction. Each step is answered by the other team in turn; two passes end it. | EV, B. |
| Play | Follow the suit led; a player who cannot follow must trump, and overtrump if possible, **even over their partner**; when trumps are led, a player must play a higher trump if they can. A player who cannot overtrump plays a lower trump; one with no trump plays any card. | P ("even over your own partner"), EP, B. It is Klaverjas Rotterdams' rule (US-214). |
| Lead | The player after the dealer leads the first trick; the winner of a trick leads the next. | EP, B ("right of the dealer", who speaks first; W's "first bidder" is read the same way). |
| Declarations | When the table plays with announcements (on by default): three in sequence 20 ("τιέρτσα"), four 50 ("πενήντα"), five or more 100 ("εκατό"); four of a kind: J 200, 9 150, A, 10, K, Q 100 (eights and sevens nothing). Declared with the first card, shown after the first trick. | P, EP, W, B. |
| Which declarations score | Only the team holding the strongest declaration scores, every one of both partners'. Strongest: the higher value; at an equal value, four of a kind beats a sequence; then the higher top card; then a declaration in trumps. When the two strongest are still equal (neither in trumps), **no declaration scores**. | P, EP, B ("δεν μετράει καθόλου αέρας"); four of a kind before a sequence of 100 is Beelot's (as Bazar Blot). |
| Pilotta | The King and Queen of trumps held by one player: 20 points, called "Pilotta" with the first card and "Re-Pilotta" with the second. It always stays with its team and counts for the bid, except under a double, where the winner of the deal takes everything. | P (calls, "always counts"), EP, EV (the double). |
| Making the bid | The takers' raw points (card points, last trick, scored declarations and Pilotta) must reach bid × 10 **and** be more than the defence's (counted the same way). Checked before rounding. A team taking every trick counts 250 for its cards. | EP, B (both conditions, before rounding); EP (250). |
| Rounding to tens | A team's card points and last trick are counted in tens: a last digit 1 to 5 rounds down, 7 to 9 up; at 6 (both teams end in 6) the team holding the Jack of trumps in its tricks rounds up and the other down. The two always make 16. | EP, B (to the nearest ten; the 6 rule). |
| Score of a deal | In tens. **Made**: the takers score the bid + their rounded points + their scored declarations + their Pilotta; the defence its rounded points + its declarations + its Pilotta. **Failed**: the takers score their Pilotta only; the defence the bid + 16 + every scored declaration + its Pilotta. **Doubled** (any step): the winner of the deal (the takers when made, the defence when failed) scores bid × multiplier + 16 + every scored declaration and Pilotta; the loser nothing. The multiplier is 2, 4, 6 and 8 for double, redouble, third and fourth (Pilotta stops at 4). **Capot**: 25 replaces the team's rounded points (or the 16), the other team has none. | EP (formulas), P (×2, ×4, "the losing side scores nothing", 25), EV/B (×6, ×8). |
| Reverse capot | When the defence takes every trick, the deal is scored as failed and the defence **wins the match** at once. | P. |
| Match | Played to **101, 151, 201, 251, 301, 351 or 401** (default 351), chosen at the table; the first team to reach the target wins; when both reach it in the same deal the higher score wins, an exact tie plays another deal. | P (101–401, 351), W (351). |

### Vida

Vida differs from Pilotta by its doubling ladder (above), which Beelot offers as the table's **Vida rules** option. The
other differences the sources give are not modelled, and the rules page says so:

- EV has the play go clockwise ("δεξιόστροφα"), B counter-clockwise like Pilotta: Beelot plays every variant in one
  direction.
- EV and B name a common house rule where the takers need only reach their bid, and "open vida" (seven cards each, four
  face up for the taker): not offered.
- EV and B play to "more than 3550 points", two wins making a match, in raw points: not verified against a second
  source; Beelot keeps Pilotta's targets in tens.

## How it plugs in

Pilotta is a new `Variant::Pilotta` (`"PILOTTA"` on the wire and in the database), "Pilotta" in every language. The
Vida option is `PilottaRules { Pilotta, Vida }` (`"PILOTTA"`, `"VIDA"`), carried like `KlaverjasRules` (US-214): a table
setting chosen at the setup sheet and the lobby, sent in the snapshot. Scores of the match are in tens, as in Bazar Blot.

### `beelot-game`

- `card.rs`: the variant, 4 seats, `has_hints() == false` (the hints score Belote, not tens); `PilottaRules`.
- `bidding.rs`: the 3-2-3 deal; Pilotta bids (8..=25 in a suit, a higher number than the last); `coinche` is the
  double; the doubling level (`doublings`, 0 to 4) climbs with `recontra`, which in Pilotta is the next step of the
  ladder: the takers answer odd levels, the defence even ones, up to 2 (Pilotta) or 4 (Vida); the step that reaches the
  maximum ends the auction, two passes after any step end it. `AuctionView` gains `doublings` (serde default 0).
  `GameBoard::from_pilotta(hands, PilottaContract { trump, declarer, bid, doublings }, dealer, announcements)` plays
  with `Trumping::Rotterdams`.
- `announcements.rs`: `best_seat_for(Pilotta, …)` with four of a kind before a sequence of the same value and **no
  seat** when the two strongest tie outside trumps; the Belote values otherwise.
- `scoring.rs`: `score_pilotta` with `pilotta_tens` (the rounding above) and the formulas; `Totals` and `RoundSummary`
  gain `doublings` (serde default 0; `coinched` and `recontra` stay set for levels 1 and 2 so the history and the UI
  read them), `Totals` gains whether North–South hold the Jack of trumps in their tricks. `RoundSummary` gains
  `ends_match` (serde default false) for the reverse capot. `*_awarded` and `*_bid` are in tens.
- `match_score.rs`: `targets(variant) -> &'static [i32]` (`PILOTTA_TARGETS`), `default_target(Pilotta) == 351`,
  `MatchScore::to` accepts every list; `record_summary` ends the match for the team of a round that `ends_match`.
- Bots (`rule_based.rs`): the Bazar Blot estimate over the four suits (no no-trumps), the partner raise, the double when
  the Contrée coinche test holds against bid × 10, the next step of the ladder when the team's estimate beats the bid by
  20 points (takers) or the double test still holds (defence). Card play is Contrée's, from the engine's legal cards.
- Arena: `--variant pilotta`.
- Fixtures: `fixtures/deals-pilotta.jsonl`, recorded with the rule-based bots by an ignored `record` test, and a replay
  test, as for Bazar Blot. Hand-worked deals in `tests/pilotta.rs` check the scoring.

### `beelot-table` and `beelot-server`

- `Action::Recontra` serves every step of the ladder; refusals as Bazar Blot's. Messages: "Pilotta! (…)" — "{name}
  declares Pilotta." / "{name} declares Re-Pilotta: 20 bonus points." — and the double's words per rule set:
  "Double!", "Redouble!" (Pilotta), "Vida!", "Kontra vida!", "Third vida!", "Fourth vida!" (Vida), and the auction's
  opening line.
- The lobby checks the target against `targets(variant)` and stores the rule set like Klaverjas's; the database code,
  statistics, leaderboard and the tests that list the variants learn `PILOTTA`. The snapshot gains `pilottaRules` and
  `doublings`.

## Frontend

- Types, setup sheet ("Pilotta", subtitle "Cypriot rules: bid tens of points, double and the Pilotta"), the rule set
  picker (Pilotta (Cyprus) / Vida (Greece)), lobbies, leaderboard, stats. The target picker offers `targetsOf(variant)`.
- The auction sheet: the numbers 8 to 25 in three rows of six, the four suits, "Double" or "Vida" and the next step's
  name; after a double the panel shows only the reason, Pass and the next step.
- The round breakdown for Pilotta, in tens, as Bazar Blot's, with the rounding and the doubling level.
- The rules page has a Pilotta section with the Vida differences. `pages/docs/pilotta.html`, listed in the docs
  navigations and the README (seven languages).

### Greek (`el`)

- `src/lib/i18n/el.ts`, every text of the catalogue in Greek (monotonic); `el` in the language choice ("Ελληνικά"), in
  `types.ts`, `i18n.svelte.ts`, the coverage and message-code tests and their fixtures. Suits: κούπα ♥, καρό ♦, σπαθί ♣,
  μπαστούνι ♠; cards: Άσος, Ρήγας, Ντάμα, Βαλές; trumps "ατού" (κόζι), pass "πάσο", capot "καπό".
- Fonts: Geist and Bricolage have no Greek glyphs. Noto Sans's Greek subset (`@fontsource-variable/noto-sans`, SIL OFL,
  served by the site) joins both stacks as "Noto Sans Greek" with the Greek `unicode-range`, so no other page downloads
  it. The Armenian font test becomes a test for every language with its own script.
- Layout checks: the long-text checks of `e2e/extremes.spec.ts` run in Greek too, the setup sheet with Pilotta chosen
  joins `e2e/key-screens.spec.ts`, the home is photographed in Greek.

## Tests

- Rust: the deal; the auction (range, higher numbers only, three passes, four passes redeal, double by the defence only,
  the ladder's turns and its end at 2 or 4); declarations (a tie outside trumps cancels, a trump one wins); the rounding
  (5 down, 7 up, the 6 to the Jack of trumps); scoring (made, failed because the defence has more, doubled made and
  failed, Vida ×6 and ×8, capot, reverse capot ending the match, Pilotta kept); the play (overtrump over a partner);
  targets; bot rounds and matches with the legality check; the fixture replay; the database code.
- Web: setup form, auction sheet, round breakdown, i18n coverage for `el`, the font range test.

## Not done

- A native speaker's review of the rules and the Greek texts (machine-quality translation by the author of this change).
- Vida's clockwise play, its "bid only" house rule, "open vida" and its 3550-point match of two wins.
- The hints and the analysis of a round for Pilotta; a fixture recorded from another program.
- "Pilotta Palaristi" (W) and Bourlot (out of scope in the issue).
