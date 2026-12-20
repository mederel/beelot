// US-268: every variant, its defaults, and the game a first visit deals in each language.
import assert from "node:assert/strict";
import { test } from "vitest";
import { isMoroccanRules, VARIANTS } from "$lib/models/setup-form";
import { defaultSetupFor, firstVisitSetup, VARIANT_CATALOG } from "$lib/models/variant-catalog";

test("the catalog names every variant once, with its players", () => {
  assert.deepEqual(VARIANT_CATALOG.map((entry) => entry.variant).sort(), [...VARIANTS].sort());
  assert.equal(new Set(VARIANT_CATALOG.map((entry) => entry.slug)).size, 11);
  for (const entry of VARIANT_CATALOG) assert.match(entry.slug, /^[a-z-]+$/);
  const players = Object.fromEntries(VARIANT_CATALOG.map((entry) => [entry.slug, entry.players]));
  assert.deepEqual([players.klaberjass, players.differenzler, players.classic], [[2], [3, 4], [4]]);
});

test("each variant starts from its own target, never a universal 1,000", () => {
  const targets = Object.fromEntries(VARIANT_CATALOG.map((entry) => [entry.slug, defaultSetupFor(entry.variant).target]));
  assert.deepEqual(targets, {
    classic: 1000,
    contree: 2000,
    bela: 1000,
    bulgarian: 1000,
    klaberjass: 500,
    klaverjas: 1500,
    "bazar-blot": 301,
    pilotta: 351,
    schieber: 2500,
    coiffeur: 0,
    differenzler: 0
  });
  assert.equal(defaultSetupFor("PILOTTA").variant, "PILOTTA");
});

test("a first visit deals the game of its language, and Arabic the Moroccan rules", () => {
  const games = {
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
  } as const;
  for (const [language, variant] of Object.entries(games)) {
    const setup = firstVisitSetup(language as keyof typeof games);
    assert.equal(setup.variant, variant, language);
    assert.equal(isMoroccanRules(setup.classicRules), language === "ar", language);
    assert.equal(setup.difficulty, "RELAXED");
  }
});
