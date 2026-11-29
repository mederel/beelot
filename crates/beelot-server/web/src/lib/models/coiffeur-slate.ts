// Coiffeur's slate (US-221): one row a cell, in slate order, with each team's score in it or null while it is open, and
// which team's cell the last deal filled.
import type { Board, CoiffeurCell, CoiffeurSlate } from "$lib/api/types";
import { COIFFEUR_CELLS } from "./coiffeur";

export interface SlateRow {
  cell: CoiffeurCell;
  multiplier: number;
  // North–South's score, then East–West's.
  scores: [number | null, number | null];
  // The team (0 for North–South, 1 for East–West) whose cell this is, when the last deal filled it.
  just: 0 | 1 | null;
}

export function slateRows(slate: CoiffeurSlate, last: { team: 0 | 1; cell: CoiffeurCell } | null): SlateRow[] {
  return COIFFEUR_CELLS.map(({ cell, multiplier }, index) => ({
    cell,
    multiplier,
    scores: [slate.cells[0][index] ?? null, slate.cells[1][index] ?? null],
    just: last?.cell === cell ? last.team : null
  }));
}

// The cell the board's finished deal filled, and whose: the chooser's team's. Null before the deal is over.
export function lastFilled(board: Pick<Board, "declaringTeam" | "roundResult"> | null | undefined): { team: 0 | 1; cell: CoiffeurCell } | null {
  const cell = board?.roundResult?.coiffeur?.cell;
  if (!cell) return null;
  return { team: board.declaringTeam === "East–West" ? 1 : 0, cell };
}
