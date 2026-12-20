// Every variant the app plays (US-268): its address, players and search tags, the setup it starts from and the game a first
// visit deals in each language.
import type { Variant } from "$lib/api/types";
import type { Language } from "$lib/i18n/i18n.svelte";
import { DEFAULT_SETUP, defaultTarget, MOROCCAN_RULES, type Setup } from "./setup-form";

export interface VariantEntry {
  variant: Variant;
  slug: string;
  /** The name, a one-line summary and where it is played: keys of the dictionaries. */
  name: string;
  summary: string;
  region: string;
  cards: number;
  players: number[];
  /** Search words that no language translates. */
  tags: string[];
}

export const VARIANT_CATALOG: VariantEntry[] = [
  {
    variant: "CLASSIC",
    slug: "classic",
    name: "Classic Belote",
    summary: "Simple bid on the turned-up card",
    region: "France",
    cards: 32,
    players: [4],
    tags: "belote classic france".split(" ")
  },
  {
    variant: "CONTREE",
    slug: "contree",
    name: "Contrée",
    summary: "Auction from 80 to 160, with coinche",
    region: "France",
    cards: 32,
    players: [4],
    tags: "belote contrée coinche france".split(" ")
  },
  {
    variant: "BELA",
    slug: "bela",
    name: "Bela",
    summary: "Name the trump or say dalje, as in Croatia",
    region: "Croatia",
    cards: 32,
    players: [4],
    tags: "bela croatia bosnia serbia zvanje".split(" ")
  },
  {
    variant: "BULGARIAN",
    slug: "bulgarian",
    name: "Bulgarian Belot",
    summary: "Ranked games, from clubs to all trumps",
    region: "Bulgaria",
    cards: 32,
    players: [4],
    tags: "belote bulgaria bulgarian".split(" ")
  },
  {
    variant: "KLABERJASS",
    slug: "klaberjass",
    name: "Klaberjass",
    summary: "Two players, one opponent",
    region: "France",
    cards: 32,
    players: [2],
    tags: "klaberjass two-player france".split(" ")
  },
  {
    variant: "KLAVERJAS",
    slug: "klaverjas",
    name: "Klaverjas",
    summary: "Dutch rules, Amsterdams or Rotterdams, with roem and nat",
    region: "Netherlands",
    cards: 32,
    players: [4],
    tags: "klaverjas netherlands amsterdam rotterdam jass".split(" ")
  },
  {
    variant: "BAZAR_BLOT",
    slug: "bazar-blot",
    name: "Bazar Blot",
    summary: "Armenian rules: bid tens of points, contra and kaput",
    region: "Armenia",
    cards: 32,
    players: [4],
    tags: "bazar-blot armenia belote".split(" ")
  },
  {
    variant: "PILOTTA",
    slug: "pilotta",
    name: "Pilotta",
    summary: "Cypriot rules: bid tens of points, double and the Pilotta",
    region: "Cyprus",
    cards: 32,
    players: [4],
    tags: "pilotta cyprus greece vida jass".split(" ")
  },
  {
    variant: "SCHIEBER",
    slug: "schieber",
    name: "Schieber",
    summary: "Swiss Jass: choose the trump or push it to your partner",
    region: "Switzerland",
    cards: 36,
    players: [4],
    tags: "schieber switzerland swiss jass".split(" ")
  },
  {
    variant: "COIFFEUR",
    slug: "coiffeur",
    name: "Coiffeur",
    summary: "Swiss Jass: play every contract once and fill your slate",
    region: "Switzerland",
    cards: 36,
    players: [4],
    tags: "coiffeur switzerland swiss jass".split(" ")
  },
  {
    variant: "DIFFERENZLER",
    slug: "differenzler",
    name: "Differenzler",
    summary: "Swiss Jass for yourself: announce your points and hit them",
    region: "Switzerland",
    cards: 36,
    players: [3, 4],
    tags: "differenzler switzerland swiss jass".split(" ")
  }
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
