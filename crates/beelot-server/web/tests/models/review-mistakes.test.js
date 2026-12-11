import { test } from "vitest";
import assert from "node:assert/strict";
import { mistakeIsPartners, mistakesAtStep } from "$lib/models/small";

const known = { TRUMPED_PARTNER: 1, BID_TOO_HIGH: 1, HELD_BACK_POINTS: 1 };
const mistakes = [
  { code: "BID_TOO_HIGH", seat: 1 },
  { code: "TRUMPED_PARTNER", seat: 2, trick: 2, position: 1 },
  { code: "HELD_BACK_POINTS", seat: 3, trick: 2, position: 0 },
  { code: "MADE_UP", seat: 1, trick: 2, position: 2 }
];

test("the deal shows the bids and a step the cards of its own trick, in the order played", () => {
  assert.deepEqual(
    mistakesAtStep(mistakes, 0, known).map((entry) => entry.code),
    ["BID_TOO_HIGH"]
  );
  assert.deepEqual(
    mistakesAtStep(mistakes, 3, known).map((entry) => entry.code),
    ["HELD_BACK_POINTS", "TRUMPED_PARTNER"]
  );
  assert.deepEqual(mistakesAtStep(mistakes, 4, known), []);
});

test("a code the client does not know is left out, and no answer shows nothing", () => {
  assert.ok(!mistakesAtStep(mistakes, 3, known).some((entry) => entry.code === "MADE_UP"));
  assert.deepEqual(mistakesAtStep(null, 3, known), []);
  assert.deepEqual(mistakesAtStep(undefined, 0, known), []);
  assert.deepEqual(mistakesAtStep([], 0, known), []);
});

test("the partner of the human sits across the table", () => {
  assert.equal(mistakeIsPartners(2, 0), true);
  assert.equal(mistakeIsPartners(0, 2), true);
  assert.equal(mistakeIsPartners(1, 0), false);
  assert.equal(mistakeIsPartners(3, 0), false);
});
