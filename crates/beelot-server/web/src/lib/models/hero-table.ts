// The deal drawn in the home hero (US-246): a fixed Classic deal, so the first paint is the same for everyone. The trick is
// played in order (west leads, south plays last: the card that slides in at full effects); the trump is hearts.
import type { Card } from "$lib/api/types";

export type HeroSeat = "north" | "east" | "south" | "west";

export const HERO_HAND: readonly Pick<Card, "rank" | "suit">[] = [
  { rank: "J", suit: "HEARTS" },
  { rank: "9", suit: "CLUBS" },
  { rank: "A", suit: "SPADES" },
  { rank: "10", suit: "DIAMONDS" },
  { rank: "K", suit: "HEARTS" }
];

export const HERO_TRICK: readonly { seat: HeroSeat; card: Pick<Card, "rank" | "suit"> }[] = [
  { seat: "west", card: { rank: "7", suit: "SPADES" } },
  { seat: "north", card: { rank: "K", suit: "SPADES" } },
  { seat: "east", card: { rank: "10", suit: "SPADES" } },
  { seat: "south", card: { rank: "Q", suit: "HEARTS" } }
];

export const HERO_TRUMP: Pick<Card, "rank" | "suit"> = { rank: "8", suit: "HEARTS" };
