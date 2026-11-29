// The card faces the player may choose (US-220): French-suited or Swiss-suited (Rosen, Schellen, Eicheln, Schilten). The choice is kept on the device under `beelot.card-face`; the suit art and, in German, Italian and
// French, the suit names follow it.
import { KEYS, local } from "$lib/storage";

export type CardFace = "french" | "swiss";

const read = (): CardFace => (local.getItem(KEYS.cardFace) === "swiss" ? "swiss" : "french");

export const cardFace = $state({ face: read() as CardFace });

export function currentCardFace(): CardFace {
  return cardFace.face;
}

export function setCardFace(face: CardFace): void {
  cardFace.face = face;
  local.setItem(KEYS.cardFace, face);
}
