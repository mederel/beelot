// "N players online" on the home page (US-247): the three wordings in every language, and the line itself, which shows
// the server's count and nothing at all when the count is unavailable.
import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, test, vi } from "vitest";
import { playersOnline } from "$lib/models/players-online";

const LANGUAGES = ["en", "fr", "nl", "de", "it", "hr", "bg", "hy", "el", "ar"] as const;

describe("the count", () => {
  test("a whole number from zero up is a count, anything else is nothing", () => {
    assert.equal(playersOnline({ waiting: 0, tables: 0, online: 0 }), 0);
    assert.equal(playersOnline({ online: 37 }), 37);
    for (const body of [null, undefined, {}, { online: -1 }, { online: 1.5 }, { online: "3" }, { online: null }, "3"])
      assert.equal(playersOnline(body), null, JSON.stringify(body));
  });
});

describe("the wording", () => {
  test("zero, one and many read correctly in English, French and Dutch", async () => {
    const { loadLanguage, renderMessage } = await import("$lib/i18n/i18n.svelte");
    for (const language of ["fr", "nl"] as const) await loadLanguage(language);
    const texts = (language: (typeof LANGUAGES)[number]) => [0, 1, 2, 37].map((count) => renderMessage("players-online", { count }, language));
    assert.deepEqual(texts("en"), ["No players online", "1 player online", "2 players online", "37 players online"]);
    assert.equal(renderMessage("players-online", { count: 1234567 }, "en"), "1,234,567 players online");
    assert.deepEqual(texts("fr"), ["Aucun joueur en ligne", "1 joueur en ligne", "2 joueurs en ligne", "37 joueurs en ligne"]);
    assert.deepEqual(texts("nl"), ["Geen spelers online", "1 speler online", "2 spelers online", "37 spelers online"]);
  });

  test("Croatian and Arabic use the plural forms of their language", async () => {
    const { loadLanguage, renderMessage } = await import("$lib/i18n/i18n.svelte");
    for (const language of ["hr", "ar"] as const) await loadLanguage(language);
    const hr = (count: number) => renderMessage("players-online", { count }, "hr");
    assert.deepEqual([0, 1, 2, 4, 5, 21, 22, 11].map(hr), [
      "Nema igrača na mreži",
      "1 igrač na mreži",
      "2 igrača na mreži",
      "4 igrača na mreži",
      "5 igrača na mreži",
      "21 igrač na mreži",
      "22 igrača na mreži",
      "11 igrača na mreži"
    ]);
    const ar = (count: number) => renderMessage("players-online", { count }, "ar");
    assert.equal(ar(0), "لا يوجد لاعبون متصلون");
    assert.equal(ar(1), "لاعب واحد متصل");
    assert.equal(ar(2), "لاعبان متصلان");
    assert.ok(ar(5)!.includes("لاعبين"));
    assert.ok(ar(15)!.includes("لاعبًا"));
    assert.ok(ar(100)!.includes("لاعب متصل"));
  });

  test("every language has a text for each of the three", async () => {
    const { loadLanguage, renderMessage } = await import("$lib/i18n/i18n.svelte");
    for (const language of LANGUAGES) {
      await loadLanguage(language);
      const [none, one, many] = [0, 1, 7].map((count) => renderMessage("players-online", { count }, language) ?? "");
      assert.ok(none && one && many, language);
      assert.equal(new Set([none, one, many]).size, 3, language);
      if (language !== "ar") assert.ok(one.includes("1") && many.includes("7"), language);
    }
  });
});

describe("the line on the home page", () => {
  let app: Record<string, unknown> | null = null;
  let answer: () => Response | Promise<Response>;

  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
    localStorage.clear();
    sessionStorage.clear();
    answer = () => Response.json({ waiting: 0, tables: 0, online: 12 });
    vi.stubGlobal(
      "fetch",
      vi.fn(async (url: string) => {
        if (String(url).startsWith("/api/lobby/activity")) return answer();
        if (String(url).startsWith("/api/account") || String(url).startsWith("/api/me") || String(url).startsWith("/api/session")) return new Response("{}", { status: 401 });
        return new Response("{}", { status: 404 });
      })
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
    vi.useRealTimers();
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
    await vi.waitFor(() => assert.ok(vi.mocked(fetch).mock.calls.some(([url]) => String(url).startsWith("/api/lobby/activity"))));
    return { line: () => document.querySelector('[data-testid="players-online"]')?.textContent?.trim() || null, flushSync };
  }

  test("shows the server's count", async () => {
    const page = await home();
    await vi.waitFor(() => assert.equal(page.line(), "12 players online"));
  });

  test("says that nobody is online, and says 1 player in the singular", async () => {
    answer = () => Response.json({ online: 0 });
    let page = await home();
    await vi.waitFor(() => assert.equal(page.line(), "No players online"));
    const { unmount } = await import("svelte");
    unmount(app!);
    document.body.replaceChildren();
    answer = () => Response.json({ online: 1 });
    page = await home();
    await vi.waitFor(() => assert.equal(page.line(), "1 player online"));
  });

  test("shows nothing, rather than a wrong number, when the count is unavailable", async () => {
    for (const unavailable of [() => new Response("{}", { status: 503 }), () => Response.json({ waiting: 1 }), () => Response.json({ online: -4 })]) {
      answer = unavailable;
      const { unmount } = await import("svelte");
      if (app) unmount(app);
      document.body.replaceChildren();
      const page = await home();
      await new Promise((resolve) => setTimeout(resolve, 0));
      assert.equal(page.line(), null);
    }
  });

  test("refreshes without a reload, and hides the line again when the server stops answering", async () => {
    const page = await home();
    await vi.waitFor(() => assert.equal(page.line(), "12 players online"));
    answer = () => Response.json({ online: 13 });
    vi.advanceTimersByTime(30_000);
    await vi.waitFor(() => assert.equal(page.line(), "13 players online"));
    answer = () => new Response("{}", { status: 500 });
    vi.advanceTimersByTime(30_000);
    await vi.waitFor(() => assert.equal(page.line(), null));
  });
});
