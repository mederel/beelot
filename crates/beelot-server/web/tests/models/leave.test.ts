import assert from "node:assert/strict";
import { test } from "vitest";
import { leaveConfirmation, leaveDestination } from "$lib/models/small";

test("a confirmed leave goes to Play, not to a game's setup or the library (US-272)", () => {
  assert.equal(leaveDestination("/games/contree"), "/");
  assert.equal(leaveDestination("/games"), "/");
  assert.equal(leaveDestination("/play/bot"), "/");
  assert.equal(leaveDestination("/play/local"), "/");
  assert.equal(leaveDestination("/stats"), "/stats");
  assert.equal(leaveDestination("/online/private"), "/online/private");
  assert.equal(leaveDestination("/"), "/");
});

test("the leave question names the bot takeover online and the abandoned game solo", () => {
  assert.equal(leaveConfirmation({ kind: "online", matchComplete: false })?.message, "If you stay away, a bot will take over your seat.");
  assert.equal(leaveConfirmation({ kind: "solo", matchComplete: false })?.message, "The game will be abandoned.");
  assert.equal(leaveConfirmation({ kind: "online", matchComplete: true }), null);
});
