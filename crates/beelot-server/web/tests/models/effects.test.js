import { test } from "vitest";
import assert from "node:assert/strict";
import { resolveEffectsLevel } from "$lib/models/prefs";

test("a stored choice beats the system setting", () => {
  assert.equal(resolveEffectsLevel("off", null), "off");
  assert.equal(resolveEffectsLevel("reduced", null), "reduced");
  assert.equal(resolveEffectsLevel("full", null), "full");
});

test("without a stored choice the table is Full, or Reduced when the system asks for less motion (US-207)", () => {
  assert.equal(resolveEffectsLevel(null, null), "full");
  assert.equal(resolveEffectsLevel(null, null, false), "full");
  assert.equal(resolveEffectsLevel(null, null, true), "reduced");
  assert.equal(resolveEffectsLevel(undefined, undefined, true), "reduced");
});

// US-268: the system's request now wins while it lasts; the stored choice is kept and applies again when it ends.
test("a system that asks for less motion forces Reduced over any stored choice", () => {
  for (const stored of ["full", "off", "reduced", null]) assert.equal(resolveEffectsLevel(stored, null, true), "reduced", String(stored));
  assert.equal(resolveEffectsLevel("full", null, false), "full");
  assert.equal(resolveEffectsLevel("off", null, false), "off");
});

test("an invalid stored value is treated as unset", () => {
  assert.equal(resolveEffectsLevel("banana", null, true), "reduced");
  assert.equal(resolveEffectsLevel("banana", null), "full");
});

test("the legacy reduce-motion key migrates to reduced", () => {
  assert.equal(resolveEffectsLevel(null, "true"), "reduced");
  assert.equal(resolveEffectsLevel(null, "false"), "full");
});

test("the new key wins over the legacy key", () => {
  assert.equal(resolveEffectsLevel("full", "true"), "full");
});
