// The Daily hub (US-274) mounted at /daily: a guest reads the boards, a player's failed load can be retried, an offline
// load says so, and an empty board has its own note.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";

type Answer = (url: string, init?: RequestInit) => Response | Promise<Response>;
let answers: Record<string, Answer> = {};
let unmountApp: (app: Record<string, unknown>) => void = () => {};
let app: Record<string, unknown> | null = null;

const json = (value: unknown, status = 200) => new Response(JSON.stringify(value), { status, headers: { "Content-Type": "application/json" } });
const guest = (url: string) => {
  if (url.startsWith("/api/account") || url.startsWith("/api/me") || url.startsWith("/api/session")) return json({}, 401);
  return json({}, 404);
};
const answering = (prefix: string, answer: Answer) => {
  answers[prefix] = answer;
};
const dailyBoard = (rows: { rank: number; name: string; score: number }[] = [{ rank: 1, name: "Ada", score: 88 }]) => ({
  day: "2026-12-22",
  variant: "CLASSIC",
  today: true,
  rows,
  mine: null
});

beforeEach(() => {
  localStorage.clear();
  sessionStorage.clear();
  answers = {};
  vi.spyOn(console, "error").mockImplementation(() => {});
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string, init?: RequestInit) => {
      const key = Object.keys(answers).find((prefix) => String(url).startsWith(prefix));
      if (key) return answers[key](String(url), init);
      return guest(String(url));
    })
  );
  window.scrollTo = vi.fn() as never;
  window.matchMedia = ((query: string) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} })) as never;
  vi.resetModules();
});

afterEach(() => {
  if (app) unmountApp(app);
  app = null;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

async function showDaily() {
  localStorage.setItem("beelot.language", "en");
  history.replaceState({}, "", "/daily");
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage("en");
  const router = await import("$lib/stores/router.svelte");
  router.router.path = "/daily";
  const { flushSync, mount, unmount } = await import("svelte");
  unmountApp = unmount as never;
  const { default: App } = await import("../../src/App.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  app = mount(App, { target });
  flushSync();
  const waitFor = async (text: string, within = 3000) => {
    for (let waited = 0; waited < within; waited += 20) {
      await new Promise((resolve) => setTimeout(resolve, 20));
      flushSync();
      if (target.textContent!.includes(text)) return;
    }
    assert.fail(`"${text}" never showed:\n${target.textContent}`);
  };
  return { target, flushSync, waitFor };
}

test("a guest reads the boards, sees the deal and learns that guests are not ranked", async () => {
  answering("/api/daily?day=today", () => json(dailyBoard()));
  const { target, waitFor } = await showDaily();
  await waitFor("Play today's deal");
  const text = target.textContent!;
  assert.match(text, /Guests can play it but are not ranked\./);
  assert.match(text, /The bots play at the Challenging level/);
  assert.match(text, /Ada/);
  assert.match(text, /88/);
}, 60_000);

test("an empty board says there is no score yet", async () => {
  answering("/api/daily?day=today", () => json(dailyBoard([])));
  const { waitFor } = await showDaily();
  await waitFor("No score yet for this day.");
}, 60_000);

test("an offline load says so, and Retry loads the deal again once the connection is back", async () => {
  let online = false;
  answering("/api/daily?day=today", () => {
    if (!online) throw new TypeError("offline");
    return json(dailyBoard());
  });
  const { target, flushSync, waitFor } = await showDaily();
  // The wrapper retries a lost connection with a pause before it gives up.
  await waitFor("You are offline.", 30000);
  online = true;
  const retry = [...target.querySelectorAll("button")].find((button) => button.textContent?.trim() === "Retry");
  assert.ok(retry, "no Retry button");
  retry.click();
  flushSync();
  await waitFor("Play today's deal");
}, 60_000);

test("a failed load that is not the connection says something went wrong", async () => {
  answering("/api/daily?day=today", () => json({ error: "boom" }, 500));
  const { waitFor } = await showDaily();
  await waitFor("Something went wrong. Please try again.");
}, 60_000);

test("the Yesterday choice reads yesterday's board", async () => {
  answering("/api/daily?day=today", () => json(dailyBoard([{ rank: 1, name: "Ada", score: 88 }])));
  answering("/api/daily?day=yesterday", () => json({ ...dailyBoard([{ rank: 1, name: "Grace", score: 91 }]), today: false, day: "2026-12-21" }));
  const { target, flushSync, waitFor } = await showDaily();
  await waitFor("Ada");
  const yesterday = [...target.querySelectorAll("label, button, [role='radio']")].find((element) => element.textContent?.trim() === "Yesterday");
  assert.ok(yesterday, "no Yesterday choice");
  (yesterday as HTMLElement).click();
  flushSync();
  await waitFor("Grace");
}, 60_000);
