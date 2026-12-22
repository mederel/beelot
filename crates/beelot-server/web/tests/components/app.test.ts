// The whole page, mounted at each address with a guest and no server: every screen renders without an error in the three
// languages, sets the document title, and the dock's links lead to routes.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";

const guest = (url: string) => {
  if (url.startsWith("/api/account") || url.startsWith("/api/me") || url.startsWith("/api/session")) return new Response("{}", { status: 401 });
  return new Response("{}", { status: 404 });
};

let app: Record<string, unknown> | null = null;
let unmountApp: (app: Record<string, unknown>) => void = () => {};
let errors: unknown[][] = [];

beforeEach(() => {
  localStorage.clear();
  sessionStorage.clear();
  errors = [];
  vi.spyOn(console, "error").mockImplementation((...args) => void errors.push(args));
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string) => guest(String(url)))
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

async function show(path: string, language: "en" | "fr" | "nl" | "bg" | "hy" | "el" | "de" | "it") {
  localStorage.setItem("beelot.language", language);
  history.replaceState({}, "", path);
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage(language);
  const router = await import("$lib/stores/router.svelte");
  router.router.path = path;
  // Svelte is loaded again with the app, so that the page and its runtime are the same instance.
  const { flushSync, mount, unmount } = await import("svelte");
  unmountApp = unmount as never;
  const { default: App } = await import("../../src/App.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  app = mount(App, { target });
  flushSync();
  // A page loads as its own chunk: wait for it to show, as a slow machine takes longer than a fixed pause.
  for (let waited = 0; waited < 3000; waited += 20) {
    await new Promise((resolve) => setTimeout(resolve, 20));
    flushSync();
    if (target.textContent!.trim().length > 20) break;
  }
  return target;
}

const SCREENS: [string, string][] = [
  ["/", "home"],
  ["/play/bot", "the solo setup sheet"],
  ["/play/local", "the pass-and-play setup sheet"],
  ["/online/private", "the private panel"],
  ["/tables", "the tables page"],
  ["/tables?panel=friends", "the friends panel"],
  ["/join/ABC234", "the join confirmation"],
  ["/friends/add/ABC234", "the friend confirmation"],
  ["/online/private/new", "the private table setup sheet"],
  ["/online/public", "the find game panel"],
  ["/tutorial", "the tutorial"],
  ["/rules", "the rules sheet"],
  ["/stats", "the statistics"],
  ["/daily", "the daily hub"],
  ["/leaderboard", "the leaderboard"],
  ["/settings", "the settings"],
  ["/privacy", "the privacy policy"]
];

for (const language of ["en", "fr", "nl", "bg", "hy", "el", "de", "it"] as const) {
  for (const [path, name] of SCREENS) {
    test(`${name} (${path}) renders in ${language} without an error`, async () => {
      const target = await show(path, language);
      assert.ok(target.textContent!.trim().length > 20, "something is shown");
      assert.ok(document.title.length > 0 && !document.title.startsWith(" — "), `the title is set: ${document.title}`);
      assert.deepEqual(errors, []);
    });
  }
}

test("the home page offers the ways to play, and a link to each goes to a route", async () => {
  const target = await show("/", "en");
  const hrefs = [...target.querySelectorAll("a[href]")].map((link) => link.getAttribute("href"));
  for (const expected of ["/play/local", "/online/private", "/online/public", "/tutorial", "/rules", "/privacy"]) assert.ok(hrefs.includes(expected), `a link to ${expected}`);
  const play = [...target.querySelectorAll("button")].find((button) => button.textContent?.includes("Deal now"));
  assert.ok(play, "a Deal now button");
  const { isKnownRoute } = await import("$lib/models/routes");
  for (const href of hrefs.filter((href) => href!.startsWith("/") && !href!.startsWith("//"))) {
    if (/^\/(api|music|\.well-known)/.test(href!)) continue;
    assert.ok(isKnownRoute(href!), `${href} is a route`);
  }
});

test("the navigation marks the page the player is on", async () => {
  const target = await show("/settings", "en");
  const current = target.querySelectorAll('[aria-current="page"]');
  assert.ok(current.length >= 1);
  assert.ok([...current].every((element) => element.getAttribute("href") === "/settings"));
});

test("an older setup address is the setup page, with no navigation", async () => {
  const target = await show("/play/bot", "en");
  await vi.waitFor(() => assert.ok(target.querySelector("form [role=radiogroup]"), "the form of the setup"));
  assert.ok(!target.querySelector("nav.nav"), "the navigation is still there");
  assert.ok(!target.querySelector("dialog[open]"));
});

// US-193: the statistics and the leaderboard go through the API wrapper, so a refusal is told apart from an error and a
// connection that fails shows the usual note.
const answering = (path: string, answer: () => Response) =>
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string) => (String(url).startsWith(path) ? answer() : guest(String(url))))
  );

test("the statistics tell a guest (401) from an error (500)", async () => {
  answering("/api/statistics", () => new Response("{}", { status: 401 }));
  assert.match((await show("/stats", "en")).textContent!, /Sign in to see your statistics/);
  document.body.replaceChildren();
  answering("/api/statistics", () => new Response("{}", { status: 500 }));
  assert.doesNotMatch((await show("/stats", "en")).textContent!, /Sign in to see your statistics/);
});

test("a leaderboard that cannot be reached shows the connection note", async () => {
  answering("/api/leaderboard", () => {
    throw new TypeError("offline");
  });
  const { connection } = await import("$lib/stores/connection.svelte");
  connection.trouble = false;
  await show("/leaderboard", "en");
  assert.equal(connection.trouble, true);
});

// US-230: the leaderboard has an all-time ranking and a ranking per season.
test("the leaderboard offers its seasons and asks for the one chosen", async () => {
  const asked: string[] = [];
  const season = (id: string, current: boolean) => ({ id, current, startsAt: "", endsAt: "" });
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string) => {
      if (!String(url).startsWith("/api/leaderboard")) return guest(String(url));
      asked.push(String(url));
      const chosen = new URL(String(url), "http://beelot.test").searchParams.get("season");
      return Response.json({
        variant: "CLASSIC",
        size: 50,
        minMatches: 10,
        season: chosen ? season(chosen, chosen === "2026-Q4") : null,
        seasons: [season("2026-Q4", true), season("2026-Q3", false)],
        rows: [{ rank: 1, name: "Ana", rating: 1600, matches: 20 }],
        mine: null
      });
    })
  );
  const target = await show("/leaderboard", "en");
  await vi.waitFor(() => assert.ok(target.querySelector('input[name="board-ranking"]')));
  assert.deepEqual(
    [...target.querySelectorAll('input[name="board-ranking"]')].map((input) => (input as HTMLInputElement).value),
    ["all", "2026-Q4", "2026-Q3"]
  );
  assert.match(target.textContent!, /2026-Q4 \(current season\)/);
  assert.doesNotMatch(target.textContent!, /A season is a calendar quarter/);
  (target.querySelector('input[name="board-ranking"][value="2026-Q3"]') as HTMLInputElement).click();
  await vi.waitFor(() => assert.ok(asked.some((url) => url.includes("season=2026-Q3"))));
  await vi.waitFor(() => assert.match(target.textContent!, /A season is a calendar quarter/));
  assert.ok(asked[0] && !asked[0].includes("season="), "the first request is the all-time ranking");
});

// US-268, US-273, US-274: five destinations; Tables has its own page, and Daily is one hub at /daily.
test("the navigation has five items, and Daily is its hub", async () => {
  const target = await show("/daily", "en");
  const items = [...target.querySelectorAll("nav .tab")].map((link) => [link.textContent?.trim(), link.getAttribute("href")]);
  assert.deepEqual(items, [
    ["Play", "/"],
    ["Tables", "/tables"],
    ["Daily", "/daily"],
    ["Progress", "/stats"],
    ["Me", "/settings"]
  ]);
  assert.equal(target.querySelector('nav .tab[aria-current="page"]')!.textContent?.trim(), "Daily");
});

test("Home has no floating account button, and another page keeps it", async () => {
  await show("/", "en");
  const { account } = await import("$lib/stores/account.svelte");
  await vi.waitFor(() => assert.ok(account.loaded));
  assert.ok(!document.querySelector("a.account"), "an account button on Home");
  const { navigate } = await import("$lib/stores/router.svelte");
  navigate("/stats");
  await vi.waitFor(() => assert.ok(document.querySelector("a.account"), "no account button on the statistics"));
});

test("a table has no floating account button and no tab bar", async () => {
  // The table never answers: it stays on its loading stage instead of leaving for the crew page.
  vi.stubGlobal(
    "fetch",
    vi.fn((url: string) => (String(url).startsWith("/api/tables") ? new Promise<Response>(() => {}) : Promise.resolve(guest(String(url)))))
  );
  const target = await show("/play/bot/game/T1", "en");
  const { account } = await import("$lib/stores/account.svelte");
  await vi.waitFor(() => assert.ok(account.loaded));
  assert.ok(target.querySelector(".shell.at-table"), "not at a table");
  assert.ok(!document.querySelector("a.account"), "an account button at the table");
  assert.ok(!document.querySelector("nav .tab"), "a tab bar at the table");
});

test("an unknown address says so and offers Play, Learn, Docs and Retry", async () => {
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string) =>
      String(url) === "/api/version"
        ? new Response(JSON.stringify({ version: "1", repositoryUrl: "https://example.org/beelot/" }), { headers: { "Content-Type": "application/json" } })
        : guest(String(url))
    )
  );
  const target = await show("/nowhere", "en");
  await vi.waitFor(() => assert.ok(target.querySelector('a[href="https://example.org/beelot/tree/main/pages/docs"]'), "no Docs link"));
  assert.match(target.querySelector("h1")!.textContent ?? "", /Page not found/);
  assert.ok(target.querySelector('main a[href="/"]'));
  assert.ok(target.querySelector('main a[href="/tutorial"]'));
  assert.ok([...target.querySelectorAll("main button")].some((button) => button.textContent?.includes("Retry")));
  assert.equal(document.title, "Page not found — Beelot");
});
