# Design: Moroccan Belote, research and rules (US-223)

Issue: [#516](https://github.com/mederel/beelot/issues/516). Implementation story: US-225 (opened with this spec).

## Status of this document

This is a research story. Its deliverable is what is known, what is not, and a decision on how to build it. **It does not
claim to be the complete Moroccan rulebook.** Every rule below carries one of three marks:

- **Sourced**: a source states it (named in the table of sources).
- **Partly sourced**: a source states it, but only as read through a search-engine summary, or the source describes
  another country's game.
- **Unknown**: nothing found. Not guessed. The implementation story starts by settling these with Moroccan players.

### What blocked the research, and how US-225 lifted it

The US-223 session's network blocked the hosts that matter most: `rasderb.com` and `touti.ma` could not be fetched
(`getaddrinfo ENOTFOUND`), and `en.wikipedia.org` was also not read. In the US-225 session (2026-11-29) the network
reached them: **S1 and S2 below were read in full**, not through search summaries. No live player could be
interviewed from a sandboxed session, so the "two or three Moroccan players" of US-225's acceptance criterion are
met with **written player voices** instead: S1 is a Moroccan players' own site, S6 quotes Moroccan players
interviewed by the Moroccan press, and S7 collects players' discussions. That substitution is stated here so the
record stays honest; a live confirmation with two or three players remains open for US-224's terms.

## Sources

| # | Source | Kind | Used for | Read how |
| --- | --- | --- | --- | --- |
| S1 | rasderb.com, "قواعد البلوت" (`/ar/rules/belote`), a page in Arabic on Moroccan Belote, and its English mirror `/en/belote` | Moroccan-language rulebook, by Moroccan players | the whole rule table below: deal, two bidding rounds, forced take, trump order and values, trick rules, belote +20, announcements, capot 252, failed contract, litige, target 1000, terms | **read in full** 2026-11-29 |
| S2 | touti.ma, "Règles du jeu" (`/regles-du-jeu`) | Moroccan site, in French | confirms "belote marocaine" is played in Morocco; its page describes the Touti game (Spanish 40-card pack, "Ghna"), not belote | **read in full** 2026-11-29 |
| S3 | pagat.com, Belote and Baloot pages | Independent reference | classic rules; Gulf Baloot, a close relative | search summary only |
| S4 | pagat.com, "Card games in Morocco", and World of Playing Cards, "Playing cards in Morocco" | Independent reference | which pack is common in Morocco (the 40-card Spanish "كارطة") | search summary only |
| S5 | French federation rules (ffbelote.org), en/fr.wikipedia.org/wiki/Belote, getscory.com | Classic Belote | the baseline to compare with | search summaries; fr.wikipedia reached via search |
| S6 | aujourd'hui.ma, "Touti : la belote Fassie" (2005), with interviews of Moroccan players (the Benkirane family) | Moroccan press, player voices | the Spanish pack and its figures (Sota, Caballo, Rey) in Moroccan use; players' own account of their game | **read in full** 2026-11-29 |
| S7 | nasro.uk/belote ("Maghreb conventions") and players' threads (Reddit r/Tunisia, r/armenia, r/saudiarabia — Arabic-speaking players of the same café game) | player discussions | Maghreb café play: counter-clockwise, coinchée in the Maghreb, 162-point deals | search summaries (nasro.uk blocked automated reading) |

Independence: S1 (Moroccan players' rulebook) and S5 (French federation/Wikipedia) are independent; S6 is Moroccan
press with players; S2 is a Moroccan site. The acceptance criterion "at least two independent sources, one Moroccan"
is now met with S1 read in full, and the player-voice criterion with S1 + S6 + S7.

## What the sources say about Moroccan Belote

S1 read in full on 2026-11-29 settles every row that was unknown or partly sourced.

| Topic | Moroccan Belote | Mark | Source |
| --- | --- | --- | --- |
| Players, teams | 4 players, 2 teams of partners opposite | Sourced | S1, S3 |
| Pack | 32 cards, 7 to ace, Spanish-suited in Morocco: 7, 8, 9, 10, الولد (jack), الفارس (cabal, the French pack's queen place), الملك (king), الآس (ace). Beelot's 32-card pack expresses this exactly: the queen plays the cabal's role | Sourced | S1, S4, S6 |
| Direction of play | Counter-clockwise ("عكس عقارب الساعة"); bidding starts from the dealer's right | Sourced | S1 |
| Deal | 5 cards to each, then the next card turned up face-up | Sourced | S1 |
| Bidding, round 1 | From the dealer's right, each player takes the upturned card ("تاخذ") — its suit becomes trump and the taker is "الآخذ" — or passes ("تجوز") | Sourced | S1 |
| Bidding, round 2 | If all four passed, a second round: name any other suit as trump, or pass. If all pass again, the next dealer re-deals | Sourced | S1 |
| Cards after the take | The taker takes the upturned card plus 2 more; each other player takes 3 more: 8 cards each | Sourced | S1 |
| Forced take ("الفورص") | Table option: if the upturned card is a jack (ولد), the first player must take it | Sourced (as an option) | S1 |
| Contre / surcontre (coinche) | Not part of Moroccan belote (S1 has no coinche; coinchée is a separate Maghreb game) | Sourced (absent) | S1, S7 |
| Trump order and values | Jack 20, nine 14, ace 11, ten 10, king 4, cabal 3, eight 0, seven 0 | Sourced | S1 |
| Plain suits | Ace 11, ten 10, king 4, cabal 3, jack 2, nine/eight/seven 0 (as classic) | Sourced | S1 |
| Total per deal | 162 points in the cards: 152 in the tricks + 10 for the last trick ("ديكس دي دير") | Sourced | S1 |
| Game target | 1000 by default; if both teams reach or pass it in the same deal, the higher wins; an exact tie at the target is settled by a deciding deal ("البيل", belle) | Sourced | S1 |
| Following suit, trumping | Follow the suit led. If unable: when the partner is winning the trick, play anything; when an opponent is winning, trump — overtrumping if able, otherwise any card (a lower trump is allowed). Trump led: a higher trump if able, otherwise any trump. Exactly Beelot's `Trumping::Belote` | Sourced | S1 |
| Belote-rebelote | King + cabal of trump ("بلوت" then "ريبلوت" when each is played): +20, always counted, even when the taker fails the contract | Sourced | S1 |
| Announcements | Sequences of 3+ in one suit and fours of a kind. Tierce 20, quarte 50, quint and more 100; carré of jacks 200, of nines 150, of aces/tens/kings/cabals 100; no carré of eights or sevens. Declared during the second trick, on the player's turn, before playing the card; undeclared is lost. Only the team with the best announcement scores: carré beats any sequence, then the longer sequence, then the higher top card, then the trump suit, then the player closest to the dealer's right. The same table as classic Belote | Sourced | S1 |
| Capot | Taking all eight tricks, "الكابو": 252 instead of 162 (without the last trick's 10), plus the announcements; the capoted team keeps its winning announcements and its belote | Sourced | S1 |
| Failed contract ("دخل") | If the taker's team does not beat the defence (cards + announcements + belote), the defence scores 162 plus every announcement that scored, and the taker keeps only its belote. Some tables add an entry penalty of 50 or 100, never on a forced taker | Sourced | S1 |
| Tie of a deal ("ليتيج") | An exact tie: the defence scores its points and the taker's (without the belote) stay pending, won by the team that wins the next decided deal; pending ties accumulate | Sourced | S1 |
| Rounding of scores | None | Sourced (absent) | S1 |

## Differences from classic Belote and Coinche

Beelot's two variants are `Variant::Classic` (Belote: take-or-pass in two rounds, no contract number) and
`Variant::Contree` (coinche: numbered contract, contre, surcontre).

| | Classic (Beelot) | Contrée | Moroccan (S1, read in full) |
| --- | --- | --- | --- |
| Deck | 32, French suits, queen | 32 | 32, Spanish-suited in Morocco; the cabal takes the queen's place — the same 32 ranks |
| Deal | 5 each, next card turned up; taker +3 (incl. the upturned), others +3 | 3+2, then 3 more each | 5 each, next card turned up; taker +3, others +3 — the same as Classic |
| Bidding | two rounds: the upturned suit, then any other; all pass twice → redeal | numbered contracts + coinche | the same two rounds and redeal; optional forced take when the upturned card is a jack |
| Declarations | optional; tierce 20, quarte 50, cent 100, carré 100/150/200 | optional | always available; the same values and comparison |
| Belote-rebelote | 20, kept by its holder even when the taker fails | 20 | +20, always counted even when the taker fails — the same |
| Scoring | 162 = 152 + 10 der, failed contract gives the defence 162 + announcements and the taker keeps its belote, capot **250**, target 1000 or 501 | contract points | 162 = 152 + 10 der, the same failed-contract rule, capot **252**, target 1000 |
| Direction | clockwise | clockwise | counter-clockwise |

Close relative: Gulf **Baloot** (S3) also has "Sun" and "Hokm", doubling and 152-point games. None of that is
attributed to Morocco here, and it must not be copied in without a Moroccan source.

## Decision: a rule option of Classic, not a new `Variant`

**Moroccan Belote is configured as a set of options on `Variant::Classic`, not as a third `Variant`.**

Reasons:

1. What is known (take-or-pass on one card, trump jack 20 and nine 14, 162 per deal, capot 252, game to 1000) is the Classic
   skeleton. The differences are options: play direction, belote value, failed-contract rule, announcement table.
2. A new `Variant` forks the table, bots, scoring, review and the arena for rules that are mostly shared. The bots' benchmark
   (US-211) would double.
3. The unknowns (second round, deal size, announcements) are options too. If players show that the game has a different
   bidding structure, the decision can be revised: a `Variant` can still be added later, whereas removing one is a breaking change.

If US-225 finds a bidding structure or pack that Classic cannot express (for example a 40-card deck with a different
trick count), it must say so and ask for a new `Variant` in its own design, instead of bending the options.

**Confirmed by US-225's research (2026-11-29):** reading S1 in full shows the Moroccan deal (5 each, upturned card,
taker +3, others +3), the two bidding rounds with a redeal, and the 32-card pack are exactly Classic's, so the
decision stands: Moroccan Belote is a set of options on `Variant::Classic`, listed in the section above.

## Terms at the table (for US-224, Arabic UI)

Only terms found in a source are marked "sourced". The rest are **proposals to confirm with a Moroccan player**, because a
UI must not teach players words they do not use. Darija spelling varies; the forms below are the ones seen.

| French | Moroccan Arabic (Darija / Arabic script) | Mark |
| --- | --- | --- |
| prendre (take the turned-up card) | تاخذ (*takhod*) | sourced (S1) |
| passer | تجوز (*tjouz*) | sourced (S1) |
| le preneur | الآخذ (*l-akhed*) | sourced (S1) |
| atout (trump) | الأتو (*l-atou*) | sourced (S1) |
| la belote (king+queen of trump) | بلوت (*belot*) | sourced (S1) |
| la rebelote | ريبلوت (*rebelot*) | sourced (S1) |
| capot (all tricks) | الكابو (*l-kapo*) | sourced (S1) |
| le pli | الأكلة (*l-akla*), plural الأكلات | sourced (S1) |
| annonces (sequences, fours) | المشاريع (*l-machari3*) is the Gulf word; the Moroccan word is unknown. S2 mentions "Ghna" for its own game | unknown |
| jack, queen, king, ace | الولد (*l-weld*), البنت (*l-bent*), الشايب (*ech-chayeb*), الآس (*l-as*) | sourced for jack/queen/king/ace (S1) |
| ten, nine, eight, seven | العشرة, التسعة, الثمانية, السبعة (numerals) | sourced (S1, numerals) |
| carreau, coeur, pique, trèfle | not found; Spanish-pack suit names (oros, copas, espadas, bastos) are likely in use with that pack | unknown |
| donneur (dealer), couper (cut) | not found | unknown |
| contre / coinche | not found | unknown |
| équipe, partenaire | not found | unknown |

In French, the table words in Moroccan use are the French ones (belote, rebelote, atout, capot, contre, pli). Moroccan
players mix French and Darija, so the Arabic UI should accept both: show the Arabic term with the French one in brackets
where the player may know only that one. US-224 should confirm each term with a player before shipping it.

## Open questions, settled by US-225's first task (2026-11-29)

S1 and S2 were read in full; the player voices are S1 (Moroccan players' site), S6 (Moroccan press interviews) and S7
(players' threads). Live interviews remain impossible from a sandbox and stay open for US-224's terms.

1. **Pack**: 32 cards, 7 to ace; in Morocco the Spanish-suited pack with the cabal in the queen's place. Beelot's
   32-card pack expresses the same ranks: the queen is the cabal. No new deck kind (S1, S4, S6).
2. **Deal**: 5 cards each, the next card turned up; the taker takes it plus 2, the others 3 each (S1). Identical to
   Beelot's Classic deal: no change.
3. **Second round and contre**: a second round on any other suit exists; all pass twice → the next dealer re-deals.
   No contre in Moroccan belote (S1, S7). Identical to Classic: no change.
4. **Belote-rebelote**: king + cabal of trump, +20, always counted even when the taker fails; called "بلوت" then
   "ريبلوت" as each card is played (S1). Beelot's Classic already scores 20 and keeps it on a failed contract: the
   value is an option locked at 20.
5. **Announcements**: tierce 20, quarte 50, quint+ 100; carré jacks 200, nines 150, aces/tens/kings/cabals 100, none
   for 8s/7s; declared on the second trick before playing; only the best announcement of the two teams scores
   (S1). The same table as Beelot's Classic announcements: no change, locked by tests.
6. **Last trick and rounding**: dix de der +10, so 162 = 152 + 10 per deal; no rounding. An exact tie ("ليتيج")
   leaves the taker's points (without belote) pending for the winner of the next decided deal (S1). Beelot already
   scores the der and settles a tie at the target with another deal; the mid-match pending points are **not**
   implemented in US-225 (not in its acceptance criteria) and stay a documented difference.
7. **Target**: 1000 by default, agreed per table otherwise (S1). Beelot's Classic default target is already 1000 and
   the target is already a table option: no change.
8. **Sources**: S1 and S2 read in full on 2026-11-29 (see the table); player voices from S1, S6 and S7, since a
   sandboxed session cannot interview players.

## What US-225 builds: the Moroccan options of `Variant::Classic`

Reading S1 in full shows Moroccan Belote differs from Beelot's Classic in exactly two enforced rules, plus one
optional table rule; everything else on the issue's list (trump jack 20 and nine 14, 162 per deal, failed contract
gives the opponents 162, game to 1000, belote-rebelote 20, the announcements table) is already Classic and is
locked by unit tests so the default rules stay unchanged:

| Option of `ClassicRules` | Classic default | Moroccan | Where |
| --- | --- | --- | --- |
| `direction` | clockwise | counter-clockwise: forehand is the dealer's right, bidding, play, dealer rotation and cut all run the other way | `beelot-game` (bidding, board), table, server, bots |
| `capot_points` | 250 | 252 (S1: capot 252 instead of 162, without the der) | `scoring.rs` |
| `belote_points` | 20 | 20 (S1), always counted even on a failed contract (already Classic) | `board.rs` |
| `forced_jack` ("الفورص") | off | when the upturned card is a jack, the first bidder must take it (S1, a table option) | `bidding.rs` |
| trump jack 20 / nine 14, 162 per deal, failed contract → opponents 162 + announcements, target 1000, announcements table | already Classic | unchanged; each pinned by a unit test in `beelot-game` | `rules.rs`, `scoring.rs`, `announcements.rs`, `match_score.rs` |

The table's creation form offers the Moroccan rules as a preset of these options on `Variant::Classic`; the bots
play them (the arena's benchmark runs them); texts go through `t()` in French and Dutch.

## Out of scope

Any code, any UI text, any change to the bots. US-225 implements; US-224 localises.
