import { test } from "vitest";
import assert from "node:assert/strict";
import * as reconnect from "$lib/models/reconnect";

test("the missed moves are the rise of the table's moves counter, never below zero", () => {
  assert.equal(reconnect.missedMoves(5, 8), 3);
  assert.equal(reconnect.missedMoves(5, 5), 0);
  assert.equal(reconnect.missedMoves(8, 5), 0);
  assert.equal(reconnect.missedMoves(undefined, 5), 0);
  assert.equal(reconnect.missedMoves(5, NaN), 0);
});

test("the line says nothing for none, and one move or several otherwise", () => {
  assert.equal(reconnect.missedLine(0), null);
  assert.equal(reconnect.missedLine(-2), null);
  assert.equal(reconnect.missedLine("3"), null);
  assert.deepEqual(reconnect.missedLine(1), { key: "You missed 1 move", n: 1 });
  assert.deepEqual(reconnect.missedLine(3), { key: "You missed {n} moves", n: 3 });
});

test("the button waits ten seconds and the line stays five", () => {
  assert.equal(reconnect.BUTTON_DELAY_MS, 10000);
  assert.equal(reconnect.MISSED_LINE_MS, 5000);
});

test("the seat's status says why it is not connected, and nothing while it is (US-272)", () => {
  assert.equal(reconnect.seatStatusKey({ connectionState: "CONNECTED" }), null);
  assert.equal(reconnect.seatStatusKey(null), null);
  assert.equal(reconnect.seatStatusKey({ connectionState: "DISCONNECTED" }), "Disconnected");
  assert.equal(reconnect.seatStatusKey({ connectionState: "BOT_TAKEOVER", takingBack: false }), "Bot takeover");
  assert.equal(reconnect.seatStatusKey({ connectionState: "BOT_TAKEOVER", takingBack: true }), "A bot plays your seat until the next trick.");
});
