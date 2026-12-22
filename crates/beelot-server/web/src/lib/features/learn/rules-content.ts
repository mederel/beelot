// The rules of each of the eleven variants (US-275): the sections a variant's page shows and the order of its cards. The texts
// are keys of the dictionaries. Pure, so that the page, the table's help and the search read the same content.
import type { Variant } from "$lib/api/types";
import { VARIANT_CATALOG, type VariantEntry } from "$lib/models/variant-catalog";

const CLASSIC_LEAD = "Classic suit-trump Belote, played to 1,000 points. Tout-Atout and Sans-Atout are not part of this variant.";
const DEAL = "Each player receives five cards and one card is turned face up. First, accept that suit or pass. After all pass, choose another suit; a second all-pass redeals.";
const ANNOUNCE =
  "Declare tierce (three cards in a row, 20), cinquante (four, 50), cent (five or more, 100) and carrés (jacks 200, nines 150, aces, tens, kings or queens 100) when you play your first card. Sequences follow 7, 8, 9, 10, jack, queen, king, ace in one suit; a card counts once, carrés first. Only the team with the best announcement scores, and it scores all of its own: the higher value wins, then the longer run, then the higher card, then trump, then whoever declared first. Belote and announcements count towards the contract.";
const PLAY = "Follow the lead suit when possible. If void and an opponent wins, trump and overtrump when able. If your partner wins, you may discard.";
const SCORE_POINTS =
  "Card points total 162, including 10 points for the last trick (Dix de der). King and queen of trump declare Belote/Rebelote for 20 points. The declaring team must score more than its opponents, counting Belote and announcements.";
const SCORE_CAPOT =
  "A team that takes every trick makes a capot and scores 250 instead of 162. In Contrée, the bid is added to the team that wins the contract: the bidders if they make it, their opponents if they fail.";
const SCORE_TARGET =
  "The first team to reach the match target (1,000 points in Classic Belote and 2,000 in Contrée, unless the players choose 500, 1,000, 1,500 or 2,000) wins the match. When both teams reach it in the same round, the higher score wins; an exact tie is settled by another round.";
const CONTREE =
  "All eight cards are dealt before an auction from 80 to 160, in steps of 10. Each call names a trump suit and must raise the current contract. Three passes after a bid close the auction. An opponent may coinche, doubling the round score; Belote/Rebelote remains active.";
const BELA_DEAL =
  "Bela, as played in Croatia, Bosnia and Serbia, deals six cards to each player. Starting left of the dealer, each player names the trump suit or says dalje (pass); the first to name a suit calls it and two more cards are dealt to everyone. The dealer may not pass.";
const BELA_SCORE =
  "Declarations (zvanje) are always played, with the same values as the announcements above, and the king and queen of trumps are the bela, 20 points. The calling team must score more than its opponents, or it is pad: the opponents score all 162 points and every declaration. A team that takes all eight tricks makes štiglja and scores 252. Bela is played to 1,000 points by default.";
const BULGARIAN =
  "Bulgarian Belot (bridge-belote) is bid in ranked games: clubs, diamonds, hearts, spades, no trumps, then all trumps. Each bid must outrank the last, and three passes after a bid close the auction. There is no coinche. The declaring team must score more than its opponents; if it does not, it is inside: its opponents score every point of the round.";
const TOUT_BIDS =
  "Besides the four suits, a Contrée bid can name sans-atout (no trumps) or tout-atout (all trumps) when the table plays them. A bid must be higher in value whatever the contract. Nothing is cut in either contract: follow the lead suit when you can, otherwise play any card. In tout-atout you must also beat the winning card when you can.";
const SANS =
  "Sans-atout card points: Ace 19, 10 10, King 4, Queen 3, Jack 2, 9, 8 and 7 0. Order: ace, 10, king, queen, jack, 9, 8, 7. The cards total 162 with the 10 points for the last trick (Dix de der).";
const TOUT =
  "Tout-atout card points: Jack 13, 9 9, Ace 6, 10 5, King 3, Queen 2, 8 and 7 0. Order in every suit: jack, 9, ace, 10, king, queen, 8, 7. The cards total 162 with the 10 points for the last trick (Dix de der).";
const TOUT_BELOTE =
  "In tout-atout, Belote/Rebelote can be declared in every suit; sans-atout has none. Sans-atout carrés score aces 200, tens 150, and kings, queens, jacks or nines 100.";
const KLABERJASS =
  "Two players, six cards each and one card turned up: take its suit or pass, then name another suit or pass. Each player then receives three more cards and nine tricks are played. Follow the suit, otherwise you must trump, and beat the winning trump when you can. The last trick is worth 10 points and Belote 20. The player who named the trump must score more than the other, or the other player scores 162. The match is played to 500 points.";
const KLAVERJAS_DEAL =
  "Klaverjas, as played in Amsterdam, deals eight cards to each player and turns none up. Starting left of the dealer, each player plays, naming the trump suit, or passes; the first to name a suit plays for their team. When the other three have passed, the dealer must play. Follow the suit; otherwise, unless your partner is winning the trick, you must trump and beat the winning trump when you can. You may not undertrump while you hold a card of another suit.";
const ROTTERDAM =
  "With the Rotterdam rules, chosen when the table is set up, a player who cannot follow must trump even when their partner is winning the trick, and beat the highest trump when they can; they still may not undertrump while they hold a card of another suit. The scoring is the same as in Amsterdam.";
const ROEM =
  "Roem is counted in each trick, for the team that wins it: three cards in sequence 20, four 50, four of a kind 100 (four jacks 200), and the king and queen of trumps (stuk) 20. The playing team must score more than half of all the points, roem included, or it is nat: it scores nothing and the opponents score 162 and all the roem. Taking every trick is pit, 100 roem extra. Klaverjas is played to 1,500 points by default.";
const BAZAR_DEAL =
  "Bazar Blot, the Belote of Armenia, deals eight cards to each player and turns none up. Starting left of the dealer, each player bids a number of tens from 8 to 24 in a suit or no trumps, or kaput (every trick), or passes; each bid needs a higher number, and three passes after a bid end the bazar. An opponent of the highest bidder may say contra, which stops the bidding; the bidding team may answer recontra. The play follows Belote's rules.";
const BAZAR_SCORE =
  "Declarations score for the team holding the best one: terz (three in sequence) 20, four in sequence 50, five 100, four of a kind 100 to 200; the king and queen of trumps (blot) 20 always count. The bidding team must take at least ten times its bid. Scores are kept in tens: the deal is worth 16 (25 for a kaput), and the bid counts once in a suit, twice in no trumps, more under contra or recontra. A failed bid gives the bid, the deal and every declaration to the opponents. Bazar Blot is played to 301 by default.";
const PILOTTA_DEAL =
  "Pilotta, the Belote of Cyprus, deals eight cards to each player and turns none up. Starting left of the dealer, each player bids a number of tens from 8 to 25 in a suit, or passes; each bid needs a higher number, and three passes after a bid end the auction. An opponent of the highest bidder may double, which closes the bidding; the bidding team may redouble. A player who cannot follow must trump, and overtrump if they can, even over their partner.";
const PILOTTA_SCORE =
  "Only the team holding the best declaration scores: three in sequence 20, four 50, five or more 100, four of a kind 100 to 200; when the best of both teams are equal and neither is in trumps, none counts. The king and queen of trumps, called Pilotta and Re-Pilotta, are worth 20. The bidding team must reach its bid and score more than the opponents. Scores are kept in tens (a 6 goes to the team holding the jack of trumps): the bidding team adds its bid; a failed bid gives the bid, the cards and every declaration to the opponents; a doubled deal gives everything to its winner, the bid two or four times. A capot is worth 25, and a defence taking every trick wins the match. Pilotta is played to 351 by default.";
const VIDA =
  "Vida, its Greek cousin, is chosen in the table's rules: the double, called vida, climbs on to kontra vida, third and fourth vida, the bid counting two, four, six and eight times. The Greek sources also play clockwise, sometimes let the bidding team win by reaching its bid alone, and keep the score in points; Beelot does not.";
const SCHIEBER_DEAL =
  "Schieber, the Swiss Jass, deals nine cards of a 36-card deck to each of four players, the partners facing each other. Forehand, left of the dealer (in the first deal, whoever holds the 7 of clubs), chooses the trump suit, Obenabe (no trumps, the ace high) or Undenufe (no trumps, the six high), or pushes the choice to their partner, who must then choose. Forehand leads. In trumps the jack and the nine rank highest; the 10 ranks below the queen. A player may always trump instead of following, may not undertrump, and need not play the jack of trumps when it is their only trump.";
const SCHIEBER_SCORE =
  "The cards are worth 152 and the last trick 5; a team taking every trick (a match) scores 100 more. With the first card, sequences (Weis) of three score 20, four 50, five 100, four of a kind 100 or 200 for the jacks, and only the team holding the best one scores; the king and queen of trumps (Stöck) are worth 20. With the multipliers, hearts and diamonds count twice, Obenabe three and Undenufe four times; the match is played to 2,500 by default, or 1,000 without them. When both teams reach it in a deal, Stöck counts first, then Weis, then the tricks.";
const COIFFEUR_DEAL =
  "Coiffeur is played with Schieber's cards, ranks and play rules, but each team has a slate of ten contracts to play once each: spades ×1, clubs ×2, diamonds ×3, hearts ×4, Obenabe ×5, Undenufe ×6, Slalom ×7, Gustav ×8 and two jokers ×9 and ×10. Forehand chooses an open contract of their team's slate, or pushes the choice to their partner, who must then choose one. In Slalom the tricks alternate between Obenabe and Undenufe; in Gustav the first five tricks are played one way and the last four the other; the chooser says which comes first. A joker plays any of the other contracts at its own multiplier.";
const COIFFEUR_SCORE =
  "Only the team that chose scores: its card points and the last trick (157 in all, 257 for a match), times the contract's multiplier, written in that cell. There are no Weis and no Stöck. A match is twenty deals, when both slates are full; the higher total wins, and a tie goes to the team that took the last trick.";
const DIFF_DEAL =
  "Differenzler is a Swiss Jass for three or four players, each for themselves. All 36 cards are dealt in threes, and the suit of the dealer's last card is trump; the card stays face up until the first lead. Starting left of the dealer, each player announces how many card points they will take, from 0 to 157, the dealer last. Cards rank and follow as in Schieber, but a player may play a lower trump only when they hold no card of the suit led. There are no Weis, no Stöck and no match bonus.";
const DIFF_SCORE =
  "After the deal, each player's penalty is the difference between their announcement and the points they took, the last trick counting 5. A match is 12 deals; the lowest total of penalty points wins, a tie going to the lower penalty on the last deal.";

export interface RuleSection {
  title: string;
  texts: string[];
  /** The section on which card may be played: the table's help shows it first. */
  play?: boolean;
}

export interface CardOrder {
  label: string;
  /** Strongest first. */
  ranks: string[];
}

export interface VariantRules {
  orders: CardOrder[];
  sections: RuleSection[];
}

const TRUMP = ["J", "9", "A", "10", "K", "Q", "8", "7"];
const PLAIN = ["A", "10", "K", "Q", "J", "9", "8", "7"];
const JASS_TRUMP = ["J", "9", "A", "K", "Q", "10", "8", "7", "6"];
const JASS_PLAIN = ["A", "K", "Q", "J", "10", "9", "8", "7", "6"];

const order = (label: string, ranks: string[]): CardOrder => ({ label, ranks });
const section = (title: string, ...texts: string[]): RuleSection => ({ title, texts });
const playing = (title: string, ...texts: string[]): RuleSection => ({ title, texts, play: true });

const BELOTE_ORDERS = [order("Trump", TRUMP), order("Other suits", PLAIN)];
const NO_TRUMPS = order("No trumps", PLAIN);
const ALL_TRUMPS = order("All trumps", TRUMP);
const JASS_ORDERS = [order("Trump", JASS_TRUMP), order("Other suits", JASS_PLAIN)];
const OBENABE = order("Obenabe", JASS_PLAIN);
const UNDENUFE = order("Undenufe", [...JASS_PLAIN].reverse());

const announcements = section("Announcements", ANNOUNCE);
const follow = playing("Playing a card", PLAY);
const scoring = section("Scoring", SCORE_POINTS, SCORE_CAPOT, SCORE_TARGET);
const contracts = section("Tout-atout and sans-atout", TOUT_BIDS, SANS, TOUT, TOUT_BELOTE);
// Coiffeur and Differenzler refer to Schieber's rules: they follow the game's own, which say what differs.
const schieberBase = section("Schieber variant", SCHIEBER_DEAL);

const RULES: Record<Variant, VariantRules> = {
  CLASSIC: { orders: BELOTE_ORDERS, sections: [section("Classic Belote", CLASSIC_LEAD), section("Deal and trump", DEAL), announcements, follow, scoring] },
  CONTREE: { orders: [...BELOTE_ORDERS, NO_TRUMPS, ALL_TRUMPS], sections: [section("Contrée variant", CONTREE), announcements, follow, scoring, contracts] },
  BELA: { orders: BELOTE_ORDERS, sections: [section("Bela variant", BELA_DEAL, BELA_SCORE), announcements, follow] },
  BULGARIAN: {
    orders: [...BELOTE_ORDERS, NO_TRUMPS, ALL_TRUMPS],
    sections: [section("Bulgarian Belot", BULGARIAN), announcements, follow, section("Tout-atout and sans-atout", SANS, TOUT)]
  },
  KLABERJASS: { orders: BELOTE_ORDERS, sections: [playing("Klaberjass variant", KLABERJASS)] },
  KLAVERJAS: { orders: BELOTE_ORDERS, sections: [playing("Klaverjas variant", KLAVERJAS_DEAL, ROTTERDAM), section("Scoring", ROEM)] },
  BAZAR_BLOT: { orders: [...BELOTE_ORDERS, NO_TRUMPS], sections: [section("Bazar Blot variant", BAZAR_DEAL, BAZAR_SCORE), follow] },
  PILOTTA: { orders: BELOTE_ORDERS, sections: [playing("Pilotta variant", PILOTTA_DEAL), section("Scoring", PILOTTA_SCORE, VIDA)] },
  SCHIEBER: { orders: [...JASS_ORDERS, OBENABE, UNDENUFE], sections: [playing("Schieber variant", SCHIEBER_DEAL), section("Scoring", SCHIEBER_SCORE)] },
  COIFFEUR: { orders: [...JASS_ORDERS, OBENABE, UNDENUFE], sections: [playing("Coiffeur variant", COIFFEUR_DEAL, COIFFEUR_SCORE), schieberBase] },
  DIFFERENZLER: { orders: JASS_ORDERS, sections: [playing("Differenzler variant", DIFF_DEAL, DIFF_SCORE), schieberBase] }
};

export const rulesOf = (variant: Variant): VariantRules => RULES[variant];

/** The variant of the address `?game=<slug>`; null when there is none or it is unknown. */
export const variantOfSlug = (slug: string | undefined): Variant | null => VARIANT_CATALOG.find((entry) => entry.slug === slug)?.variant ?? null;

const plain = (text: string) =>
  text
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLocaleLowerCase();

/** The variants whose name, summary, region, tags or rule text hold the words, in the reader's language. */
export function searchRules(q: string, translate: (key: string) => string): VariantEntry[] {
  const words = plain(q).split(/\s+/).filter(Boolean);
  return VARIANT_CATALOG.filter((entry) => {
    const { orders, sections } = RULES[entry.variant];
    const keys = [entry.name, entry.summary, entry.region, ...orders.map((item) => item.label), ...sections.flatMap((item) => [item.title, ...item.texts])];
    const haystack = plain([...keys.map(translate), ...entry.tags].join(" "));
    return words.every((word) => haystack.includes(word));
  });
}
