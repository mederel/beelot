// US-275: every variant has its rules and card order, and the search finds them in the reader's words.
import assert from "node:assert/strict";
import { test } from "vitest";
import { rulesOf, searchRules, variantOfSlug } from "$lib/features/learn/rules-content";
import { VARIANT_CATALOG } from "$lib/models/variant-catalog";

const identity = (key: string) => key;

test("each of the eleven variants has card orders and rules of its own", () => {
  assert.equal(VARIANT_CATALOG.length, 11);
  for (const { variant } of VARIANT_CATALOG) {
    const { orders, sections } = rulesOf(variant);
    assert.ok(orders.length >= 2, variant);
    assert.ok(
      sections.some((section) => section.texts.length > 0),
      variant
    );
    assert.equal(sections.filter((section) => section.play).length, 1, `${variant} says which card may be played, once`);
  }
});

test("the section on which card may be played is the variant's own", () => {
  for (const variant of ["SCHIEBER", "COIFFEUR", "DIFFERENZLER"] as const) {
    const name = VARIANT_CATALOG.find((entry) => entry.variant === variant)!.name;
    assert.equal(rulesOf(variant).sections.find((section) => section.play)?.title, `${name} variant`);
  }
});

test("the 36-card games order nine ranks, the others eight", () => {
  for (const { variant, cards } of VARIANT_CATALOG) {
    for (const order of rulesOf(variant).orders) assert.equal(order.ranks.length, cards === 36 ? 9 : 8, `${variant} ${order.label}`);
  }
});

test("Undenufe puts the six on top, and Differenzler has no such direction", () => {
  assert.equal(rulesOf("SCHIEBER").orders.find((order) => order.label === "Undenufe")?.ranks[0], "6");
  assert.ok(!rulesOf("DIFFERENZLER").orders.some((order) => order.label === "Undenufe"));
});

test("the search reads names, rule text and tags, ignoring case and accents", () => {
  const slugs = (q: string) => searchRules(q, identity).map((entry) => entry.slug);
  assert.equal(slugs("").length, 11);
  assert.deepEqual(slugs("CONTREE coinche").includes("contree"), true);
  assert.ok(slugs("rotterdam").includes("klaverjas"));
  assert.deepEqual(slugs("zzzz"), []);
});

test("an unknown game of the address is none", () => {
  assert.equal(variantOfSlug("schieber"), "SCHIEBER");
  assert.equal(variantOfSlug("poker"), null);
  assert.equal(variantOfSlug(undefined), null);
});
