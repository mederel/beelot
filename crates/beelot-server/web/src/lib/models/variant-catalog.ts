// Every variant the app plays (US-268): its address, players and search tags, the setup it starts from and the game a first
// visit deals in each language.
import type { Variant } from "$lib/api/types";
import type { Language } from "$lib/i18n/i18n.svelte";
import { DEFAULT_SETUP, defaultTarget, MOROCCAN_RULES, type Setup } from "./setup-form";

export interface VariantEntry {
  variant: Variant;
  slug: string;
  players: number[];
  /** Search words that no language translates. */
  tags: string[];
}

const entry = (variant: Variant, slug: string, tags: string, players: number[] = [4]): VariantEntry => ({ variant, slug, players, tags: tags.split(" ") });

export const VARIANT_CATALOG: VariantEntry[] = [
  entry("CLASSIC", "classic", "belote classic france"),
  entry("CONTREE", "contree", "belote contrée coinche france"),
  entry("BELA", "bela", "bela croatia bosnia serbia zvanje"),
  entry("BULGARIAN", "bulgarian", "belote bulgaria bulgarian"),
  entry("KLABERJASS", "klaberjass", "klaberjass two-player france", [2]),
  entry("KLAVERJAS", "klaverjas", "klaverjas netherlands amsterdam rotterdam jass"),
  entry("BAZAR_BLOT", "bazar-blot", "bazar-blot armenia belote"),
  entry("PILOTTA", "pilotta", "pilotta cyprus greece vida jass"),
  entry("SCHIEBER", "schieber", "schieber switzerland swiss jass"),
  entry("COIFFEUR", "coiffeur", "coiffeur switzerland swiss jass"),
  entry("DIFFERENZLER", "differenzler", "differenzler switzerland swiss jass", [3, 4])
];

export const catalogOf = (variant: Variant): VariantEntry => VARIANT_CATALOG.find((item) => item.variant === variant) as VariantEntry;

export function defaultSetupFor(variant: Variant): Setup {
  return { ...DEFAULT_SETUP, variant, target: defaultTarget(variant, DEFAULT_SETUP.multipliers) };
}

// The game the landing pages promise each language (routes/landing.rs).
export const FIRST_VISIT_VARIANT: Record<Language, Variant> = {
  en: "CLASSIC",
  fr: "CLASSIC",
  de: "SCHIEBER",
  it: "SCHIEBER",
  nl: "KLAVERJAS",
  hr: "BELA",
  bg: "BULGARIAN",
  hy: "BAZAR_BLOT",
  el: "PILOTTA",
  ar: "CLASSIC"
};

export function firstVisitSetup(language: Language): Setup {
  const setup = defaultSetupFor(FIRST_VISIT_VARIANT[language]);
  return language === "ar" ? { ...setup, classicRules: MOROCCAN_RULES } : setup;
}
