// The round result (US-271): whether a made contract is stamped like a seal, and where the score bars move from and to. No DOM.
// The match score in a snapshot already includes the round that has just ended, so the bars start at what it was before it.

export interface RoundScoreInput {
  match: { northSouth: number; eastWest: number; target?: number } | null | undefined;
  round: { northSouthAwarded: number; eastWestAwarded: number; contractMade: boolean } | null | undefined;
  board: { variant: string } | null | undefined;
}

export interface RoundScoreBars {
  target: number;
  before: [number, number];
  after: [number, number];
}

// Coiffeur writes into a slate and has no target; Differenzler has its own table (no bars either).
const NO_BARS = new Set(["COIFFEUR", "DIFFERENZLER"]);

export function roundScoreBars({ match, round, board }: RoundScoreInput): RoundScoreBars | null {
  if (!match || !round || !board || NO_BARS.has(board.variant)) return null;
  const target = match.target ?? 0;
  if (!Number.isFinite(target) || target <= 0) return null;
  const after: [number, number] = [match.northSouth, match.eastWest];
  const before: [number, number] = [Math.max(0, match.northSouth - round.northSouthAwarded), Math.max(0, match.eastWest - round.eastWestAwarded)];
  return { target, before, after };
}

// A made contract is stamped like a seal. A Coiffeur round is written in a cell, not made or failed, so it is not stamped.
export function isSealed(round: { contractMade: boolean } | null | undefined, board: { variant: string } | null | undefined): boolean {
  return Boolean(round?.contractMade) && board?.variant !== "COIFFEUR" && board?.variant !== "DIFFERENZLER";
}

// A bar's fill, from 0 to 1 of the target.
export const barFill = (score: number, target: number) => (target > 0 ? Math.min(1, Math.max(0, score / target)) : 0);
