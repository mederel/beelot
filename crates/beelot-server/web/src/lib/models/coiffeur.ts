// Coiffeur (US-221): the ten cells of a team's slate, what each multiplies its score by, and what may be played in it.
// It translates nothing: the page names cells and plays with `coiffeurCellLabel` and `coiffeurPlayLabel`'s English keys.
import type { CoiffeurCell, CoiffeurPlay, Suit } from "$lib/api/types";

export const COIFFEUR_CELLS: { cell: CoiffeurCell; multiplier: number }[] = (
  ["SPADES", "CLUBS", "DIAMONDS", "HEARTS", "OBENABE", "UNDENUFE", "SLALOM", "GUSTAV", "JOKER1", "JOKER2"] as CoiffeurCell[]
).map((cell, index) => ({ cell, multiplier: index + 1 }));

const SUIT_CELLS: Suit[] = ["SPADES", "CLUBS", "DIAMONDS", "HEARTS"];

export const isSuitCell = (cell: string): cell is Suit => (SUIT_CELLS as string[]).includes(cell);

// The plays a cell may hold: one for a suit, Obenabe and Undenufe, which is chosen at once; the two starts of Slalom and
// Gustav, and the eight other contracts with their starts for a joker, which are asked in a second step.
export function coiffeurPlays(cell: CoiffeurCell): CoiffeurPlay[] {
  if (isSuitCell(cell)) return [{ kind: "SUIT", suit: cell }];
  if (cell === "OBENABE") return [{ kind: "OBENABE" }];
  if (cell === "UNDENUFE") return [{ kind: "UNDENUFE" }];
  if (cell === "SLALOM" || cell === "GUSTAV") {
    return [
      { kind: cell, first: "TOP_DOWN" },
      { kind: cell, first: "BOTTOM_UP" }
    ];
  }
  return COIFFEUR_CELLS.filter(({ cell }) => !cell.startsWith("JOKER")).flatMap(({ cell }) => coiffeurPlays(cell));
}

// The play's name on the wire, as the server's messages name it: `HEARTS`, `OBENABE`, `SLALOM_TOP_DOWN`.
export function coiffeurPlayCode(play: CoiffeurPlay): string {
  switch (play.kind) {
    case "SUIT":
      return play.suit;
    case "SLALOM":
    case "GUSTAV":
      return `${play.kind}_${play.first}`;
    default:
      return play.kind;
  }
}

// The English key that names a cell: a suit cell is named by its suit (with `suitName`), the others by a word.
export function coiffeurCellLabel(cell: CoiffeurCell): string {
  return { OBENABE: "Obenabe", UNDENUFE: "Undenufe", SLALOM: "Slalom", GUSTAV: "Gustav", JOKER1: "Joker 1", JOKER2: "Joker 2" }[cell as string] ?? cell;
}

// The English key that names a play other than a suit's.
export function coiffeurPlayLabel(code: string): string {
  return (
    {
      OBENABE: "Obenabe",
      UNDENUFE: "Undenufe",
      SLALOM_TOP_DOWN: "Slalom from Obenabe",
      SLALOM_BOTTOM_UP: "Slalom from Undenufe",
      GUSTAV_TOP_DOWN: "Gustav from Obenabe",
      GUSTAV_BOTTOM_UP: "Gustav from Undenufe"
    }[code] ?? code
  );
}
