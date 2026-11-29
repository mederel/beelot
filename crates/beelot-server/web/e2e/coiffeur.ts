// Coiffeur (US-221): the snapshots of a Coiffeur table, made from the recorded ones of tests/contract.
import type { Snapshot } from "./mock";

/** A slate with `filled` cells written for each team; `largest` writes the largest scores a cell can hold (257 × 10). */
export function slate(filled: number, largest = false) {
  const cells = [0, 1].map((team) => Array.from({ length: 10 }, (_, index) => (index < filled ? (largest ? 257 * (index + 1) : 97 * (index + 1) + team) : null)));
  const totals = cells.map((column) => column.reduce<number>((sum, value) => sum + (value ?? 0), 0));
  return { cells, totals, deals: filled * 2, ofDeals: 20 };
}

/** A Coiffeur table in the choosing phase, the viewer to choose, with `open` cells of the slate still to play. */
export function coiffeurChoice(table: Snapshot, open: string[]) {
  Object.assign(table.bidding, { variant: "COIFFEUR", round: 1, upturnedCard: null, coiffeurOpen: open });
  Object.assign(table.table, { variant: "COIFFEUR", target: 0, coiffeurSlate: slate(10 - open.length) });
  return table;
}

/** A finished Coiffeur deal: East–West wrote a Slalom, with the slate's scores. */
export function coiffeurResult(table: Snapshot, filled = 4, largest = false) {
  Object.assign(table.board, { variant: "COIFFEUR", multiplier: 7, declaringTeam: "East–West", coiffeur: { cell: "SLALOM", play: { kind: "SLALOM", first: "BOTTOM_UP" } } });
  Object.assign(table.board.roundResult, {
    capotTeam: null,
    multiplier: 7,
    coiffeur: { cell: "SLALOM", play: { kind: "SLALOM", first: "BOTTOM_UP" } },
    northSouthAwarded: 0,
    eastWestAwarded: 679
  });
  // The Slalom East–West just wrote is in its slate.
  const written = slate(filled, largest);
  if (written.cells[1][6] === null) {
    written.cells[1][6] = 679;
    written.totals[1] += 679;
    written.deals += 1;
  }
  Object.assign(table.table, { variant: "COIFFEUR", target: 0, coiffeurSlate: written });
  if (table.match) Object.assign(table.match, { target: 0 });
  return table;
}
