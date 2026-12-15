// The two bot levels explained (US-249): the home page and the setup sheet each say in one line what a level does, from the
// same list, so they cannot disagree.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";
import { BOT_LEVELS } from "../../src/lib/models/bot-levels";
import { fr } from "../../src/lib/i18n/fr";
import { nl } from "../../src/lib/i18n/nl";

let app: Record<string, unknown> | null = null;

beforeEach(() => {
  localStorage.clear();
  sessionStorage.clear();
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => new Response("{}", { status: 404 }))
  );
  window.scrollTo = vi.fn() as never;
  window.matchMedia = ((query: string) => ({
    matches: false,
    media: query,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {}
  })) as never;
  vi.resetModules();
});

afterEach(async () => {
  const { unmount } = await import("svelte");
  if (app) unmount(app);
  app = null;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

async function mountPage(path: "Home" | "SetupSheet", props: Record<string, unknown> = {}) {
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage("en");
  await i18n.setLanguage("en");
  const { flushSync, mount } = await import("svelte");
  const { default: Page } = await import(`../../src/pages/${path}.svelte`);
  const target = document.createElement("div");
  document.body.append(target);
  app = mount(Page, { target, props });
  flushSync();
}

test("there are two levels, each with a description", () => {
  assert.deepEqual(
    BOT_LEVELS.map((level) => level.value),
    ["RELAXED", "CHALLENGING"]
  );
  for (const level of BOT_LEVELS) assert.ok(level.text.length > 0);
});

test("every level text is translated in French and Dutch", () => {
  for (const level of BOT_LEVELS) for (const dictionary of [fr, nl] as Record<string, string>[]) assert.ok(dictionary[level.title] && dictionary[level.text], level.text);
});

test("the home page describes each level in one line", async () => {
  await mountPage("Home");
  const lines = [...document.querySelectorAll('[data-testid="bot-levels"] > div')].map((row) => row.textContent?.replace(/\s+/g, " ").trim());
  assert.deepEqual(lines, ["RelaxedPlay by the rules of thumb", "ChallengingThink ahead before every card"]);
});

test("the setup shows a description for each level", async () => {
  const { navigate } = await import("$lib/stores/router.svelte");
  navigate("/play/bot");
  await mountPage("SetupSheet");
  const choices = [...document.querySelectorAll(".bot-choices label.bot")];
  assert.equal(choices.length, 2);
  for (const [i, choice] of choices.entries()) {
    assert.equal(choice.querySelector("small")?.textContent, BOT_LEVELS[i].text);
  }
});
