// How many seats play a table: four, two in Klaberjass (US-219), and three or four in Differenzler (US-222).
export function seatCountOf(variant: string, players?: number): number {
  if (variant === "KLABERJASS") return 2;
  return variant === "DIFFERENZLER" && players === 3 ? 3 : 4;
}
