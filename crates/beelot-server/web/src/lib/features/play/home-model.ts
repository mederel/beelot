// What the Play Home offers (US-268): the usual game, and how it is dealt. No DOM, no translation.
import type { Language } from "$lib/i18n/i18n.svelte";
import { loadLastSuccessful, type LastSuccessful } from "$lib/models/setup-memory";
import { catalogOf, type VariantEntry } from "$lib/models/variant-catalog";
import type { Store } from "$lib/storage";

export interface UsualGame extends LastSuccessful {
  entry: VariantEntry;
  /** The setup of this game, to change it. */
  change: string;
  action: "Deal now" | "Create private table";
}

export function usualGame(storage: Store, language: Language): UsualGame {
  const last = loadLastSuccessful(storage, language);
  const entry = catalogOf(last.setup.variant);
  return { ...last, entry, change: `/games/${entry.slug}?mode=${last.mode}`, action: last.mode === "crew" ? "Create private table" : "Deal now" };
}
