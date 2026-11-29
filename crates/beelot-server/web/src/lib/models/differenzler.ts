// Differenzler (US-222), where everyone plays for themselves: the prediction a player may send, and each seat's row of
// the scores. No DOM, no translation.
import type { Snapshot } from "$lib/api/types";

export const MAX_PREDICTION = 157;

// The prediction typed in the field, or null when it is not a whole number from 0 to 157.
export function validPrediction(text: string): number | null {
  // An Arabic keyboard writes the Arabic-Indic digits (US-224).
  const typed = text.trim().replace(/[٠-٩]/g, (digit) => String(digit.charCodeAt(0) - 0x660));
  if (!/^\d{1,3}$/.test(typed)) return null;
  const value = Number(typed);
  return value <= MAX_PREDICTION ? value : null;
}

// The prediction a step button leaves: from what is typed, or from 0, within the bounds.
export function stepPrediction(text: string, step: number): number {
  return Math.min(MAX_PREDICTION, Math.max(0, (validPrediction(text) ?? 0) + step));
}

export interface DifferenzlerRow {
  seat: number;
  name: string;
  prediction: number | null;
  taken: number;
  /** The deal's penalty, once the deal is over. */
  penalty: number | null;
  total: number;
  /** The final place, once the match is over. */
  place: number | null;
  mine: boolean;
}

// The seats in table order, or null at another table. On a shared device the row of whoever holds it is the viewer's.
export function differenzlerRows(snapshot: Snapshot): DifferenzlerRow[] | null {
  const game = snapshot.differenzler;
  if (!game) return null;
  const viewer = snapshot.board?.currentPlayerIndex ?? snapshot.bidding?.currentPlayerIndex ?? snapshot.you ?? null;
  const over = Boolean(snapshot.board?.roundResult);
  return game.seats.map((row, seat) => ({
    seat,
    name: snapshot.table.seats.find((item) => item.position === seat)?.name ?? "",
    prediction: row.prediction,
    taken: row.taken,
    penalty: over && row.prediction !== null ? Math.abs(row.prediction - row.taken) : null,
    total: row.total,
    place: row.place,
    mine: seat === viewer
  }));
}

// The rows from first place to last.
export function rankedRows(rows: DifferenzlerRow[]): DifferenzlerRow[] {
  return [...rows].sort((left, right) => (left.place ?? rows.length + 1) - (right.place ?? rows.length + 1) || left.seat - right.seat);
}

// A Differenzler match of the history: the viewer's place and total, and the others from first to last; null for a team
// match. Places are unique, so the viewer is the player holding theirs.
export function individualRecent(match: { place?: number; teamScore: number; players?: { name: string; score: number; place: number }[] }) {
  if (match.place === undefined || !match.players) return null;
  const others = [...match.players].filter((player) => player.place !== match.place).sort((left, right) => left.place - right.place);
  return { place: match.place, total: match.teamScore, others: others.map(({ name, score }) => ({ name, score })) };
}
