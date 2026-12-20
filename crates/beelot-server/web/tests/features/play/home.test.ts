// US-268: the Play Home deals the usual game directly, says which and why, and keeps what it cannot reach.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";

let requests: { url: string; body: any }[] = [];
let answer: (url: string) => Response;
let close: () => void = () => {};

const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });

beforeEach(() => {
  localStorage.clear();
  sessionStorage.clear();
  requests = [];
  answer = (url) => (url === "/api/tables" ? json({ tableId: "t1", playerToken: "tok" }, 201) : json({}, 404));
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string, options?: RequestInit) => {
      requests.push({ url: String(url), body: options?.body ? JSON.parse(String(options.body)) : undefined });
      return answer(String(url));
    })
  );
  window.scrollTo = vi.fn() as never;
  window.matchMedia = ((query: string) => ({ matches: query.includes("reduce"), media: query, addEventListener() {}, removeEventListener() {} })) as never;
  vi.resetModules();
});

afterEach(() => {
  close();
  close = () => {};
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

async function show(language: "en" | "nl" | "ar" = "en") {
  try {
    localStorage.setItem("beelot.language", language);
  } catch {
    // blocked: the test of that case
  }
  history.replaceState({}, "", "/");
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage(language);
  await i18n.setLanguage(language);
  const { router } = await import("$lib/stores/router.svelte");
  router.path = "/";
  const { flushSync, mount, unmount } = await import("svelte");
  const { default: Home } = await import("../../../src/pages/Home.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(Home, { target });
  close = () => unmount(app);
  flushSync();
  return { target, router };
}

const primaries = (target: Element) => [...target.querySelectorAll(".btn.primary, .resume.primary-action")];
const dealt = () => requests.filter((request) => request.url === "/api/tables");

test("a first visit deals the game of the language and says why", async () => {
  const { target, router } = await show("nl");
  assert.match(target.querySelector('[data-testid="usual"]')!.textContent!, /Klaverjas/);
  assert.ok(target.querySelector('[data-testid="usual-reason"]'), "no reason given");
  assert.ok(target.querySelector('[data-testid="usual"] a[href="/games/klaverjas?mode=solo"]'), "no Change");
  assert.equal(primaries(target).length, 1);
  (primaries(target)[0] as HTMLButtonElement).click();
  await vi.waitFor(() => assert.equal(router.path, "/play/bot/bidding/t1"));
  assert.equal(dealt()[0].body.variant, "KLAVERJAS");
});

test("a returning player gets the latest success, and a crew table opens its lobby", async () => {
  const { recordSuccess } = await import("$lib/models/setup-memory");
  const { local } = await import("$lib/storage");
  const { defaultSetupFor } = await import("$lib/models/variant-catalog");
  recordSuccess(local, "solo", defaultSetupFor("BELA"));
  recordSuccess(local, "crew", defaultSetupFor("CONTREE"));
  const { target, router } = await show();
  assert.ok(!target.querySelector('[data-testid="usual-reason"]'));
  const button = primaries(target)[0] as HTMLButtonElement;
  assert.match(button.textContent!, /Create private table/);
  const recent = [...target.querySelectorAll('[data-testid="recent"] a')].map((link) => link.getAttribute("href"));
  assert.deepEqual(recent, ["/games/contree?mode=crew", "/games/bela?mode=solo"]);
  button.click();
  await vi.waitFor(() => assert.equal(router.path, "/online/private/table/t1"));
});

test("a pass-and-play deal names two players, so that the server takes it", async () => {
  const { recordSuccess } = await import("$lib/models/setup-memory");
  const { local } = await import("$lib/storage");
  const { defaultSetupFor } = await import("$lib/models/variant-catalog");
  recordSuccess(local, "pass", defaultSetupFor("CLASSIC"));
  const { target } = await show();
  (primaries(target)[0] as HTMLButtonElement).click();
  await vi.waitFor(() => assert.equal(dealt().length, 1));
  assert.deepEqual(dealt()[0].body.seats, ["First player", null, "Second player", null]);
});

test("a two-seat game in pass and play still names two players", async () => {
  const { recordSuccess } = await import("$lib/models/setup-memory");
  const { local } = await import("$lib/storage");
  const { defaultSetupFor } = await import("$lib/models/variant-catalog");
  recordSuccess(local, "pass", defaultSetupFor("KLABERJASS"));
  const { target } = await show();
  (primaries(target)[0] as HTMLButtonElement).click();
  await vi.waitFor(() => assert.equal(dealt().length, 1));
  assert.equal(dealt()[0].body.seats.filter(Boolean).length, 2, JSON.stringify(dealt()[0].body.seats));
});

test("a failed deal keeps the screen and offers Retry, which sends again", async () => {
  let fail = true;
  answer = (url) => (url !== "/api/tables" ? json({}, 404) : fail ? json({}, 500) : json({ tableId: "t2", playerToken: "tok" }, 201));
  const { target, router } = await show();
  (primaries(target)[0] as HTMLButtonElement).click();
  await vi.waitFor(() => assert.ok(target.querySelector('[data-testid="deal-failed"][role="alert"]')));
  assert.equal(dealt().length, 1);
  assert.equal(primaries(target).length, 1);
  fail = false;
  (target.querySelector('[data-testid="retry-deal"]') as HTMLButtonElement).click();
  await vi.waitFor(() => assert.equal(router.path, "/play/bot/bidding/t2"));
});

test("a match to resume is the one primary action, and one that cannot be reached is kept with Retry", async () => {
  localStorage.setItem("beelot.resume", JSON.stringify({ tableId: "s1", playerToken: "tok" }));
  let up = false;
  const snapshot = {
    tableId: "s1",
    you: 0,
    board: {},
    table: { kind: "LOCAL", passAndPlay: false, variantLabel: "Classic Belote" },
    match: { northSouth: 250, eastWest: 100, target: 1000, complete: false }
  };
  answer = (url) => (url === "/api/tables/s1" ? (up ? json(snapshot) : json({}, 500)) : json({}, 404));
  const { target } = await show();
  const retry = await vi.waitFor(() => {
    const button = target.querySelector<HTMLButtonElement>('[data-testid="retry-resume"]');
    assert.ok(button, "no Retry");
    return button;
  });
  assert.ok(localStorage.getItem("beelot.resume"), "the record was forgotten");
  up = true;
  retry.click();
  await vi.waitFor(() => assert.equal(target.querySelector(".resume.primary-action")?.getAttribute("href"), "/play/bot/game/s1"));
  assert.equal(primaries(target).length, 1);
  assert.equal(target.querySelectorAll(".resume meter").length, 2);
});

test("the table on top is decoration, and blocked storage is explained", async () => {
  vi.stubGlobal("localStorage", {
    getItem: () => null,
    setItem: () => {
      throw new Error("blocked");
    },
    removeItem: () => {}
  });
  const { target } = await show();
  const table = target.querySelector(".table-art")!;
  assert.equal(table.getAttribute("aria-hidden"), "true");
  assert.equal(table.querySelectorAll("a, button, input, [tabindex]").length, 0);
  assert.ok(target.querySelector('[data-testid="not-remembered"]'));
});
