// US-276: the three views of Progress, for a guest, a signed-in player, an empty record and no connection.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { afterEach, beforeEach, test, vi } from "vitest";
import { router } from "$lib/stores/router.svelte";
import Leaderboard from "../../src/pages/Leaderboard.svelte";
import Stats from "../../src/pages/Stats.svelte";

let app: Record<string, unknown> | null = null;
let answers: Record<string, () => Response | Promise<Response>> = {};

const json =
  (body: unknown, status = 200) =>
  () =>
    new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
const match = (id: string) => ({
  id,
  endedAt: "2026-12-01T10:00:00Z",
  mode: "SOLO",
  variant: "KLABERJASS",
  difficulty: "RELAXED",
  partner: "",
  opponents: ["Ben"],
  teamScore: 510,
  opponentScore: 300,
  won: true,
  target: 500
});
const statistics = (played: number, matches: unknown[] = []) => ({
  overall: { played, won: played, lost: 0, winRate: 100 },
  byVariant: [],
  byDifficulty: [],
  recentMatches: matches,
  contracts: { taken: 0, made: 0, coinchesByTeam: 0, coinchesByTeamWon: 0, coinchesAgainstTeam: 0, coinchesAgainstTeamWon: 0, capots: 0, belotes: 0 },
  averagePointsPerRound: null
});

beforeEach(() => {
  localStorage.clear();
  localStorage.setItem("beelot.language", "en");
  answers = {};
  window.scrollTo = vi.fn() as never;
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string) => {
      const found = Object.keys(answers).find((path) => String(url).startsWith(path));
      if (!found) throw new TypeError("offline");
      return answers[found]();
    })
  );
});

afterEach(() => {
  if (app) unmount(app);
  app = null;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

const text = () => document.body.textContent ?? "";
const button = (name: string) => [...document.querySelectorAll("button")].find((found) => found.textContent?.trim() === name);

async function shows(component: typeof Stats, path: string, expected: RegExp) {
  router.path = path;
  app = mount(component, { target: document.body });
  flushSync();
  await vi.waitFor(() => assert.match(text(), expected), { timeout: 20_000 });
}

test("a guest is offered to sign in, with the public pages one link away", async () => {
  answers["/api/statistics"] = json({}, 401);
  await shows(Stats, "/stats?panel=matches", /Sign in to see your statistics/);
  assert.ok(document.querySelector('a[href="/leaderboard"]'));
  assert.ok(document.querySelector('a[href="/daily"]'));
});

test("an empty record says where matches come from", async () => {
  answers["/api/statistics"] = json(statistics(0));
  await shows(Stats, "/stats", /No finished matches yet/);
});

test("without a connection the statistics say so, and Retry reads them again", { timeout: 30_000 }, async () => {
  await shows(Stats, "/stats", /Your matches and statistics need a connection/);
  answers["/api/statistics"] = json(statistics(0));
  button("Retry")!.click();
  await vi.waitFor(() => assert.match(text(), /No finished matches yet/));
});

test("Matches lists the matches and opens a score sheet", async () => {
  answers["/api/statistics"] = json(statistics(1, [match("m1")]));
  answers["/api/ratings"] = json({ ratings: [] });
  answers["/api/matches/m1"] = json({ variant: "KLABERJASS", rounds: [{ taker: "us", trump: "HEARTS", contractValue: null, coinched: false, made: true, us: 120, them: 42 }] });
  await shows(Stats, "/stats?panel=matches", /Klaberjass/);
  assert.equal(document.querySelector('nav [aria-current="page"]')?.getAttribute("href"), "/stats?panel=matches");
  button("Score sheet")!.click();
  await vi.waitFor(() => assert.match(text(), /Round 1/));
  assert.match(text(), /Contract made/);
});

test("Overview shows five matches and a link to all", async () => {
  answers["/api/statistics"] = json(statistics(8, ["a", "b", "c", "d", "e", "f", "g", "h"].map(match)));
  answers["/api/ratings"] = json({ ratings: [] });
  await shows(Stats, "/stats", /All matches/);
  assert.equal(document.querySelectorAll("li.match").length, 5);
});

test("a ratings request that fails is said, not hidden", { timeout: 30_000 }, async () => {
  answers["/api/statistics"] = json(statistics(1, [match("m1")]));
  answers["/api/ratings"] = json({}, 500);
  await shows(Stats, "/stats", /Your rating could not be loaded/);
});

test("Rankings lists every rated variant, and drops the answer to an older choice", async () => {
  let release: (response: Response) => void = () => {};
  answers["/api/leaderboard?variant=CLASSIC"] = () => new Promise<Response>((resolve) => (release = resolve));
  answers["/api/leaderboard?variant=COIFFEUR"] = json({ rows: [{ rank: 1, name: "Newest", rating: 1600, matches: 12 }], mine: null, minMatches: 10, seasons: [] });
  await shows(Leaderboard, "/leaderboard", /Loading the rankings/);
  assert.equal(document.querySelectorAll('input[name="board-variant"]').length, 10);
  assert.match(text(), /Differenzler is never rated/);
  document.querySelector<HTMLInputElement>('input[value="COIFFEUR"]')!.click();
  await vi.waitFor(() => assert.match(text(), /Newest/));
  release(json({ rows: [{ rank: 1, name: "Stale", rating: 1500, matches: 10 }], mine: null, minMatches: 10, seasons: [] })() as Response);
  await new Promise((resolve) => setTimeout(resolve, 20));
  flushSync();
  assert.doesNotMatch(text(), /Stale/);
});

test("without a connection the rankings say so", { timeout: 30_000 }, async () => {
  await shows(Leaderboard, "/leaderboard", /The rankings need a connection/);
});

test("a round whose cards are kept is replayed, with every player's hand", async () => {
  answers["/api/statistics"] = json(statistics(1, [match("m1")]));
  answers["/api/ratings"] = json({ ratings: [] });
  answers["/api/matches/m1/rounds/0"] = json({
    variant: "KLABERJASS",
    players: ["You", "Ben"],
    trump: "HEARTS",
    declarer: 0,
    direction: "CLOCKWISE",
    whatIf: false,
    tricks: [
      {
        winner: 0,
        cards: [
          { seat: 0, card: "JH" },
          { seat: 1, card: "7H" }
        ]
      }
    ]
  });
  answers["/api/matches/m1"] = json({
    variant: "KLABERJASS",
    rounds: [{ taker: "us", trump: "HEARTS", contractValue: null, coinched: false, made: true, us: 20, them: 0, replay: true }]
  });
  await shows(Stats, "/stats?panel=matches", /Klaberjass/);
  button("Score sheet")!.click();
  await vi.waitFor(() => assert.match(text(), /Round 1/));
  [...document.querySelectorAll("button")].find((found) => found.textContent?.startsWith("Replay"))!.click();
  await vi.waitFor(() => assert.match(text(), /Ben/));
  await vi.waitFor(() => assert.ok(button("Next")));
});
