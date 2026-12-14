// The setup sheet's logic (US-118): what each mode asks, what the device remembers per mode (US-102) and the request that
// starts the game.
import type { ClassicRules, KlaverjasRules, PilottaRules } from "$lib/api/types";
import { KEYS, readJson, setupKey, writeJson, type Store } from "$lib/storage";
import { seatCountOf } from "./seat-count";
import type { SetupMode } from "./routes";

export const SETUP_MODES: SetupMode[] = ["solo", "pass", "crew"];

export interface Setup {
  variant: "CLASSIC" | "CONTREE" | "BELA" | "BULGARIAN" | "KLABERJASS" | "KLAVERJAS" | "BAZAR_BLOT" | "PILOTTA" | "SCHIEBER" | "COIFFEUR" | "DIFFERENZLER";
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
export const VARIANTS = ["CLASSIC", "CONTREE", "BELA", "BULGARIAN", "KLABERJASS", "KLAVERJAS", "BAZAR_BLOT", "PILOTTA", "SCHIEBER", "COIFFEUR", "DIFFERENZLER"];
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

// The choices last made in this mode. A crew table only remembers its variant. Anything incomplete or invalid, or storage
// that is blocked, gives the defaults.
export function loadSetup(storage: Store, mode: SetupMode): Setup {
  if (!SETUP_MODES.includes(mode)) return DEFAULT_SETUP;
  const saved = readSaved(storage, setupKey(mode)) ?? (mode === "solo" ? readSaved(storage, LEGACY_SOLO_KEY) : null);
  if (!saved) return DEFAULT_SETUP;
  if (mode === "crew") return VARIANTS.includes(saved.variant) ? { ...DEFAULT_SETUP, variant: saved.variant } : DEFAULT_SETUP;
  if (!isValidSetup(saved)) return DEFAULT_SETUP;
  const { variant, difficulty, announcements, allTrumps, target } = saved;
  // A setup saved before the Klaverjas rule sets (US-214) plays the Amsterdam rules.
  const klaverjasRules = KLAVERJAS_RULES.includes(saved.klaverjasRules) ? saved.klaverjasRules : DEFAULT_SETUP.klaverjasRules;
  // And one saved before the Pilotta rule sets (US-217), the Cypriot rules.
  const pilottaRules = PILOTTA_RULES.includes(saved.pilottaRules) ? saved.pilottaRules : DEFAULT_SETUP.pilottaRules;
  // And one saved before Schieber (US-220), with the multipliers.
  const multipliers = saved.multipliers !== false;
  const players = saved.players === 3 ? 3 : 4;
  // A setup saved before the Classic rule options (US-225) plays the classic rules.
  const classicRules = isClassicRules(saved.classicRules) ? saved.classicRules : DEFAULT_SETUP.classicRules;
  return { variant, difficulty, announcements, allTrumps, target, klaverjasRules, pilottaRules, multipliers, players, classicRules };
}

// Storage may be blocked: the next setup then starts from the defaults.
export function saveSetup(storage: Store, mode: SetupMode, setup: Partial<Setup>): void {
  writeJson(storage, setupKey(mode), setup);
}

// The setup with another variant. A target still at the previous variant's default follows the new variant's default
// (US-130), as does one the new variant does not offer (Bazar Blot's are in tens, US-216).
export function withVariant(setup: Setup, variant: Setup["variant"]): Setup {
  const keeps = setup.target !== defaultTarget(setup.variant, setup.multipliers) && targetsOf(variant, setup.multipliers).includes(setup.target);
  return { ...setup, variant, target: keeps ? setup.target : defaultTarget(variant, setup.multipliers) };
}

// The two modes the home hero offers (US-248). They are the variant of the solo setup, so that the setup sheet opens with
// the choice made there and one device remembers one choice. Another variant, chosen in the sheet, leaves the hero with
// no mode selected.
export const HERO_MODES = ["CLASSIC", "CONTREE"] as const;
export type HeroMode = (typeof HERO_MODES)[number];

export function heroMode(storage: Store): HeroMode | null {
  const { variant } = loadSetup(storage, "solo");
  return (HERO_MODES as readonly string[]).includes(variant) ? (variant as HeroMode) : null;
}

export function rememberHeroMode(storage: Store, variant: HeroMode): void {
  const next = withVariant(loadSetup(storage, "solo"), variant);
  const { difficulty, announcements, allTrumps, target, klaverjasRules, pilottaRules, multipliers, players, classicRules } = next;
  saveSetup(storage, "solo", { variant, difficulty, announcements, allTrumps, target, klaverjasRules, pilottaRules, multipliers, players, classicRules });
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
