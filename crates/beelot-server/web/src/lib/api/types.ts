// The shapes the server answers with (crates/beelot-server/src/api/snapshot.rs; examples in tests/contract/*.json).
import type { Coded } from "$lib/i18n/types";

export type Suit = "CLUBS" | "DIAMONDS" | "HEARTS" | "SPADES";
export type Contract = Suit | "NO_TRUMPS" | "ALL_TRUMPS";
export type Variant = "CLASSIC" | "CONTREE" | "BELA" | "BULGARIAN" | "KLABERJASS" | "KLAVERJAS" | "BAZAR_BLOT" | "PILOTTA" | "SCHIEBER" | "COIFFEUR" | "DIFFERENZLER";
/** How a Klaverjas player who cannot follow must trump (US-214). */
export type KlaverjasRules = "AMSTERDAMS" | "ROTTERDAMS";
/** How far a Pilotta double may climb: Cyprus's double and redouble, or the Greek Vida ladder (US-217). */
export type PilottaRules = "PILOTTA" | "VIDA";
/** Whether a Schieber table's contracts multiply the scores (US-220). */
export interface SchieberRules {
  multipliers: boolean;
}
/** The rule options of a Classic table (US-225): Moroccan Belote is the counter-clockwise direction, the 252 capot and the forced take on an upturned jack. */
export interface ClassicRules {
  direction: "CLOCKWISE" | "COUNTER_CLOCKWISE";
  capotPoints: number;
  belotePoints: number;
  forcedJack: boolean;
}
/** Coiffeur (US-221): the ten cells of a team's slate, in slate order (×1 to ×10). */
export type CoiffeurCell = "SPADES" | "CLUBS" | "DIAMONDS" | "HEARTS" | "OBENABE" | "UNDENUFE" | "SLALOM" | "GUSTAV" | "JOKER1" | "JOKER2";
/** Which order a Slalom or Gustav plays first: Obenabe's (top down) or Undenufe's (bottom up). */
export type CoiffeurOrder = "TOP_DOWN" | "BOTTOM_UP";
/** What is played in a Coiffeur cell. */
export type CoiffeurPlaySuit = { kind: "SUIT"; suit: Suit };
export type CoiffeurPlayOrdered = { kind: "SLALOM" | "GUSTAV"; first: CoiffeurOrder };
export type CoiffeurPlay = CoiffeurPlaySuit | CoiffeurPlayOrdered | { kind: "OBENABE" } | { kind: "UNDENUFE" };
export interface CoiffeurChoice {
  cell: CoiffeurCell;
  play: CoiffeurPlay;
}
/** Both teams' slates, North–South first: each cell's score or null, the totals, and the deals played of twenty. */
export interface CoiffeurSlate {
  cells: [(number | null)[], (number | null)[]];
  totals: [number, number];
  deals: number;
  ofDeals: number;
}
/** Differenzler (US-222): the deal of the twelve, the trump card while it is exposed, and each seat in play order. */
export interface DifferenzlerGame {
  deal: number;
  deals: number;
  trumpCard?: Card;
  seats: { prediction: number | null; taken: number; total: number; place: number | null }[];
}
export type Difficulty = "RELAXED" | "CHALLENGING";
export type TeamName = "North–South" | "East–West";

export interface Card {
  rank: string;
  suit: Suit;
  symbol?: string;
}

export interface Call {
  playerName: string;
  call: string | null;
  callCode: Coded | null;
  active?: boolean;
}

export interface Bidding {
  hand: Card[];
  dealt?: Card[];
  upturnedCard: Card | null;
  round: number;
  activePlayer: string;
  playerTurn: boolean;
  message: string;
  messageCode: Coded | null;
  variant: Variant;
  highestBid: number;
  highestBidSuit: string;
  highestBidder: string;
  coincheAllowed: boolean;
  // Bazar Blot (US-216): the viewer may answer the contra with recontra; `contra` says an opponent said contra.
  recontraAllowed?: boolean;
  contra?: boolean;
  // Pilotta (US-217): how far the double has climbed, 1 to 4; absent before a double.
  doublings?: number;
  // Schieber (US-220): forehand pushed the choice of the trump to their partner.
  pushed?: boolean;
  // Coiffeur (US-221): the cells the viewer's team has still to play.
  coiffeurOpen?: CoiffeurCell[];
  complete: boolean;
  dealerIndex: number;
  calls: Call[];
  currentPlayerIndex: number;
  auctionId: string;
  auction: Call[];
}

export interface BoardSeat {
  name: string;
  team: TeamName;
  cardCount: number;
  active: boolean;
}

export interface IllegalCard {
  card: Card;
  reason: string;
  suit?: string | null;
}

export interface Announcement {
  kind: "TIERCE" | "CINQUANTE" | "CENT" | "CARRE";
  cards: Card[];
  suit?: string;
  topCard: Card;
  value: number;
}

export interface Declaration {
  player: string;
  seat: number;
  team: TeamName;
  scored: boolean;
  announcements: Announcement[];
}

export interface ReviewTrick {
  cards: { card: Card; seat: number }[];
  winner: number;
}

export interface RoundResult {
  contractMade: boolean;
  capotTeam: TeamName | null;
  // Schieber (US-220): what the contract multiplied the scores by, and whether forehand pushed the choice.
  multiplier?: number;
  pushed?: boolean;
  // Coiffeur (US-221): the cell the round filled and what was played in it.
  coiffeur?: CoiffeurChoice;
  northSouthCardPoints: number;
  eastWestCardPoints: number;
  northSouthDixDeDer: number;
  eastWestDixDeDer: number;
  northSouthBeloteBonus: number;
  eastWestBeloteBonus: number;
  northSouthAnnouncements: number;
  eastWestAnnouncements: number;
  northSouthBid: number;
  eastWestBid: number;
  northSouthAwarded: number;
  eastWestAwarded: number;
  announcements: Declaration[];
  review: ReviewTrick[];
}

export interface Board {
  /** The four hands in seat order, at a tutorial table only (US-199). */
  allHands?: Card[][];
  hand: Card[];
  dealt?: Card[];
  legalCards: Card[];
  illegalCards: IllegalCard[];
  seats: BoardSeat[];
  trump: string;
  declaringTeam: TeamName | string;
  activePlayer: string;
  completedTricks: number;
  northSouthScore: number;
  eastWestScore: number;
  currentTrick: Card[];
  reviewingCompletedTrick: boolean;
  trickWinner: string;
  trickPoints: number;
  /** The roem of the trick under review, in Klaverjas (US-213); 0 otherwise. */
  trickRoem?: number;
  declarationMessage: string;
  declarationCode?: Coded | null;
  beloteBonusPoints: number;
  roundResult: RoundResult | null;
  variant: Variant;
  contractValue: number;
  coinched: boolean;
  // Bazar Blot (US-216): a recontra answered the contra.
  recontra?: boolean;
  // Pilotta (US-217): how far the double climbed, 1 to 4; absent when the contract was not doubled.
  doublings?: number;
  // Schieber (US-220): what the contract multiplies the scores by, and whether forehand pushed the choice.
  multiplier?: number;
  pushed?: boolean;
  // Coiffeur (US-221): the cell and its play; `trump` is the current trick's mode.
  coiffeur?: CoiffeurChoice;
  currentPlayer: string;
  currentPlayerIndex: number;
  activePlayerIndex: number;
  dealerIndex: number;
  declaringPlayerIndex: number;
  announcements: boolean;
  ownAnnouncements: Announcement[];
  declarers: string[];
  revealedAnnouncements: Declaration[];
}

export interface MatchRecap {
  rounds: number;
  biggestRound: { round: number; team: TeamName; points: number } | null;
  announcements: Record<"northSouth" | "eastWest", Record<string, number>>;
}

export interface Match {
  northSouth: number;
  eastWest: number;
  complete: boolean;
  winner: TeamName | null;
  target: number;
  recap?: MatchRecap;
  rematchVoted?: number[];
  rematchPending?: number[];
}

export interface TableSeat {
  position: number;
  name: string;
  type: "HUMAN" | "BOT";
  ready: boolean;
  you: boolean;
  connectionState: "CONNECTED" | "DISCONNECTED" | "BOT_TAKEOVER" | string;
  /** The player is back and gets the seat from its bot at the next trick or deal (US-233). */
  takingBack?: boolean;
  /** The avatar the player chose (US-235); absent shows the initial. */
  avatar?: string;
}

/** A seat that went to a bot or came back to its player, announced for 30 seconds (US-233). */
export interface Handover {
  position: number;
  toBot: boolean;
  at: string;
}

export interface TableInfo {
  id: string;
  invitationCode: string | null;
  ownerPosition: number;
  status: "WAITING_FOR_PLAYERS" | "IN_PROGRESS" | string;
  variant: Variant;
  variantLabel: string;
  turnTimerSeconds: number;
  seats: TableSeat[];
  publicTable: boolean;
  botFillAt: string | null;
  announcements: boolean;
  allTrumps: boolean;
  target: number;
  /** The rule set of a Klaverjas table (US-214); absent at any other table. */
  klaverjasRules?: KlaverjasRules;
  /** The rule set of a Pilotta table (US-217); absent at any other table. */
  pilottaRules?: PilottaRules;
  /** The rule set of a Schieber table (US-220); absent at any other table. */
  schieberRules?: SchieberRules;
  /** The rule options of a Classic table (US-225); absent at any other table. */
  classicRules?: ClassicRules;
  /** Both teams' Coiffeur slates (US-221); absent at any other table. */
  coiffeurSlate?: CoiffeurSlate;
  /** How many play a Differenzler table (US-222). */
  differenzlerPlayers?: number;
  kind: "LOCAL" | "PRIVATE" | "PUBLIC" | string;
  /** Whether this table plays the day's daily deal (US-150): one round, then the day's board. */
  daily?: boolean;
  difficulty: Difficulty | null;
  difficultyLabel: string | null;
  passAndPlay: boolean;
  hints: boolean;
  undoOffered?: boolean;
  undosLeft?: number;
  spectatorsAllowed: boolean;
  spectators: number;
}

export interface Reaction {
  sequence: number;
  position: number;
  reaction: string;
}

export interface Snapshot {
  version: number;
  moves: number;
  tableId: string;
  kind: string;
  you: number | null;
  table: TableInfo;
  bidding?: Bidding | null;
  board?: Board | null;
  match?: Match | null;
  reactions: Reaction[];
  handovers?: Handover[];
  tutorial?: TutorialInfo;
  // Differenzler (US-222): its predictions and penalties; absent at any other table.
  differenzler?: DifferenzlerGame;
}

/** What a tutorial table tells its player (US-199): the lesson (none in the free game), and the coach on their turn. */
export interface TutorialInfo {
  lesson?: string;
  lessonDone: boolean;
  coach?: Coach;
  /** At a bidding lesson, on the player's turn to call (US-244). */
  callCoach?: CallCoach;
}

/** A call as the server names it: the action that makes it. */
export interface BidAction {
  type: "pass" | "trump" | "contract" | "coinche";
  suit?: string;
  value?: number;
}

export interface CallCoach {
  progress: { step: number; steps: number; number: number; lessons: number };
  call: BidAction;
  why: string;
  others: { call: BidAction; whyNot: string }[];
}

export interface Coach {
  progress?: { step: number; steps: number; number: number; lessons: number };
  card: Card;
  why: string;
  others: { card: Card; whyNot: string }[];
}

export interface Access {
  tableId: string;
  playerToken: string;
  code?: string;
}

export type Action =
  | { type: "ready"; ready: boolean }
  | { type: "avatar"; avatar: string | null }
  | { type: "seat"; position: number }
  | { type: "start"; fillWithBots: boolean }
  | {
      type: "settings";
      differenzlerPlayers?: number;
      announcements?: boolean;
      allTrumps?: boolean;
      klaverjasRules?: KlaverjasRules;
      pilottaRules?: PilottaRules;
      schieberRules?: SchieberRules;
      classicRules?: ClassicRules;
      turnTimer?: number;
      target?: number;
    }
  | { type: "spectators"; allowed: boolean }
  | { type: "pass" }
  | { type: "trump"; suit: string }
  | { type: "schieben" }
  | { type: "choose"; trump: string }
  | ({ type: "chooseCoiffeur" } & CoiffeurChoice)
  | { type: "contract"; value: number; suit: string }
  | { type: "coinche" }
  | { type: "card"; rank: string; suit: string; declare?: boolean }
  | { type: "continueTrick" }
  | { type: "undo" }
  | { type: "nextRound" }
  | { type: "rematch" }
  | { type: "react"; reaction: string }
  | { type: "leave" };

export interface Hint {
  type: "bid" | "card";
  action?: { type: string; suit?: string; value?: number };
  card?: Card;
  reason: string;
}
