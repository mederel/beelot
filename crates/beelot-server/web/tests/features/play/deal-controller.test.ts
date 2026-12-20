// US-268: one creation in flight per tap; nothing is sent again unless the player asks.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";
import { ApiError } from "$lib/api/client";
import { createDealController, type DealState } from "$lib/features/play/deal-controller";
import { defaultSetupFor } from "$lib/models/variant-catalog";

function memory() {
  const data = new Map<string, string>();
  return {
    data,
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => (data.set(key, value), true),
    removeItem: (key: string) => (data.delete(key), true)
  };
}

const granted = { tableId: "t1", playerToken: "tok", stored: true };

function controller(createTable: (body: Record<string, unknown>) => Promise<typeof granted>, storage = memory()) {
  const states: DealState[] = [];
  const go = vi.fn();
  const keepSeat = vi.fn(() => true);
  const deal = createDealController({ createTable, storage, navigate: go, setPrivateSession: keepSeat, onchange: (state) => states.push(state) });
  return { deal, states, go, keepSeat, storage, last: () => states[states.length - 1] };
}

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

test("one request at a time: a second tap while dealing is ignored", async () => {
  let finish = (_: typeof granted) => {};
  const create = vi.fn(() => new Promise<typeof granted>((resolve) => (finish = resolve)));
  const { deal, go, last } = controller(create);
  const first = deal.deal(defaultSetupFor("BELA"), "solo");
  await deal.deal(defaultSetupFor("BELA"), "solo");
  assert.equal(create.mock.calls.length, 1);
  assert.equal(last().status, "dealing");
  finish(granted);
  await first;
  assert.deepEqual(go.mock.calls, [["/play/bot/bidding/t1"]]);
  assert.equal(last().status, "done");
});

test("a success is remembered and a crew table opens its lobby", async () => {
  const { deal, go, keepSeat, storage } = controller(async () => granted);
  await deal.deal(defaultSetupFor("CONTREE"), "crew", { playerName: "Zoé" });
  assert.deepEqual(go.mock.calls, [["/online/private/table/t1"]]);
  assert.equal(keepSeat.mock.calls.length, 1);
  assert.equal(JSON.parse(storage.data.get("beelot.recent-games")!)[0].variant, "CONTREE");
  assert.ok(![...storage.data.keys()].some((key) => key.startsWith("beelot.resume")));
});

test("a network failure or a 5xx keeps the choices and waits for Retry", async () => {
  for (const error of [new ApiError("slow", { network: true }), new ApiError("boom", { status: 500 })]) {
    const create = vi.fn().mockRejectedValueOnce(error).mockResolvedValue(granted);
    const { deal, go, storage, last } = controller(create);
    await deal.deal(defaultSetupFor("PILOTTA"), "solo");
    assert.deepEqual([last().status, last().message, last().canRetry], ["failed", error.message, true]);
    await vi.advanceTimersByTimeAsync(60_000);
    assert.equal(create.mock.calls.length, 1, "nothing is sent again by itself");
    assert.equal(storage.data.size, 0);
    await deal.retry();
    assert.deepEqual(create.mock.calls[1], create.mock.calls[0]);
    assert.equal(go.mock.calls.length, 1);
  }
});

test("a 429 holds Retry back for the time the server asks", async () => {
  const create = vi.fn().mockRejectedValue(new ApiError("too many", { status: 429, retryAfter: 30 }));
  const { deal, last } = controller(create);
  await deal.deal(defaultSetupFor("BELA"), "solo");
  assert.equal(last().canRetry, false);
  await deal.retry();
  assert.equal(create.mock.calls.length, 1);
  await vi.advanceTimersByTimeAsync(30_000);
  assert.equal(last().canRetry, true);
});

test("a refused request says why and offers another game, not Retry", async () => {
  for (const status of [400, 403, 409]) {
    const { deal, last } = controller(vi.fn().mockRejectedValue(new ApiError("no", { status })));
    await deal.deal(defaultSetupFor("BELA"), "solo");
    assert.deepEqual([last().status, last().message, last().canRetry], ["invalid", "no", false], String(status));
  }
});

test("a seat the browser cannot keep is a failure, and a memory it cannot keep only a warning", async () => {
  const lost = controller(async () => ({ ...granted, stored: false }));
  await lost.deal.deal(defaultSetupFor("BELA"), "solo");
  assert.equal(lost.last().status, "failed");
  assert.equal(lost.go.mock.calls.length, 0);
  const full = controller(async () => granted, { ...memory(), setItem: () => false });
  await full.deal.deal(defaultSetupFor("BELA"), "solo");
  assert.equal(full.go.mock.calls.length, 1);
  assert.equal(full.last().notRemembered, true);
});
