// The replay of a shared hand (US-234): the server's record of a finished round, stepped card by card, and the cards the
// player may try instead. A card travels as its text, "JH" or "10S": rank then the suit's initial.
import type { Card, Suit } from "$lib/api/types";

export interface HandTrick {
  cards: { seat: number; card: string }[];
  winner: number;
}

export interface SharedHand {
  trump: string;
  declarer: number;
  tricks: HandTrick[];
  /** The card points of the two teams; a match's own replay has none (US-276). */
  points?: { northSouth: number; eastWest: number };
  /** How many seats play, four unless said (US-276: Klaberjass has two, Differenzler may have three). */
  players?: number;
}

const SUITS: Record<string, Suit> = { C: "CLUBS", D: "DIAMONDS", H: "HEARTS", S: "SPADES" };

export function parseCard(text: string): Card {
  return { rank: text.slice(0, -1), suit: SUITS[text.slice(-1)] };
}

/** The cards of a trick: every trick of a round has one from each seat. */
export const trickSize = (hand: SharedHand) => hand.tricks[0]?.cards.length ?? 4;

/** The cards played in all, from 0 (the deal) to the number of cards of the round. */
export const stepCount = (hand: SharedHand) => hand.tricks.length * trickSize(hand);

export interface HandStep {
  /** Each seat's cards still in hand. */
  hands: Card[][];
  /** The cards of the trick being played, in order. */
  trick: { seat: number; card: Card }[];
  /** The number of the trick shown, from 1; 0 at the deal. */
  trickNumber: number;
  /** The seat that plays next, none once the round is over. */
  next: number | null;
  /** Where the next card goes: the trick and its place in it. */
  place: { trick: number; position: number } | null;
}

export function stepOf(hand: SharedHand, step: number): HandStep {
  const total = stepCount(hand);
  const played = Math.min(Math.max(step, 0), total);
  const size = trickSize(hand);
  const hands: Card[][] = Array.from({ length: hand.players ?? 4 }, () => []);
  const flat = hand.tricks.flatMap((trick) => trick.cards);
  flat.forEach((entry, index) => {
    if (index >= played) hands[entry.seat].push(parseCard(entry.card));
  });
  const trickIndex = Math.min(Math.floor(played / size), hand.tricks.length - 1);
  const into = played - trickIndex * size;
  // A complete trick stays on the table until the next card.
  const shownCount = played > 0 && into === 0 ? size : into;
  const shownTrick = played > 0 && into === 0 ? trickIndex - 1 : trickIndex;
  const trick = played === 0 ? [] : hand.tricks[shownTrick].cards.slice(0, shownCount).map((entry) => ({ seat: entry.seat, card: parseCard(entry.card) }));
  const done = played === total;
  return {
    hands,
    trick,
    trickNumber: played === 0 ? 0 : shownTrick + 1,
    next: done ? null : hand.tricks[trickIndex].cards[into].seat,
    place: done ? null : { trick: trickIndex, position: into }
  };
}

export const cardText = (card: Card) => `${card.rank}${card.suit[0]}`;

/** The points of a what-if beside the original round's, as the difference for North–South. */
export const pointsGap = (answer: { points: { northSouth: number }; original: { northSouth: number } }) => answer.points.northSouth - answer.original.northSouth;

/** What a complete trick came to, in seats: who led it and who won it. Null at the deal or for an unknown trick (US-272). */
export function trickExplanation(hand: SharedHand, trickNumber: number): { leader: number; winner: number } | null {
  const trick = hand.tricks[trickNumber - 1];
  if (trickNumber < 1 || !trick) return null;
  return { leader: trick.cards[0].seat, winner: trick.winner };
}
