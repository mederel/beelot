// The progress chart of the costly cards (US-243): points by week, only for the weeks that have rounds.
import assert from "node:assert/strict";
import { test } from "vitest";
import { kindRows, showChart, trendPoints } from "$lib/models/mistake-trend";

const week = (monday, rounds, costly) => ({ week: monday, rounds, costly, pointsLost: costly * 12 });

test("the rate is the costly cards per round", () => {
  const points = trendPoints([week("2026-12-07", 4, 2), week("2026-12-14", 2, 3)], 200, 40);
  assert.deepEqual(
    points.map((point) => point.rate),
    [0.5, 1.5]
  );
});

test("a week without rounds is not a point, and leaves a gap", () => {
  const points = trendPoints([week("2026-11-23", 1, 1), week("2026-12-14", 1, 1)], 300, 40);
  assert.equal(points.length, 2);
  // Three weeks apart: the points are at the two ends of the box, not squeezed together.
  assert.equal(points[0].x, 0);
  assert.equal(points[1].x, 300);
});

test("the best rate is lowest on the chart and the worst is at the top", () => {
  const [low, high] = trendPoints([week("2026-12-07", 2, 0), week("2026-12-14", 2, 4)], 200, 40);
  assert.ok(low.y > high.y);
  assert.ok(low.y <= 40 && high.y >= 0);
});

test("one week is one point in the middle, and no week is none", () => {
  const [only] = trendPoints([week("2026-12-07", 3, 3)], 200, 40);
  assert.equal(only.x, 100);
  assert.deepEqual(trendPoints([], 200, 40), []);
});

test("the chart needs three weeks", () => {
  assert.equal(showChart([week("2026-12-07", 1, 0), week("2026-12-14", 1, 0)]), false);
  assert.equal(showChart([week("2026-11-30", 1, 0), week("2026-12-07", 1, 0), week("2026-12-14", 1, 0)]), true);
  assert.equal(showChart([]), false);
});

test("the kinds keep the server's order and drop none", () => {
  const kinds = [
    { reason: "GIVE_POINTS", count: 3 },
    { reason: "WIN_CHEAPLY", count: 1 }
  ];
  assert.deepEqual(kindRows(kinds), kinds);
  assert.deepEqual(kindRows(undefined), []);
});
