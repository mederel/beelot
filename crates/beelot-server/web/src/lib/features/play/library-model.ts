// Which games the library lists (US-268): a search over names, summaries and tags, and the filters.
import type { Variant } from "$lib/api/types";
import { VARIANT_CATALOG, type VariantEntry } from "$lib/models/variant-catalog";

export type LibraryFilter = "all" | "recent" | "favorites";

export interface LibraryQuery {
  q: string;
  filter: LibraryFilter;
  /** 0 for any number of players. */
  players: number;
}

const plain = (text: string) =>
  text
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLocaleLowerCase();

export function listGames({ q, filter, players }: LibraryQuery, recent: Variant[], favorites: Variant[], translate: (key: string) => string): VariantEntry[] {
  const wanted = plain(q.trim());
  const listed =
    filter === "recent"
      ? [...new Set(recent)].map((variant) => VARIANT_CATALOG.find((entry) => entry.variant === variant) as VariantEntry)
      : VARIANT_CATALOG.filter((entry) => filter === "all" || favorites.includes(entry.variant));
  return listed.filter(
    (entry) =>
      (!players || entry.players.includes(players)) && plain([translate(entry.name), translate(entry.summary), translate(entry.region), ...entry.tags].join(" ")).includes(wanted)
  );
}
