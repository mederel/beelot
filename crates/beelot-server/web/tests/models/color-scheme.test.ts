// US-268 (US-255): System, Day or Night, kept on the device and resolved against what the system asks for.
import assert from "node:assert/strict";
import { test } from "vitest";
import { effectiveScheme, readColorScheme, writeColorScheme } from "$lib/models/color-scheme";

function memory(initial: Record<string, string> = {}) {
  const data = new Map(Object.entries(initial));
  return {
    data,
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => (data.set(key, value), true),
    removeItem: (key: string) => (data.delete(key), true)
  };
}

test("an absent or unknown value means System", () => {
  assert.equal(readColorScheme(memory()), "system");
  assert.equal(readColorScheme(memory({ "beelot.color-scheme": "sepia" })), "system");
  for (const scheme of ["system", "light", "dark"]) assert.equal(readColorScheme(memory({ "beelot.color-scheme": scheme })), scheme);
});

test("a choice is written under its key, and a refused write says so", () => {
  const storage = memory();
  assert.equal(writeColorScheme(storage, "light"), true);
  assert.equal(storage.data.get("beelot.color-scheme"), "light");
  assert.equal(writeColorScheme({ ...storage, setItem: () => false }, "dark"), false);
});

test("System follows the system, Day and Night override it", () => {
  assert.equal(effectiveScheme("system", true), "dark");
  assert.equal(effectiveScheme("system", false), "light");
  assert.equal(effectiveScheme("light", true), "light");
  assert.equal(effectiveScheme("dark", false), "dark");
});
