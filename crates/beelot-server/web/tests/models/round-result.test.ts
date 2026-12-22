import assert from "node:assert/strict";
import { test } from "vitest";
import { barFill, isSealed, roundScoreBars } from "$lib/models/round-result";

const round = { northSouthAwarded: 0, eastWestAwarded: 302, contractMade: false };
const match = { northSouth: 0, eastWest: 302, target: 1000 };

test("the bars start from the score before the round and end at the score after it", () => {
  assert.deepEqual(roundScoreBars({ match, round, board: { variant: "CLASSIC" } }), { target: 1000, before: [0, 0], after: [0, 302] });
});

test("a score never starts below zero, even when the awarded points are more than the match score", () => {
  const bars = roundScoreBars({ match: { northSouth: 10, eastWest: 0, target: 500 }, round: { ...round, northSouthAwarded: 40 }, board: { variant: "BELA" } });
  assert.deepEqual(bars!.before, [0, 0]);
});

test("Coiffeur and Differenzler have no bars, and neither has a match without a target", () => {
  assert.equal(roundScoreBars({ match, round, board: { variant: "COIFFEUR" } }), null);
  assert.equal(roundScoreBars({ match, round, board: { variant: "DIFFERENZLER" } }), null);
  assert.equal(roundScoreBars({ match: { ...match, target: 0 }, round, board: { variant: "CLASSIC" } }), null);
  assert.equal(roundScoreBars({ match: null, round, board: { variant: "CLASSIC" } }), null);
});

test("a made contract is sealed, a failed one and a Coiffeur cell are not", () => {
  assert.equal(isSealed({ contractMade: true }, { variant: "CLASSIC" }), true);
  assert.equal(isSealed({ contractMade: false }, { variant: "CLASSIC" }), false);
  assert.equal(isSealed({ contractMade: true }, { variant: "COIFFEUR" }), false);
  assert.equal(isSealed(null, { variant: "CLASSIC" }), false);
});

test("a bar's fill is the share of the target, from 0 to 1", () => {
  assert.equal(barFill(500, 1000), 0.5);
  assert.equal(barFill(1200, 1000), 1);
  assert.equal(barFill(-5, 1000), 0);
  assert.equal(barFill(5, 0), 0);
});
