// The names the server's codes have on the Progress pages (US-068, US-276): variants, bot levels and modes. The variants'
// names are the catalogue's.
import { VARIANT_CATALOG } from "$lib/models/variant-catalog";

const LABELS: Record<string, string> = {
  ...Object.fromEntries(VARIANT_CATALOG.map((entry) => [entry.variant, entry.name])),
  RELAXED: "Relaxed",
  CHALLENGING: "Challenging",
  SOLO: "Against bots",
  PRIVATE: "Private table",
  PUBLIC: "Public table"
};

export const labelKey = (code: string): string => LABELS[code] ?? code;
