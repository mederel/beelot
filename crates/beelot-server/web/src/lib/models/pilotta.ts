// Pilotta (US-217): the server's code for each step of the double, named by the table's rule set: Cyprus's double and
// redouble, or the Greek Vida ladder of vida, kontra vida, third and fourth vida.
const CALL_CODES: Record<string, string[]> = {
  PILOTTA: ["call-double", "call-redouble"],
  VIDA: ["call-vida", "call-kontra-vida", "call-third-vida", "call-fourth-vida"]
};

// The code of the call that takes the double to `step` (1 to 4).
export function pilottaCallCode(rules: string | null | undefined, step: number): string {
  const codes = CALL_CODES[rules ?? "PILOTTA"] ?? CALL_CODES.PILOTTA;
  return codes[Math.min(Math.max(step, 1), codes.length) - 1];
}

// How many times the bid counts at the given step of the double: once undoubled, then 2, 4, 6 and 8.
export function pilottaMultiplier(doublings: number): number {
  return doublings > 0 ? 2 * doublings : 1;
}
