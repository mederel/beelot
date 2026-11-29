# Design: play Schieber Jass (Switzerland) with German and Italian UIs (US-220)

Issue: [#513](https://github.com/mederel/beelot/issues/513). Sibling: US-222 (Differenzler, #515) reuses this story's
36-card Jass deck, trump and card-play rules, and its de/it locales. Sources, read in full during this change:

- **P-S** — [Pagat, Schieber Jass](https://pagat.com/jass/schieber.html): the deal, the schieben auction, the contracts
  and their multipliers, the play, Weis/Stöck, the scoring, the 3000-point game.
- **P-G** — [Pagat, Swiss Jass (general rules)](https://pagat.com/jass/swjass.html): card ranks and values, the
  trick-taking rules incl. the strict undertrumping rule and the Puur exception, the large and small Weis tables,
  Stöck, the Swiss↔French suit correspondence.
- **W** — [Wikipedia, Jack–nine games](https://en.wikipedia.org/wiki/Jack%E2%80%93nine_games) (the issue's third source;
  background on the Jass family's 36-card, jack–nine pack).

## Problem

Beelot plays Belote-family games with a 32-card pack. Schieber Jass, the Swiss national game, needs a 36-card pack
(6 to ace), a schieben auction, Obenabe/Undenufe contracts with multipliers, Weis and Stöck, and a 5-point last trick —
and the UI has no German or Italian.

## The rule set chosen (Pagat's Schieber Jass, P-S + P-G)

The issue names Pagat's Schieber page as the rule set; where sources differ on multipliers, **P-S is the chosen set**.

| Subject | Rule in Beelot |
| --- | --- |
| Players, cards | 4 players in 2 fixed partnerships (seats 0+2, 1+3), the 36 cards: 6, 7, 8, 9, 10, J (Under), Q (Ober), K, A in each of 4 suits. `Rank::Six` is added; `Card::deck()` keeps the 32 Belote cards, `Card::deck36()` the Jass pack. |
| Deal | The player before the dealer cuts; the dealer deals all 36 cards in three packets of 3, starting with the player after them. No card is turned up. Nine tricks, nine cards each. |
| Auction | Forehand (the player after the dealer) either **names a contract** — a trump suit, Obenabe or Undenufe (if the table allows them) — which ends the auction, or **schiebt** (shoves): the partner must then name a contract and may not schieben back. At most two calls; there is no pass and no redeal. The forehand leads the first trick even when the partner declared. |
| Contracts and multipliers | Per P-S: **Clubs and Spades score ×1, Hearts and Diamonds ×2** (P-S: "the black suits score single and the red suits double"; with Swiss faces acorns/roses single, shields/bells double), **Obenabe ×3, Undenufe ×4**. The multiplier applies to everything scored on the deal: trick points, last trick, Weis and Stöck. Obenabe and Undenufe can be switched off at the table (P-S variation: "Some do not allow Obenabe and Undenufe"); suits always can. |
| Card rank and points | Trump suit, high to low: J 20, 9 14, A 11, 10 10, K 4, Q 3, 8/7/6 0. Side suits: A 11, 10 10, K 4, Q 3, J 2, 9/8/7/6 0. **Obenabe**: no trumps, order A K Q J 10 9 8 7 6; **Undenufe**: order reversed 6 7 8 9 10 J Q K A; under both, the **8s count 8 points each** and A 11, 10 10, K 4, Q 3, J 2 — so the pack always holds 152 card points. Last trick: **5 points**. Total 157. |
| Play | Follow the suit led if you can. With a trump contract, a player who can follow may instead play a trump; a player who cannot follow may play any card. **Strict undertrumping** (pure positive game, P-G): once a trump has been played to a non-trump lead, a player holding a non-trump card may not play a lower trump. **Puur exception**: if trumps are led and the player's only trump is the J, they may play any card. No obligation to trump, none to overtrump on a trump lead. Trick won by the highest trump, else the highest card of the suit led. |
| Weis (large Weis, P-G's current table) | Held at the start of play, announced with the first card of the first trick (as Belote's announcements): sequences in one suit 3→20, 4→50, 5→100, 6→150, 7→200, 8→250, 9→300; four of a kind: J→200, 9→150, A/K/Q/10→100 each. With the large Weis the same card may count in both a four and a sequence. Comparison: higher value; at equal value a sequence beats a four; then longer; then higher top card (Weis order A K Q J 10 9 8 7 6 — reversed under Undenufe); then a trump-suit one; then the earlier player to the first trick. Only the partnership with the best single Weis scores, **all** its Weis; the other scores none. |
| Stöck | King and Queen (Ober) of trumps held by one player: 20 points, announced when the second of the two is played (the engine's Belote mechanism), to its holder's team, multiplied by the contract factor. Not a Weis, cannot be beaten by one. |
| Scoring a deal | No made/failed contract (P-S): each team scores **(its card points + 5 for the last trick + 100 if it took all nine tricks + its Stöck + its Weis if it holds the best) × the contract factor**. Both teams score their own points; the two card totals make 157. |
| Match | First team to the target wins: **1000, 1500 or 3000** (P-S plays to 3000; the issue asks for 1000 or 1500 as the setup choice), default **1000**. Same rule as the other variants when both reach it in one deal. |

Not modelled (documented on the rules page): the slate, the 6-player Schieber, the Bergpreis/Schneider, the
Stöck-Weis-Stich claim resolution, the small Weis, four 6s/7s/8s as Weis, 6s worth 11 under Undenufe, slalom.

## How it plugs in

Schieber is a new `Variant::Schieber` (`"SCHIEBER"` on the wire and in the database), 4 seats, `has_hints() == false`
(the hint search plays 32-card Belote). The Obenabe/Undenufe switch is a table setting `obenabeUndenufe` (bool,
default true), carried exactly like `all_trumps` (US-063): lobby field, `Action::Settings`, snapshot, setup sheet.

### `beelot-game`

- `card.rs`: `Rank::Six` (label "6"; `Rank::ALL` keeps 7–A for the Belote pack, a new `Rank::ALL_NINE` adds the 6;
  parsing accepts both); `Trump::Obenabe`, `Trump::Undenufe` (`suit()` → None, so `suit_contract()` is false;
  `Trump::ALL` keeps the six Belote contracts, a `Trump::SCHIEBER` list adds the two); `Variant::Schieber` with
  `seat_count() == 4`, `deck_size() == 36`, `cards_per_hand() == 9`; `Card::deck36()`.
- `deck.rs`: a deck validates as 32 cards without a 6, or 36 with each 6 once (`SIZE` stays 32, `SIZE36 = 36`);
  `Deck::shuffled(rng, size)`; gathering and cutting work for both sizes.
- `rules.rs`: 9-rank orders — trump `[6,7,8,Q,K,10,A,9,J]`, normal `[6,7,8,9,J,Q,K,10,A]`, undenufe reversed
  `[A,K,Q,J,10,9,8,7,6]`; `points` arms for Obenabe/Undenufe (8 = 8, A 11, 10 10, K 4, Q 3, J 2, rest 0) and Six = 0
  under suit contracts; a new `Trumping::Jass` implementing follow-suit-or-trump, the strict undertrumping rule and
  the Puur exception (Obenabe/Undenufe fall out of the existing no-suit-contract path: follow suit, else any card).
- `bidding.rs`: deal packets `[3,3,3]`, no upturned card, 36-card deck; the Schieber auction: `schieben(seat)`
  (records `CallType::Schieben`, obliges the partner, who then may not schieben) and `name_contract(seat, trump)`
  (a suit, or Obenabe/Undenufe when enabled; records `CallType::Trump` with the `Trump`; ends the auction). No pass,
  no redeal, no coinche. `AuctionView` gains `schoben` and `obenabe_undenufe` (serde default). `BiddingState` gains
  `with_obenabe_undenufe(bool)`.
- `board.rs`: `GameBoard::from_schieber(hands, SchieberContract { trump, declarer }, dealer)` — 9 cards each,
  `trumping = Trumping::Jass`, announcements always on (Weis), contract value = the multiplier. The first-card
  declaration check uses `cards_per_hand()`; the last trick adds 5 and `tricks_per_round()` is 9; Stöck rides the
  Belote mechanism (K+Q of trump, 20 on the second card).
- `scoring.rs`: `score_schieber` — per team `(card_points + dix_de_der + capot 100 + belote/stöck + scored
  announcements) × contract_value`; `contract_made` is informational (taker's tricks beat the defence's); capot at
  9 tricks. `RoundSummary.contract_value` carries the multiplier for Schieber too.
- `match_score.rs`: `SCHIEBER_TARGETS = [1000, 1500, 3000]`, default 1000; `targets()` and `MatchScore::to` learn them.
- `announcements.rs`: the large Weis for Schieber (sequence values 20/50/100/150/200/250/300, fours J 200, 9 150,
  A/K/Q/10 100; fours do not consume cards; `SEQUENCE_ORDER` extended to nine ranks, harmless to Belote hands), new
  `AnnouncementKind`s for the longer sequences, and the Schieber comparison above (`best_seat_for` keeps the earliest
  declarer on a tie).
- Bots: `bot::schieber` — the auction picks the strongest contract the hand supports (schieben when the partner's
  hand is unknown and the own hand is weak; when schoben to, name the best contract), the card play is a simple
  rule-based heuristic over the legal cards (lead winners, follow suit, trump only when short, duck under the
  Puur); the sampling bot falls back to it, as for Klaberjass. Arena: `--variant schieber`.
- Tests: `tests/schieber.rs` (deal of 36 in 3×3, the auction: schieben obliges the partner, partner cannot schieben
  back, contract ends it, Obenabe/Undenufe refusals when switched off; play: follow suit, optional trump,
  strict undertrumping, Puur exception; Weis values and best-team scoring; Stöck; scoring incl. multipliers ×1/×2/×3/×4,
  last trick 5, capot 257; targets) and a fixture replay (`fixtures/deals-schieber.jsonl`).

### `beelot-table` and `beelot-server`

- `Lobby` holds `obenabe_undenufe` like `all_trumps`; `Action::Settings`/`Event::SettingsChanged` carry it; `table.deal()`
  passes it to the bidding state. Messages: the auction's opening line, "Schieben!" ("{name} schiebt." / "{name} pushes."),
  the contract calls (suit names, "Obenabe", "Undenufe"), the Weis/Stöck words, and the refusal codes for the setting.
- The variant code `SCHIEBER` joins `db/matches.rs` (`variant_code`/`variant`), the leaderboard's query list, the
  statistics' `by_variant`, matchmaking, the snapshot (`variant`, `obenabeUndenufe`, `schoben` in the auction view,
  the multiplier in the round summary), the contract/golden/message-catalogue fixtures, and the arena.

### Frontend

- Types, setup sheet ("Schieber Jass", targets 1000/1500/3000 default 1000, the Obenabe/Undenufe switch), lobbies,
  leaderboard, stats. The auction sheet offers Schieben and the contracts (four suits labelled with their
  multiplier, Obenabe ×3, Undenufe ×4 when enabled); when schoben to, only the contracts. The round result shows
  the breakdown with the × factor.
- **Card faces**: a second suit-art set — Swiss suits Rosen (♥), Schellen (♦), Eicheln (♣), Schilten (♠) — drawn as
  SVG paths in `suit-shapes.ts`, chosen in the Me tab (a "Card faces" segmented: French / Swiss) and stored under a new
  `beelot.card-face` key. German and Italian suit names switch with the face (de: Kreuz/Karo/Herz/Pik vs
  Rosen/Schellen/Eicheln/Schilten; it: Picche/Quadri/Cuori/Fiori vs Ghiande/Campane/Rose/Scudi; fr keeps its French
  names and gains the Swiss French terms for the Jass words).
- **German (`de`) and Italian (`it`)** locales: full dictionaries (`de.ts`, `it.ts`) with the Swiss terms in German
  (Schieber, Schieben, Weis, Stöck, Obenabe, Undenufe, Rosen/Schellen/Eicheln/Schilten, Trumpf, Puur, Näll) and Italian
  (Schieber, "spingi", Weis, Stöck, Obenabe, Undenufe, Trump = "atout"); both Latin — Geist covers them, no new font.
  Registered in `types.ts`, `i18n.svelte.ts`, the Settings picker, the coverage/message-code tests and their fixtures;
  the layout checks run in German (extremes + a photographed screen).
- Rules page section for Schieber Jass; `pages/docs/schieber-jass.html` listed in the docs navigations and the README
  (now eight UI languages).

## Tests

- Rust: as listed above for `beelot-game`; table tests (a solo match to 1000, schieben flow, the setting's refusals,
  undo/rematch); server contract snapshot, golden, message catalogue, history/statistics with the ninth variant;
  fixture replay.
- Web: setup form, auction sheet (schieben, contracts, multipliers), round breakdown, i18n coverage for de/it, card
  face rendering, layout checks in German.

## Not done

- A native speaker's review of the German/Italian texts and of the Romand terms in French (machine-quality translation
  by the author of this change).
- The slate, Bergpreis/Schneider, Stöck-Weis-Stich, 6-player Schieber, small Weis, four 6s/7s/8s, 11-point 6s under
  Undenufe, slalom (P-S/P-G variations).
- Hints and round analysis for Schieber; a fixture recorded from another program.
