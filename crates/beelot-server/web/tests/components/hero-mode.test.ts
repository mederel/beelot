// The mode in the home hero (US-248): Classic or Contrée next to "Play now", remembered on the device, reachable by
// keyboard, and carried to the setup sheet through the remembered solo setup.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";

let app: Record<string, unknown> | null = null;

beforeEach(() => {
  localStorage.clear();
  sessionStorage.clear();
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => new Response("{}", { status: 404 }))
  );
  window.scrollTo = vi.fn() as never;
  window.matchMedia = ((query: string) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} })) as never;
  vi.resetModules();
});

afterEach(async () => {
  const { unmount } = await import("svelte");
  if (app) unmount(app);
  app = null;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

async function home() {
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage("en");
  await i18n.setLanguage("en");
  const { flushSync, mount } = await import("svelte");
  const { default: Home } = await import("../../src/pages/Home.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  app = mount(Home, { target });
  flushSync();
  const radios = () => [...document.querySelectorAll<HTMLInputElement>('input[name="hero-mode"]')];
  return {
    radios,
    checked: () =>
      radios()
        .find((radio) => radio.checked)
        ?.closest("label")
        ?.textContent?.trim() ?? null,
    flushSync
  };
}

test("offers Classic and Contrée as a radio group, Classic first for a new device", async () => {
  const page = await home();
  assert.equal(page.radios().length, 2);
  assert.equal(page.checked(), "Classic Belote");
  const group = document.querySelector('[role="radiogroup"]')!;
  assert.ok(group.getAttribute("aria-labelledby"), "the group has a name");
  // Radios are reached by keyboard: none is taken out of the tab order.
  assert.ok(page.radios().every((radio) => radio.tabIndex >= 0 && !radio.disabled));
});

test("choosing Contrée is remembered as the solo setup's variant", async () => {
  const page = await home();
  const contree = page.radios().find((radio) => radio.closest("label")?.textContent?.trim() === "Contrée")!;
  contree.click();
  page.flushSync();
  const saved = JSON.parse(localStorage.getItem("beelot.setup.solo")!);
  assert.equal(saved.variant, "CONTREE");
  assert.equal(saved.target, 2000);
});

test("the remembered mode is the one selected on the next visit", async () => {
  localStorage.setItem("beelot.setup.solo", JSON.stringify({ variant: "CONTREE", difficulty: "RELAXED", announcements: true, allTrumps: false, target: 2000 }));
  const page = await home();
  assert.equal(page.checked(), "Contrée");
});

test("when the remembered game is another variant, no mode is selected", async () => {
  localStorage.setItem("beelot.setup.solo", JSON.stringify({ variant: "BELA", difficulty: "RELAXED", announcements: true, allTrumps: false, target: 1000 }));
  const page = await home();
  assert.equal(page.checked(), null);
});
