import assert from "node:assert/strict";
import { test } from "vitest";
import { DEFAULT_TEXT_SIZE, resolveTextSize, TEXT_SIZES } from "$lib/models/prefs";

test("the text size is normal until the player chooses another", () => {
  assert.equal(DEFAULT_TEXT_SIZE, "normal");
  assert.equal(resolveTextSize(null), "normal");
  assert.equal(resolveTextSize("huge"), "normal");
  assert.equal(resolveTextSize("toString"), "normal");
});

test("a stored size is kept, and each size is bigger than the one before", () => {
  assert.equal(resolveTextSize("large"), "large");
  assert.equal(resolveTextSize("extra-large"), "extra-large");
  assert.equal(TEXT_SIZES.normal, 1);
  assert.ok(TEXT_SIZES.large > TEXT_SIZES.normal);
  assert.ok(TEXT_SIZES["extra-large"] > TEXT_SIZES.large);
});
