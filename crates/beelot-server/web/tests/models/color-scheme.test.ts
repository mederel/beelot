// US-268 (US-255): System, Day or Night, kept on the device and resolved against what the system asks for.
import assert from "node:assert/strict";
import { test } from "vitest";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import { effectiveScheme, readColorScheme, writeColorScheme } from "$lib/models/color-scheme";
import manifest from "$lib/models/route-manifest.json";
import { KEYS } from "$lib/storage";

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

// /scheme.js runs before the app, so that a forced scheme never flashes.
function early(stored: Record<string, string>) {
  const dataset: Record<string, string> = {};
  runInNewContext(readFileSync("public/scheme.js", "utf8"), { document: { documentElement: { dataset } }, localStorage: { getItem: (key: string) => stored[key] ?? null } });
  return dataset;
}

test("the early script applies a forced scheme and the stored theme, under the keys of storage.ts", () => {
  assert.deepEqual(early({ [KEYS.colorScheme]: "light", [KEYS.theme]: "ruby" }), { scheme: "light", theme: "ruby" });
  assert.deepEqual(early({ [KEYS.colorScheme]: "system" }), {});
  assert.doesNotThrow(() => runInNewContext(readFileSync("public/scheme.js", "utf8"), {}));
  const html = readFileSync("index.html", "utf8");
  assert.match(html, /<script src="\/scheme\.js"><\/script>/);
});

/** The colour tokens of the block that follows `marker` in tokens.css. */
function tokens(marker: string): Record<string, string> {
  const css = readFileSync("src/lib/design-system/tokens.css", "utf8");
  const start = css.indexOf(`/* ${marker} */`);
  assert.ok(start >= 0, marker);
  const block = css.slice(start, css.indexOf("\n}", start));
  return Object.fromEntries([...block.matchAll(/--([a-z0-9-]+): (#[0-9a-f]{6});/g)].map((found) => [found[1], found[2]]));
}

function contrast(a: string, b: string): number {
  const luminance = (hex: string) => {
    const [r, g, blue] = [1, 3, 5]
      .map((index) => parseInt(hex.slice(index, index + 2), 16) / 255)
      .map((value) => (value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * blue;
  };
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (light + 0.05) / (dark + 0.05);
}

test("Club Honey's text reads at 4.5:1 by day and by night", () => {
  for (const marker of ["club night", "club day"]) {
    const t = tokens(marker);
    for (const background of ["color-night-900", "color-night-800", "color-night-700"])
      for (const text of ["color-ink", "color-muted", "color-faint", "text-honey-soft", "text-honey", "text-violet-soft", "text-violet", "text-mint", "text-coral"]) {
        const value = contrast(t[text], t[background]);
        assert.ok(value >= 4.5, `${marker}: ${text} on ${background} is ${value.toFixed(2)}`);
      }
  }
});

// US-278: every theme key has both schemes. The six non-comic keys share the Club Day chrome tokens,
// so the same contrast matrix covers them; their own felt tokens are checked below.
test("every theme key's Day chrome reads at 4.5:1", () => {
  const css = readFileSync("src/lib/design-system/tokens.css", "utf8");
  const marker = "Day for every other theme key";
  const start = css.indexOf(marker);
  assert.ok(start >= 0, marker);
  const blockStart = css.indexOf("{", css.indexOf(":root:is(", start));
  const blockEnd = css.indexOf("\n}", blockStart);
  const block = css.slice(blockStart, blockEnd);
  const t = Object.fromEntries([...block.matchAll(/--([a-z0-9-]+): (#[0-9a-f]{6});/g)].map((found) => [found[1], found[2]]));
  for (const background of ["color-night-900", "color-night-800", "color-night-700"])
    for (const text of ["color-ink", "color-muted", "color-faint", "text-honey-soft", "text-honey", "text-violet-soft", "text-violet", "text-mint", "text-coral"]) {
      const value = contrast(t[text], t[background]);
      assert.ok(value >= 4.5, `shared day: ${text} on ${background} is ${value.toFixed(2)}`);
    }
});

// US-278: each non-comic theme's Day felt keeps paper-white cards readable (4.5:1 against the card face).
test("every theme's Day felt keeps card faces readable", () => {
  const cardFace = "#fffaf0";
  const dayFelts: Record<string, [string, string]> = {
    comic: ["#0e4f41", "#072a22"],
    "classic-green": ["#157b57", "#073829"],
    midnight: ["#102242", "#050814"],
    sunset: ["#a03c81", "#37144b"],
    forest: ["#386037", "#142415"],
    ruby: ["#8f1437", "#370414"],
    gilded: ["#24221d", "#070705"]
  };
  for (const [theme, [feltA, feltB]] of Object.entries(dayFelts)) {
    for (const felt of [feltA, feltB]) {
      const value = contrast(cardFace, felt);
      assert.ok(value >= 4.5, `${theme}: card on felt ${felt} is ${value.toFixed(2)}`);
    }
  }
});

// A table is dark in both schemes, so the early script marks it before the first paint, from the address alone.
test("the early script marks the table addresses of the route manifest, and no other", () => {
  const view = (pathname: string) => {
    const dataset: Record<string, string> = {};
    runInNewContext(readFileSync("public/scheme.js", "utf8"), { document: { documentElement: { dataset } }, localStorage: { getItem: () => null }, location: { pathname } });
    return dataset.view;
  };
  const routes = manifest.routes as { path: string; class: string; preload?: boolean }[];
  for (const route of routes.filter((entry) => entry.class === "spa")) {
    const concrete = route.path.replace("{slug}", "bela").replace(/\{[a-z]+\}/, "abc");
    assert.equal(view(concrete), route.preload ? "table" : undefined, concrete);
  }
});
