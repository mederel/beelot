// Which faces the cards on the table wear (US-220, US-235). The player chooses in Settings between the French suits, the
// Belgian ones (the French symbols with an ink of their own for each suit), the Spanish ones (cups, coins, swords, batons)
// and the Swiss ones (bells, shields, acorns, roses). The Belgian and Spanish suits dress every game; the Swiss ones only
// a Jass game, and every other game then shows the French suits. The table sets the deck when it opens (`setDeck`), and
// the cards, the suit symbols and the card and suit names all read it.
export type FaceSet = "french" | "belgian" | "spanish" | "swiss";

/** Every face set, in the order Settings lists them. */
export const FACE_SETS: readonly FaceSet[] = ["french", "belgian", "spanish", "swiss"];

/** The variants played with the 36-card Jass deck. */
const JASS_VARIANTS: ReadonlySet<string> = new Set(["SCHIEBER", "COIFFEUR", "DIFFERENZLER"]);

export function isJass(variant: string | null | undefined): boolean {
  return !!variant && JASS_VARIANTS.has(variant);
}

/** The faces a game of `variant` shows: the setting, except that the Swiss faces are for a Jass game only. */
export function faceSetFor(variant: string | null | undefined, setting: FaceSet): FaceSet {
  if (setting === "swiss") return isJass(variant) ? "swiss" : "french";
  return setting;
}

export function resolveFaceSet(stored: string | null | undefined): FaceSet {
  return FACE_SETS.find((faces) => faces === stored) ?? "french";
}

const deck = $state({ faces: "french" as FaceSet, jass: false });

/** The game on screen: its variant (null when no table is open) and the player's choice of faces. */
export function setDeck(variant: string | null | undefined, setting: FaceSet): void {
  deck.jass = isJass(variant);
  deck.faces = faceSetFor(variant, setting);
}

export function activeFaces(): FaceSet {
  return deck.faces;
}

/** Whether the game on screen is a Jass game, whose contracts are Obenabe and Undenufe. */
export function jassDeck(): boolean {
  return deck.jass;
}
