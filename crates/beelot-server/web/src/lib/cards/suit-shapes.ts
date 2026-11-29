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

// The Swiss-suited faces (US-220): the same four keys draw Rosen, Schellen, Eicheln and Schilten — the rose for hearts,
// the bell for diamonds, the acorn for clubs, the shield for spades, as on the Swiss German-suited cards. Chosen in the
// settings; the shapes are drawn the same way, on the same 100 x 100 box.
export const SUIT_SHAPES_SWISS: Record<SuitKey, SuitShape> = {
  // Eicheln, the acorn: a round cap with a small stem on top, and a pointed body below.
  clubs: {
    lobes: [
      [50, 30, 24],
      [50, 8, 5]
    ],
    path: "M27 36c1 20 11 32 23 40 12-8 22-20 23-40-7 5-15 7-23 7s-16-2-23-7z"
  },
  // Schellen, the bell: a dome with a flared skirt, a knob on top and the clapper below.
  diamonds: {
    lobes: [
      [50, 10, 6],
      [50, 84, 9]
    ],
    path: "M50 14c-15 0-25 12-25 29 0 12-4 20-12 27h74c-8-7-12-15-12-27 0-17-10-29-25-29z"
  },
  // Rosen, the rose: a heart of petals around a round heart, on a short stem.
  hearts: {
    lobes: [
      [50, 50, 17],
      [50, 24, 14],
      [74, 42, 14],
      [65, 70, 14],
      [35, 70, 14],
      [26, 42, 14]
    ],
    path: "M50 64c-1 12-4 20-10 30h20c-6-10-9-18-10-30z"
  },
  // Schilten, the shield: a heater shield with a slightly pointed top.
  spades: {
    lobes: [],
    path: "M50 4C63 11 79 14 92 14v39c0 22-17 36-42 43C25 89 8 75 8 53V14c13 0 29-3 42-10z"
  }
};

export function suitKey(suit: string): SuitKey {
  const key = String(suit).toLowerCase();
  return key === "hearts" || key === "diamonds" || key === "spades" ? key : "clubs";
}
