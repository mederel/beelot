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
