// US-268: every variant can be found, filtered, starred and chosen, and Back finds the library as it was left.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";
import manifest from "$lib/models/route-manifest.json";
import { isKnownRoute, routeFor } from "$lib/models/routes";
import { VARIANT_CATALOG } from "$lib/models/variant-catalog";

let close: () => void = () => {};

beforeEach(() => {
  localStorage.clear();
  history.replaceState({}, "", "/games");
  window.scrollTo = vi.fn() as never;
  window.matchMedia = ((query: string) => ({ matches: query.includes("reduce"), media: query, addEventListener() {}, removeEventListener() {} })) as never;
  vi.resetModules();
});

afterEach(() => {
  close();
  close = () => {};
  document.body.replaceChildren();
});

async function show() {
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage("en");
  await i18n.setLanguage("en");
  const { router } = await import("$lib/stores/router.svelte");
  router.path = "/games";
  const { flushSync, mount, unmount } = await import("svelte");
  const { default: Library } = await import("$lib/features/play/GameLibrary.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(Library, { target });
  close = () => unmount(app);
  flushSync();
  const names = () => [...target.querySelectorAll(".tile strong")].map((node) => node.textContent);
  const type = (value: string) => {
    const search = target.querySelector<HTMLInputElement>('input[type="search"]')!;
    search.value = value;
    search.dispatchEvent(new Event("input", { bubbles: true }));
    flushSync();
  };
  const choose = (selector: string) => {
    target.querySelector<HTMLInputElement>(selector)!.click();
    flushSync();
  };
  return { target, router, names, type, choose, flushSync };
}

test("the slugs of the routes are the catalog's, and an unknown one is not found", () => {
  const setup = manifest.routes.find((route) => route.path === "/games/{slug}") as unknown as { slugs: string[] };
  assert.deepEqual([...setup.slugs].sort(), VARIANT_CATALOG.map((entry) => entry.slug).sort());
  assert.equal(routeFor("/games").view, "game-library");
  assert.deepEqual(routeFor("/games/bazar-blot?mode=crew").params, { variant: "bazar-blot", mode: "crew" });
  assert.equal(routeFor("/games/bela").params.mode, "solo");
  assert.equal(routeFor("/games/bela?mode=nope").params.mode, "solo");
  assert.ok(!isKnownRoute("/games/poker"));
});

test("all eleven are listed with region, cards, players and a named star", async () => {
  const { target, names } = await show();
  assert.equal(names().length, 11);
  const bela = target.querySelector('[data-variant="bela"]')!;
  assert.match(bela.textContent!, /Croatia/);
  assert.match(bela.textContent!, /32 cards/);
  assert.match(bela.textContent!, /4 players/);
  assert.equal(bela.querySelector("button[aria-pressed]")!.getAttribute("aria-label"), "Add Bela to favorites");
});

test("search reads names and tags, the filters narrow, and nothing found says so", async () => {
  const { target, names, type, choose } = await show();
  type("switzerland");
  assert.deepEqual(names(), ["Schieber", "Coiffeur", "Differenzler"]);
  type("");
  choose('input[name="players"][value="2"]');
  assert.deepEqual(names(), ["Klaberjass"]);
  choose('input[name="players"][value="0"]');
  choose('input[name="filter"][value="favorites"]');
  assert.equal(names().length, 0);
  assert.ok(target.querySelector('[data-testid="nothing"]'));
});

test("a star is kept and shows under Favorites; Recent lists what was dealt", async () => {
  localStorage.setItem("beelot.recent-games", '[{"variant":"PILOTTA","mode":"solo"}]');
  const { target, names, choose, flushSync } = await show();
  target.querySelector<HTMLButtonElement>('[data-variant="bela"] button[aria-pressed]')!.click();
  flushSync();
  choose('input[name="filter"][value="favorites"]');
  assert.deepEqual(names(), ["Bela"]);
  choose('input[name="filter"][value="recent"]');
  assert.deepEqual(names(), ["Pilotta"]);
});

test("Continue opens the chosen game's setup, and coming back restores search, filters and choice", async () => {
  const first = await show();
  first.type("jass");
  first.choose('input[name="game"][value="coiffeur"]');
  const state = history.state;
  [...first.target.querySelectorAll("button")].find((button) => button.textContent?.includes("Continue"))!.click();
  assert.equal(first.router.path, "/games/coiffeur");
  close();
  document.body.replaceChildren();
  history.replaceState(state, "", "/games");
  const again = await show();
  assert.equal(again.target.querySelector<HTMLInputElement>('input[type="search"]')!.value, "jass");
  assert.ok(again.target.querySelector<HTMLInputElement>('input[name="game"][value="coiffeur"]')!.checked);
});
