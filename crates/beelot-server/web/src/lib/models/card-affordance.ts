// What a card of the hand offers the player (US-270): playable, explained or idle, and the rule of the turn in words. Pure: no DOM,
// no translation; the texts are English keys, `suit` is the value for their {0}.
import type { IllegalCard } from "$lib/api/types";
import { reasonText } from "./card-physics";

export type CardState = "legal" | "illegal" | "idle";

/** A card is "legal" when it can be played now (the hand is live and the server allows it), "illegal" when the server refuses it, "idle" otherwise. */
export function cardState(key: string, { live, legal, illegal }: { live: boolean; legal: readonly string[]; illegal: Readonly<Record<string, IllegalCard>> }): CardState {
  if (!live) return "idle";
  if (legal.includes(key)) return "legal";
  return illegal[key] ? "illegal" : "idle";
}

/**
 * The rule that binds the player's turn, in words: the reason the server gives for the cards it refuses (follow the suit led, trump,
 * do not undertrump, play higher); when none is refused, any card may be played. `null` when there is no card to play.
 */
export function playRule({
  legal,
  illegal,
  trump
}: {
  legal: readonly string[];
  illegal: Readonly<Record<string, IllegalCard>>;
  trump: string;
}): { key: string; suit: string | null } | null {
  if (legal.length === 0) return null;
  const refused = Object.values(illegal)[0];
  if (!refused) return { key: "Play any card.", suit: null };
  return reasonText(refused, trump);
}
