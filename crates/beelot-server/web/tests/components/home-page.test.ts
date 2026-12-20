// The home page has one navigation only, the app's (US-265): no bar of its own, and the rules stay one tap away.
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

test("the page has no bar of its own and no section anchors", async () => {
  await mountHome();
  assert.ok(!document.querySelector('[data-testid="home-nav"]'), "the home page still has its own bar");
  for (const id of ["play", "learn", "private"]) assert.ok(!document.getElementById(id), id);
});

test("the rules are reached from the game modes", async () => {
  await mountHome();
  assert.ok(document.querySelector('a.mode[href="/rules"]'));
});

test("the hero asks for one action: no mode to choose above Play now", async () => {
  await mountHome();
  assert.ok(!document.querySelector('.hero [role="radiogroup"]'), "the hero still offers a choice of mode");
});

test("the hero shows the fan of five cards, floating at full effects only", async () => {
  const { settings } = await import("$lib/stores/settings.svelte");
  settings.effects = "full";
  await mountHome();
  assert.equal(document.querySelectorAll(".hero-art .fan .fan-card [data-card]").length, 5);
  assert.ok(document.querySelector(".hero-art .fan.float"), "the fan floats at full effects");
  assert.ok(!document.querySelector("[data-hero-table]"), "the drawn table is still there");
  const { flushSync } = await import("svelte");
  settings.effects = "reduced";
  flushSync();
  assert.ok(!document.querySelector(".hero-art .fan.float"), "the fan is still at reduced effects");
});

test("a code typed on the home page opens its invite", async () => {
  await mountHome();
  const form = document.querySelector<HTMLFormElement>("form.join-code");
  assert.ok(form, "no join form");
  const box = form.querySelector("input") as HTMLInputElement;
  box.value = "abc-234";
  box.dispatchEvent(new Event("input", { bubbles: true }));
  const { flushSync } = await import("svelte");
  flushSync();
  form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
  assert.equal(location.pathname, "/join/ABC234");
});

test("the six boxes of the home form are required", async () => {
  await mountHome();
  const boxes = [...document.querySelectorAll<HTMLInputElement>("form.join-code input")];
  assert.equal(boxes.length, 6);
  assert.ok(boxes.every((box) => box.required));
});

// A browser cuts a paste at the box's maxlength before `input` fires, so the boxes read the clipboard themselves.
for (const pasted of ["ABC-234", " abc 234 "]) {
  test(`pasting "${pasted}" fills all six boxes`, async () => {
    await mountHome();
    const boxes = [...document.querySelectorAll<HTMLInputElement>("form.join-code input")];
    const paste = new Event("paste", { bubbles: true, cancelable: true });
    Object.defineProperty(paste, "clipboardData", { value: { getData: () => pasted } });
    boxes[0]?.dispatchEvent(paste);
    const { flushSync } = await import("svelte");
    flushSync();
    assert.ok(paste.defaultPrevented, "the browser still pastes its cut text");
    assert.equal(boxes.map((box) => box.value).join(""), "ABC234");
  });
}

// US-268: today the setup is saved on submit, before the server has answered; a saved setup is an attempt, not a success.
test("the setup sheet saves the choices before it asks for the table", async () => {
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage("en");
  await i18n.setLanguage("en");
  let savedAtRequest: string | null | undefined;
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string) => {
      if (url === "/api/tables") savedAtRequest = localStorage.getItem("beelot.setup.solo");
      return new Response("{}", { status: 500 });
    })
  );
  const { router } = await import("$lib/stores/router.svelte");
  router.path = "/play/bot";
  const { flushSync, mount } = await import("svelte");
  const { default: Sheet } = await import("../../src/pages/SetupSheet.svelte");
  app = mount(Sheet, { target: document.body, props: {} });
  flushSync();
  const form = document.querySelector("form");
  assert.ok(form, "the sheet has its form");
  form.dispatchEvent(new SubmitEvent("submit", { cancelable: true }));
  await vi.waitFor(() => assert.ok(savedAtRequest !== undefined, "the table was asked for"));
  assert.ok(savedAtRequest, "nothing was saved when the request left");
});
