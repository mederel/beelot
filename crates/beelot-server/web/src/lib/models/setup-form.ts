// The setup sheet's logic (US-118): what each mode asks, what the device remembers per mode (US-102) and the request that
// starts the game.
import type { ClassicRules, KlaverjasRules, PilottaRules, Variant } from "$lib/api/types";
import { KEYS, readJson, setupKey, setupMemoryKey, writeJson, type Store } from "$lib/storage";
import { seatCountOf } from "./seat-count";
import type { SetupMode } from "./routes";

export const SETUP_MODES: SetupMode[] = ["solo", "pass", "crew"];

export interface Setup {
  variant: Variant;
  difficulty: "RELAXED" | "CHALLENGING";
  announcements: boolean;
  allTrumps: boolean;
  target: number;
  klaverjasRules: KlaverjasRules;
  pilottaRules: PilottaRules;
  /** Schieber (US-220): whether the contracts multiply the scores. */
  multipliers: boolean;
  /** Differenzler (US-222): how many play. */
  players: 3 | 4;
  /** The rule options of a Classic table (US-225): the Moroccan rules when chosen. */
  classicRules: ClassicRules;
}

/** The classic rules of a Classic Belote table (US-225). */
export const CLASSIC_RULES: ClassicRules = { direction: "CLOCKWISE", capotPoints: 250, belotePoints: 20, forcedJack: false };
/** The Moroccan rules (US-225): counter-clockwise, capot 252, forced take on an upturned jack. */
export const MOROCCAN_RULES: ClassicRules = { direction: "COUNTER_CLOCKWISE", capotPoints: 252, belotePoints: 20, forcedJack: true };

/** Whether the value is one of the two Classic rule presets (US-225). */
export function isClassicRules(value: unknown): value is ClassicRules {
  return (
    Boolean(value) &&
    ["CLOCKWISE", "COUNTER_CLOCKWISE"].includes((value as ClassicRules).direction) &&
    typeof (value as ClassicRules).capotPoints === "number" &&
    typeof (value as ClassicRules).belotePoints === "number" &&
    typeof (value as ClassicRules).forcedJack === "boolean"
  );
}

/** Whether the rules are the Moroccan ones (US-225). */
export function isMoroccanRules(rules: ClassicRules): boolean {
  return rules.direction === "COUNTER_CLOCKWISE" && rules.capotPoints === 252 && rules.forcedJack;
}

export const DEFAULT_SETUP: Setup = {
  variant: "CLASSIC",
  difficulty: "RELAXED",
  announcements: true,
  allTrumps: true,
  target: 1000,
  klaverjasRules: "AMSTERDAMS",
  pilottaRules: "PILOTTA",
  multipliers: true,
  players: 4,
  classicRules: CLASSIC_RULES
};
export const KLAVERJAS_RULES: KlaverjasRules[] = ["AMSTERDAMS", "ROTTERDAMS"];
export const PILOTTA_RULES: PilottaRules[] = ["PILOTTA", "VIDA"];
export const VARIANTS: Variant[] = ["CLASSIC", "CONTREE", "BELA", "BULGARIAN", "KLABERJASS", "KLAVERJAS", "BAZAR_BLOT", "PILOTTA", "SCHIEBER", "COIFFEUR", "DIFFERENZLER"];
export const TARGETS = [500, 1000, 1500, 2000];
// Bazar Blot is scored in tens ("sai"), so its targets are smaller (US-216).
export const BAZAR_BLOT_TARGETS = [101, 151, 201, 301];

// Pilotta is scored in tens too, from 101 to 401 (US-217).
export const PILOTTA_TARGETS = [101, 151, 201, 251, 301, 351, 401];

// Schieber (US-220): the contracts multiply the scores, so a match is longer; without the multipliers it is 1,000 or 1,500.
export const SCHIEBER_TARGETS = [1500, 2500, 3000];
export const SCHIEBER_SINGLE_TARGETS = [1000, 1500];

// The match targets players may choose for the variant; Schieber's depend on the multipliers.
// Coiffeur (US-221) has none: a match is twenty deals; nor has Differenzler (US-222), whose match is twelve.
const withoutTarget = (variant: string) => variant === "COIFFEUR" || variant === "DIFFERENZLER";

export function targetsOf(variant: string, multipliers = true): number[] {
  if (withoutTarget(variant)) return [];
  if (variant === "SCHIEBER") return multipliers ? SCHIEBER_TARGETS : SCHIEBER_SINGLE_TARGETS;
  if (variant === "BAZAR_BLOT") return BAZAR_BLOT_TARGETS;
  return variant === "PILOTTA" ? PILOTTA_TARGETS : TARGETS;
}

// The points a match is played to when the players choose nothing else: 2,000 in Contrée, 1,000 in Classic (US-130), 500 in
// Klaberjass (US-219), 1,500 in Klaverjas (US-213), 301 in Bazar Blot (US-216), 351 in Pilotta (US-217), 2,500 in Schieber
// with the multipliers and 1,000 without (US-220).
export function defaultTarget(variant: string, multipliers = true): number {
  if (withoutTarget(variant)) return 0;
  if (variant === "SCHIEBER") return multipliers ? 2500 : 1000;
  if (variant === "PILOTTA") return 351;
  if (variant === "BAZAR_BLOT") return 301;
  if (variant === "KLABERJASS") return 500;
  if (variant === "KLAVERJAS") return 1500;
  return variant === "CONTREE" ? 2000 : 1000;
}

const LEGACY_SOLO_KEY = KEYS.legacySoloSetup;

function isValidSetup(saved: any): saved is Setup {
  return (
    Boolean(saved) &&
    ["RELAXED", "CHALLENGING"].includes(saved.difficulty) &&
    VARIANTS.includes(saved.variant) &&
    typeof saved.announcements === "boolean" &&
    typeof saved.allTrumps === "boolean" &&
    (withoutTarget(saved.variant) || targetsOf(saved.variant, saved.multipliers !== false).includes(saved.target))
  );
}

function readSaved(storage: Store, key: string): any {
  return readJson(storage, key, null, (saved): saved is object => Boolean(saved) && typeof saved === "object");
}

/** A stored setup made complete, or null when it is not a valid one. */
export function normalizeSetup(saved: unknown): Setup | null {
  if (!isValidSetup(saved)) return null;
  const stored: any = saved;
  const { variant, difficulty, announcements, allTrumps, target } = saved;
  // A setup saved before the Klaverjas rule sets (US-214) plays the Amsterdam rules.
  const klaverjasRules = KLAVERJAS_RULES.includes(stored.klaverjasRules) ? stored.klaverjasRules : DEFAULT_SETUP.klaverjasRules;
  // And one saved before the Pilotta rule sets (US-217), the Cypriot rules.
  const pilottaRules = PILOTTA_RULES.includes(stored.pilottaRules) ? stored.pilottaRules : DEFAULT_SETUP.pilottaRules;
  // And one saved before Schieber (US-220), with the multipliers.
  const multipliers = stored.multipliers !== false;
  const players = stored.players === 3 ? 3 : 4;
  // A setup saved before the Classic rule options (US-225) plays the classic rules.
  const classicRules = isClassicRules(stored.classicRules) ? stored.classicRules : DEFAULT_SETUP.classicRules;
  return { variant, difficulty, announcements, allTrumps, target, klaverjasRules, pilottaRules, multipliers, players, classicRules };
}

/** What the earlier keys of a mode hold. A crew table only remembered its variant. */
export function legacySetup(storage: Store, mode: SetupMode): Setup | null {
  const saved = readSaved(storage, setupKey(mode)) ?? (mode === "solo" ? readSaved(storage, LEGACY_SOLO_KEY) : null);
  if (!saved) return null;
  if (mode === "crew") return VARIANTS.includes(saved.variant) ? { ...DEFAULT_SETUP, variant: saved.variant } : null;
  return normalizeSetup(saved);
}

/** The additive memory of a mode, as stored: its entries are checked by whoever reads them. */
export function storedMemory(storage: Store, mode: SetupMode): { lastSuccessful?: unknown; byVariant?: Record<string, unknown> } {
  return readSaved(storage, setupMemoryKey(mode)) ?? {};
}

// The choices of the last game created in this mode, else those last saved. Anything incomplete or invalid, or storage that
// is blocked, gives the defaults.
export function loadSetup(storage: Store, mode: SetupMode): Setup {
  if (!SETUP_MODES.includes(mode)) return DEFAULT_SETUP;
  return normalizeSetup(storedMemory(storage, mode).lastSuccessful) ?? legacySetup(storage, mode) ?? DEFAULT_SETUP;
}

// Storage may be blocked: the next setup then starts from the defaults.
export function saveSetup(storage: Store, mode: SetupMode, setup: Partial<Setup>): void {
  writeJson(storage, setupKey(mode), setup);
}

// Which parts of the sheet a mode shows.
export function setupBlocks(mode: SetupMode, variant: string) {
  const played = mode !== "crew";
  // Bela always plays its declarations ("zvanje"), so it has no switch for them (US-218); Klaberjass plays none (US-219), nor
  // does Klaverjas, whose roem is found in the tricks (US-213).
  return {
    seats: mode === "pass",
    owner: mode === "crew",
    bots: played,
    rules: played,
    // Coiffeur (US-221) plays no Weis and has no target.
    announcements: played && variant !== "BELA" && variant !== "KLABERJASS" && variant !== "KLAVERJAS" && !withoutTarget(variant),
    target: played && !withoutTarget(variant),
    players: played && variant === "DIFFERENZLER",
    allTrumps: played && variant === "CONTREE",
    klaverjasRules: played && variant === "KLAVERJAS",
    pilottaRules: played && variant === "PILOTTA",
    schieberRules: played && variant === "SCHIEBER",
    classicRules: played && variant === "CLASSIC"
  };
}

const trimmedOrNull = (name: unknown) => String(name ?? "").trim() || null;

export interface SetupValues extends Setup {
  seats: string[];
  playerName: string;
}

export function createRequest(mode: SetupMode, values: SetupValues): Record<string, unknown> {
  if (mode === "crew") return { kind: "PRIVATE", playerName: values.playerName, variant: values.variant };
  const request = {
    kind: "LOCAL",
    difficulty: values.difficulty,
    variant: values.variant,
    announcements: values.announcements,
    allTrumps: values.allTrumps,
    ...(withoutTarget(values.variant) ? {} : { target: values.target }),
    ...(values.variant === "DIFFERENZLER" ? { differenzlerPlayers: values.players } : {}),
    ...(values.variant === "KLAVERJAS" ? { klaverjasRules: values.klaverjasRules } : {}),
    ...(values.variant === "PILOTTA" ? { pilottaRules: values.pilottaRules } : {}),
    ...(values.variant === "SCHIEBER" ? { schieberRules: { multipliers: values.multipliers } } : {}),
    ...(values.variant === "CLASSIC" ? { classicRules: values.classicRules } : {})
  };
  const names = values.seats.slice(0, seatCountOf(values.variant, values.players)).map(trimmedOrNull);
  return mode === "pass" ? { ...request, seats: names } : request;
}

const setupPaths: Record<SetupMode, string> = { solo: "/play/bot", pass: "/play/local", crew: "/online/private/new" };
const setupHomes: Record<SetupMode, string> = { solo: "/", pass: "/", crew: "/online/private" };
const submitLabels: Record<SetupMode, string> = { solo: "Deal the cards", pass: "Start pass and play", crew: "Create private table" };

export const setupPath = (mode: SetupMode) => setupPaths[mode];
export const setupHome = (mode: SetupMode) => setupHomes[mode];
export const submitLabel = (mode: SetupMode) => submitLabels[mode];
