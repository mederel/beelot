// The home page's sticky navigation (US-250): the four entries, the section in view, and the texts in French and Dutch.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";
import { activeAnchor, HOME_NAV } from "../../src/lib/models/home-nav";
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
  Element.prototype.scrollIntoView = vi.fn() as never;
  window.matchMedia = ((query: string) => ({
    matches: query.includes("reduce"),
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

async function mountHome() {
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage("en");
  await i18n.setLanguage("en");
  const { flushSync, mount } = await import("svelte");
  const { default: Page } = await import("../../src/pages/Home.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  app = mount(Page, { target, props: {} });
  flushSync();
}

test("the bar has Play, Learn, Rules and Private tables, in that order", () => {
  assert.deepEqual(
    HOME_NAV.map((item) => item.label),
    ["Play", "Learn", "Rules reference", "Private tables"]
  );
});

test("every entry is translated in French and Dutch", () => {
  for (const item of HOME_NAV) for (const dictionary of [fr, nl] as Record<string, string>[]) assert.ok(dictionary[item.label], item.label);
  for (const dictionary of [fr, nl] as Record<string, string>[]) assert.ok(dictionary["Home sections"]);
});

test("the section in view is the last one whose top passed the bar", () => {
  const tops = (play: number, priv: number, learn: number) => ({ play, private: priv, learn });
  assert.equal(activeAnchor(tops(0, 600, 900), 60, false), "play");
  assert.equal(activeAnchor(tops(-500, 40, 400), 60, false), "private");
  assert.equal(activeAnchor(tops(-900, -300, 50), 60, false), "learn");
});

test("a page scrolled before any section is marked at Play, a tie goes to the first, the end of the page to the last", () => {
  assert.equal(activeAnchor({ play: 200, private: 500, learn: 800 }, 60, false), "play");
  assert.equal(activeAnchor({ play: -300, private: 40, learn: 40 }, 60, false), "private");
  assert.equal(activeAnchor({ play: -900, private: -300, learn: 400 }, 60, true), "learn");
});

test("the page shows the bar, with the sections it points to", async () => {
  await mountHome();
  const links = [...document.querySelectorAll('[data-testid="home-nav"] a')];
  assert.deepEqual(
    links.map((link) => link.textContent),
    ["Play", "Learn", "Rules reference", "Private tables"]
  );
  assert.equal(links[2].getAttribute("href"), "/rules");
  for (const id of ["play", "learn", "private"]) assert.ok(document.getElementById(id), id);
  assert.equal(document.body.textContent?.includes("Everything you need to settle a rules debate."), false);
});

test("a click scrolls to the section without animation under reduced motion, and marks it", async () => {
  await mountHome();
  const link = document.querySelector('[data-testid="home-nav"] a[href="#learn"]') as HTMLAnchorElement;
  const event = new MouseEvent("click", { bubbles: true, cancelable: true, button: 0 });
  link.dispatchEvent(event);
  assert.equal(event.defaultPrevented, true);
  assert.deepEqual((Element.prototype.scrollIntoView as ReturnType<typeof vi.fn>).mock.calls[0][0], { behavior: "auto", block: "start" });
  const { tick } = await import("svelte");
  await tick();
  assert.equal(link.getAttribute("aria-current"), "location");
});
