// US-283: the direct-deal link replaces its own address with the table, so a refresh never deals a second game.
import assert from "node:assert/strict";
import { test, vi } from "vitest";
import { createDealController } from "$lib/features/play/deal-controller";
import { defaultSetupFor } from "$lib/models/variant-catalog";

test("a direct deal opens its table once, and a second call while it is open deals nothing", async () => {
  const createTable = vi.fn(async () => ({ tableId: "t9", playerToken: "tok", stored: true }));
  const navigate = vi.fn();
  const storage = { getItem: () => null, setItem: () => true, removeItem: () => true };
  const deal = createDealController({ createTable, storage, navigate, setPrivateSession: () => true, onchange: () => {} });
  await Promise.all([deal.deal(defaultSetupFor("BELA"), "solo"), deal.deal(defaultSetupFor("BELA"), "solo")]);
  assert.equal(createTable.mock.calls.length, 1);
  assert.deepEqual(navigate.mock.calls, [["/play/bot/bidding/t9"]]);
});
