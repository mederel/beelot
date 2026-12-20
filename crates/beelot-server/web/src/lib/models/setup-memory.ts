// What is remembered once a game is created (US-268): the setup per mode and variant, the latest games and the favourites.
// Nothing here is written before the server has made the table, and none of it leaves the device.
import type { Variant } from "$lib/api/types";
import type { Language } from "$lib/i18n/i18n.svelte";
import { KEYS, readJson, setupKey, setupMemoryKey, writeJson, type Store } from "$lib/storage";
import type { SetupMode } from "./routes";
import { legacySetup, loadSetup, normalizeSetup, SETUP_MODES, type Setup, storedMemory, VARIANTS } from "./setup-form";
import { defaultSetupFor, firstVisitSetup } from "./variant-catalog";

export interface SetupMemory {
  version: 1;
  lastSuccessful: Setup;
  byVariant: Partial<Record<Variant, Setup>>;
}

export interface RecentGame {
  variant: Variant;
  mode: SetupMode;
}

const RECENT_MAX = 5;
const FAVORITES_MAX = 11;

/** A stored setup, only when it is valid and of this variant. A crew table's legacy value holds the variant alone. */
function ofVariant(setup: Setup | null, variant: Variant): Setup | null {
  return setup?.variant === variant ? setup : null;
}

export function loadSetupForVariant(storage: Store, mode: SetupMode, variant: Variant): Setup {
  return ofVariant(normalizeSetup(storedMemory(storage, mode).byVariant?.[variant]), variant) ?? ofVariant(legacySetup(storage, mode), variant) ?? defaultSetupFor(variant);
}

export function readRecent(storage: Store): RecentGame[] {
  const stored = readJson(storage, KEYS.recentGames, [], Array.isArray) as any[];
  const seen = new Set<string>();
  return stored
    .filter((game) => VARIANTS.includes(game?.variant) && SETUP_MODES.includes(game?.mode))
    .filter((game) => !seen.has(`${game.variant} ${game.mode}`) && seen.add(`${game.variant} ${game.mode}`))
    .slice(0, RECENT_MAX)
    .map(({ variant, mode }) => ({ variant, mode }));
}

export interface LastSuccessful {
  setup: Setup;
  mode: SetupMode;
  /** The latest game created, a setup saved earlier, or the game of the language on a first visit. */
  source: "recent" | "saved" | "language";
}

export function loadLastSuccessful(storage: Store, language: Language): LastSuccessful {
  const [latest] = readRecent(storage);
  if (latest) return { setup: loadSetupForVariant(storage, latest.mode, latest.variant), mode: latest.mode, source: "recent" };
  if (normalizeSetup(storedMemory(storage, "solo").lastSuccessful) ?? legacySetup(storage, "solo")) return { setup: loadSetup(storage, "solo"), mode: "solo", source: "saved" };
  return { setup: firstVisitSetup(language), mode: "solo", source: "language" };
}

/** Remembers a game the server has made; false when any of it could not be kept. */
export function recordSuccess(storage: Store, mode: SetupMode, setup: Setup): boolean {
  const byVariant = { ...storedMemory(storage, mode).byVariant, [setup.variant]: setup } as SetupMemory["byVariant"];
  const memory: SetupMemory = { version: 1, lastSuccessful: setup, byVariant };
  const latest: RecentGame = { variant: setup.variant, mode };
  const others = readRecent(storage).filter((game) => game.variant !== latest.variant || game.mode !== latest.mode);
  return (
    writeJson(storage, setupMemoryKey(mode), memory) &&
    // What the earlier version of the page reads, should it come back.
    writeJson(storage, setupKey(mode), mode === "crew" ? { variant: setup.variant } : setup) &&
    writeJson(storage, KEYS.recentGames, [latest, ...others].slice(0, RECENT_MAX))
  );
}

export function readFavorites(storage: Store): Variant[] {
  const stored = readJson(storage, KEYS.favoriteGames, [], Array.isArray) as Variant[];
  return [...new Set(stored.filter((variant) => VARIANTS.includes(variant)))].slice(0, FAVORITES_MAX);
}

export function toggleFavorite(storage: Store, variant: Variant): { favorites: Variant[]; saved: boolean } {
  const current = readFavorites(storage);
  const favorites = current.includes(variant) ? current.filter((item) => item !== variant) : [...current, variant].slice(0, FAVORITES_MAX);
  return { favorites, saved: writeJson(storage, KEYS.favoriteGames, favorites) };
}
