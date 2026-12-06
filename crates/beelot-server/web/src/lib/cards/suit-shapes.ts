// The four suits, drawn by us on one 100 x 100 box as heavy filled silhouettes (the one place a suit takes its shape; no
// font character is ever used). The club is a trefoil: three round lobes (top, left, right) on a stem with a foot. The
// spade is an inverted heart: ONE pointed tip on top, no lobe up there, then a stem and a foot. A test pins these data.
export type SuitKey = "clubs" | "diamonds" | "hearts" | "spades";

export interface SuitShape {
  /** Round lobes as [cx, cy, r]: three for the club, none for the others. */
  lobes: [number, number, number][];
  /** The rest of the silhouette (one path). */
  path: string;
}

export const SUIT_SHAPES: Record<SuitKey, SuitShape> = {
  clubs: {
    lobes: [
      [50, 27, 23],
      [26, 60, 23],
      [74, 60, 23]
    ],
    path: "M43 55h14c0 18 3 28 13 41H30c10-13 13-23 13-41z"
  },
  spades: {
    lobes: [],
    path: "M50 3C57 24 93 40 93 62c0 13-10 22-22 22-8 0-14-4-18-10 1 9 5 17 13 22H34c8-5 12-13 13-22-4 6-10 10-18 10C17 84 7 75 7 62 7 40 43 24 50 3z"
  },
  hearts: {
    lobes: [],
    path: "M50 94C20 72 4 54 4 33 4 17 16 6 30 6c9 0 16 5 20 13C54 11 61 6 70 6c14 0 26 11 26 27 0 21-16 39-46 61z"
  },
  diamonds: {
    lobes: [],
    path: "M50 2C58 20 78 36 98 50 78 64 58 80 50 98 42 80 22 64 2 50 22 36 42 20 50 2z"
  }
};

export function suitKey(suit: string): SuitKey {
  const key = String(suit).toLowerCase();
  return key === "hearts" || key === "diamonds" || key === "spades" ? key : "clubs";
}

// The Swiss suits of the Jass games (US-220), on the same 100 x 100 box: the bell (Schellen) stands for hearts, the shield
// (Schilten) for diamonds, the acorn (Eicheln) for spades and the rose (Rosen) for clubs. The rose is five round petals
// about a heart; the bell a round body under its loop, with a slot; the acorn a scaled cap on its nut and stalk; the
// shield a heraldic escutcheon with a band.
export type SwissKey = "bells" | "shields" | "acorns" | "roses";

export const SWISS_SHAPES: Record<SwissKey, SuitShape> = {
  roses: {
    lobes: [
      [50, 22, 19],
      [77, 42, 19],
      [67, 74, 19],
      [33, 74, 19],
      [23, 42, 19]
    ],
    path: "M50 36c8 0 15 7 15 15s-7 15-15 15-15-7-15-15 7-15 15-15z"
  },
  bells: {
    lobes: [[50, 58, 36]],
    path: "M38 22c0-9 5-16 12-16s12 7 12 16h-7c0-5-2-9-5-9s-5 4-5 9zM14 58h72v6H14z"
  },
  acorns: {
    lobes: [],
    path: "M46 2h8v12h-8zM14 44C14 24 30 12 50 12s36 12 36 32zM24 48h52c0 24-10 42-26 50C34 90 24 72 24 48z"
  },
  shields: {
    lobes: [],
    path: "M10 6h80v40c0 26-18 42-40 50C28 88 10 72 10 46zM10 36h80v10H10z"
  }
};

const SWISS_OF: Record<SuitKey, SwissKey> = { hearts: "bells", diamonds: "shields", spades: "acorns", clubs: "roses" };

export function swissKey(suit: string): SwissKey {
  return SWISS_OF[suitKey(suit)];
}

// The Spanish suits (US-235), on the same 100 x 100 box: the cup (copas) stands for hearts, the coin (oros) for diamonds,
// the sword (espadas) for spades and the baton (bastos) for clubs. The coin is a ring about a round heart, a hole cut by
// a path that runs the other way; the sword has a pointed blade, a guard, a grip and a round pommel; the baton is a
// tapered club with two knots.
export type SpanishKey = "cups" | "coins" | "swords" | "batons";

export const SPANISH_SHAPES: Record<SpanishKey, SuitShape> = {
  cups: {
    lobes: [],
    path: "M12 6h76c0 30-12 48-36 54v22h22v12H26V82h22V60C24 54 12 36 12 6z"
  },
  coins: {
    lobes: [],
    path: "M50 4a46 46 0 1 0 0 92a46 46 0 1 0 0-92zM50 18a32 32 0 1 1 0 64a32 32 0 1 1 0-64zM50 36a14 14 0 1 0 0 28a14 14 0 1 0 0-28z"
  },
  swords: {
    lobes: [[50, 92, 7]],
    path: "M50 2L61 20V64H39V20zM20 64h60v11H20zM43 75h14v15H43z"
  },
  batons: {
    lobes: [
      [30, 34, 10],
      [70, 58, 10]
    ],
    path: "M38 4h24c4 0 6 3 5 7L58 96H42L33 11c-1-4 1-7 5-7z"
  }
};

const SPANISH_OF: Record<SuitKey, SpanishKey> = { hearts: "cups", diamonds: "coins", spades: "swords", clubs: "batons" };

export function spanishKey(suit: string): SpanishKey {
  return SPANISH_OF[suitKey(suit)];
}
