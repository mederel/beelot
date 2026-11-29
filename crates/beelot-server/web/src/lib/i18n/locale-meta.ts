// The parts of a language that are not its dictionary: its suit names (under the French-suited and the Swiss card
// faces, US-220), its rank labels and how a card is named. They travel with the language's lazy chunk, not with the
// main bundle.
export interface LocaleMeta {
  suits: Record<string, string>;
  swissSuits?: Record<string, string>;
  rankLabels: Record<string, string>;
  cardName: (rank: string, suit: string) => string;
}

export const capitalise = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);
