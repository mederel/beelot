// Which faces the cards on the table wear (US-220). A Jass game may show the Swiss suits (bells, shields, acorns, roses)
// when the player chose them in Settings; every other game always shows the French suits. The table sets the deck when
// it opens (`setDeck`), and the cards, the suit symbols and the card and suit names all read it.
export type FaceSet = "french" | "swiss";

/** The variants played with the 36-card Jass deck. */
const JASS_VARIANTS: ReadonlySet<string> = new Set(["SCHIEBER", "COIFFEUR", "DIFFERENZLER"]);

export function isJass(variant: string | null | undefined): boolean {
  return !!variant && JASS_VARIANTS.has(variant);
}

/** The faces a game of `variant` shows: the setting in a Jass game, the French faces in every other game. */
export function faceSetFor(variant: string | null | undefined, setting: FaceSet): FaceSet {
  return isJass(variant) && setting === "swiss" ? "swiss" : "french";
}

export function resolveFaceSet(stored: string | null | undefined): FaceSet {
  return stored === "swiss" ? "swiss" : "french";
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
