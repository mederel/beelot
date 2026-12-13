// The table drawn in the home hero (US-246): a trick of four and a hand of five, a text alternative, nothing exposed to a
// screen reader but that alternative, and a loop that only runs at full effects.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { afterEach, beforeEach, test } from "vitest";
import HeroTable from "$lib/brand/HeroTable.svelte";
import { HERO_HAND, HERO_TRICK, HERO_TRUMP } from "$lib/models/hero-table";
import { settings } from "$lib/stores/settings.svelte";
import { t } from "$lib/i18n/i18n.svelte";

let app: ReturnType<typeof mount> | null = null;

beforeEach(() => {
  settings.effects = "full";
});

afterEach(() => {
  if (app) unmount(app);
  app = null;
  document.body.replaceChildren();
});

function show(): HTMLElement {
  const target = document.createElement("div");
  document.body.append(target);
  app = mount(HeroTable, { target });
  flushSync();
  return target.querySelector<HTMLElement>("[data-hero-table]") as HTMLElement;
}

test("the scene is one image with a text alternative, and its cards are hidden from assistive technology", () => {
  const table = show();
  assert.equal(table.getAttribute("role"), "img");
  assert.equal(table.getAttribute("aria-label"), t("A Belote table: four cards in the trick and your hand of five."));
  assert.equal(table.querySelector(".scene")?.getAttribute("aria-hidden"), "true");
});

test("it draws the four cards of the trick and the five of the hand", () => {
  const table = show();
  assert.equal(table.querySelectorAll(".trick [data-card]").length, 4);
  assert.equal(table.querySelectorAll(".hand [data-card]").length, 5);
});

test("the south card loops at full effects and the trick is plain at any other level", () => {
  assert.ok(show().querySelector(".trick .south.loop"));
  unmount(app as ReturnType<typeof mount>);
  app = null;
  document.body.replaceChildren();
  settings.effects = "reduced";
  assert.equal(show().querySelector(".loop"), null);
});

test("the deal is consistent: no card twice, and the trump card is not in the hand or the trick", () => {
  const all = [...HERO_HAND, ...HERO_TRICK.map((play) => play.card), HERO_TRUMP].map((card) => `${card.rank}-${card.suit}`);
  assert.equal(new Set(all).size, all.length);
  assert.deepEqual(HERO_TRICK.map((play) => play.seat).sort(), ["east", "north", "south", "west"]);
});
