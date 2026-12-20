// US-268: what is remembered after a game is created: per mode and variant, the latest games and the favourites.
import assert from "node:assert/strict";
import { test } from "vitest";
import { loadSetup, saveSetup } from "$lib/models/setup-form";
import { loadLastSuccessful, loadSetupForVariant, readFavorites, readRecent, recordSuccess, toggleFavorite } from "$lib/models/setup-memory";
import { defaultSetupFor, VARIANT_CATALOG } from "$lib/models/variant-catalog";

function memory(initial: Record<string, string> = {}) {
  const data = new Map(Object.entries(initial));
  return {
    data,
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => (data.set(key, value), true),
    removeItem: (key: string) => (data.delete(key), true)
  };
}
const json = (value: unknown) => JSON.stringify(value);

test("a success is remembered for its mode and variant, and rollback-readable", () => {
  const storage = memory();
  const contree = { ...defaultSetupFor("CONTREE"), difficulty: "CHALLENGING" as const };
  assert.equal(recordSuccess(storage, "solo", contree), true);
  assert.equal(recordSuccess(storage, "solo", defaultSetupFor("BELA")), true);
  assert.equal(loadSetup(storage, "solo").variant, "BELA");
  assert.equal(loadSetupForVariant(storage, "solo", "CONTREE").difficulty, "CHALLENGING");
  assert.equal(JSON.parse(storage.data.get("beelot.setup.solo")!).variant, "BELA");
  assert.equal(recordSuccess(storage, "crew", contree), true);
  assert.deepEqual(JSON.parse(storage.data.get("beelot.setup.crew")!), { variant: "CONTREE" });
  assert.ok(![...storage.data.keys()].some((key) => key.startsWith("beelot.resume")));
});

test("an old UI's write neither erases the additive memory nor stands in for another variant", () => {
  const storage = memory();
  recordSuccess(storage, "solo", { ...defaultSetupFor("CONTREE"), difficulty: "CHALLENGING" });
  saveSetup(storage, "solo", defaultSetupFor("KLAVERJAS"));
  assert.equal(loadSetupForVariant(storage, "solo", "CONTREE").difficulty, "CHALLENGING");
  assert.equal(loadSetup(storage, "solo").variant, "CONTREE");
  assert.equal(loadSetupForVariant(storage, "solo", "KLAVERJAS").variant, "KLAVERJAS");
  assert.deepEqual(loadSetupForVariant(storage, "solo", "BELA"), defaultSetupFor("BELA"));
});

test("legacy values are read for their own variant only, and reading writes nothing", () => {
  const solo = memory({ "beelot.bot-game": json({ ...defaultSetupFor("CONTREE"), difficulty: "CHALLENGING" }) });
  assert.equal(loadSetupForVariant(solo, "solo", "CONTREE").difficulty, "CHALLENGING");
  assert.equal(loadSetupForVariant(solo, "solo", "CLASSIC").difficulty, "RELAXED");
  const crew = memory({ "beelot.setup.crew": json({ variant: "PILOTTA" }) });
  assert.equal(loadSetupForVariant(crew, "crew", "PILOTTA").variant, "PILOTTA");
  assert.equal(solo.data.size, 1);
  assert.equal(crew.data.size, 1);
});

test("corrupt and partial values give the defaults", () => {
  const storage = memory({ "beelot.setup-memory-solo": "{", "beelot.recent-games": json([{ variant: "NOPE", mode: "solo" }, 3]), "beelot.favorite-games": json("CONTREE") });
  assert.deepEqual(loadSetupForVariant(storage, "solo", "BELA"), defaultSetupFor("BELA"));
  assert.deepEqual(readRecent(storage), []);
  assert.deepEqual(readFavorites(storage), []);
  const partial = memory({ "beelot.setup-memory-pass": json({ version: 1, lastSuccessful: { variant: "BELA" }, byVariant: { BELA: 4 } }) });
  assert.deepEqual(loadSetupForVariant(partial, "pass", "BELA"), defaultSetupFor("BELA"));
});

test("Recent keeps five pairs, newest first, without duplicates", () => {
  const storage = memory();
  for (const entry of VARIANT_CATALOG.slice(0, 6)) recordSuccess(storage, "solo", defaultSetupFor(entry.variant));
  recordSuccess(storage, "solo", defaultSetupFor("CONTREE"));
  assert.deepEqual(
    readRecent(storage).map((game) => game.variant),
    ["CONTREE", "KLAVERJAS", "KLABERJASS", "BULGARIAN", "BELA"]
  );
});

test("favorites are explicit, unique and at most eleven", () => {
  const storage = memory();
  assert.deepEqual(toggleFavorite(storage, "BELA"), { favorites: ["BELA"], saved: true });
  assert.deepEqual(toggleFavorite(storage, "BELA"), { favorites: [], saved: true });
  storage.data.set("beelot.favorite-games", json(["BELA", "BELA", "NOPE"]));
  assert.deepEqual(readFavorites(storage), ["BELA"]);
  for (const entry of VARIANT_CATALOG) if (entry.variant !== "BELA") toggleFavorite(storage, entry.variant);
  assert.equal(readFavorites(storage).length, 11);
});

test("the latest success selects mode and variant across modes; then a saved solo; then the language", () => {
  const first = loadLastSuccessful(memory(), "nl");
  assert.deepEqual([first.setup.variant, first.mode, first.source], ["KLAVERJAS", "solo", "language"]);
  const legacy = memory({ "beelot.setup.solo": json(defaultSetupFor("CONTREE")), "beelot.setup.pass": json(defaultSetupFor("BELA")) });
  const saved = loadLastSuccessful(legacy, "nl");
  assert.deepEqual([saved.setup.variant, saved.mode, saved.source], ["CONTREE", "solo", "saved"]);
  recordSuccess(legacy, "pass", defaultSetupFor("PILOTTA"));
  const recent = loadLastSuccessful(legacy, "nl");
  assert.deepEqual([recent.setup.variant, recent.mode, recent.source], ["PILOTTA", "pass", "recent"]);
});

test("a refused write is reported, and blocked storage gives safe defaults", () => {
  const full = { ...memory(), setItem: () => false };
  assert.equal(recordSuccess(full, "solo", defaultSetupFor("BELA")), false);
  const blocked = { getItem: () => null, setItem: () => false, removeItem: () => false };
  assert.equal(loadLastSuccessful(blocked, "en").setup.variant, "CLASSIC");
  assert.equal(toggleFavorite(blocked, "BELA").saved, false);
});
