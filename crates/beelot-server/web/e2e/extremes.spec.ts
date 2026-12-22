// The worst case (US-204): the key screens with the longest names, the largest numbers and the longest lists, in English, French
// and Dutch, checked for the four layout invariants and for labels that are cut or wrapped too far; then the text-size cases (the
// browser's font at 200%, the page zoomed to 200%, large text on a phone). The tables are recorded snapshots served from the
// page's side (mock.ts), so the checks run on the content that no real game produces on demand.
import { coiffeurChoice, coiffeurResult } from "./coiffeur";
import { differenzlerPrediction, differenzlerResult, differenzlerTrick, expectScoresClear } from "./differenzler";
import type { Page } from "@playwright/test";
import { expect, test } from "./fixtures";
import { type Exemption, expectLayout, findLayoutViolations, describe } from "./layout";
import { expectAuctionSheet, expectLobbySeatsVisible, TABLE } from "./table-layout";
import { serveApi, TABLE_ID } from "./mock";
import { findTextFaults, LARGEST_SCORE, LONG_CODE, LONG_CREW_NAME, LONG_NAMES, MAX_NAME_LENGTH, worstCase } from "./extremes";

// Bulgarian (US-215) is Cyrillic, wider than Latin in some places, Armenian (US-216) has the longest words and Greek (US-217)
// long compound words in its own script: all three run through every worst case. German (US-220) has the longest Latin
// compounds, Italian the longest phrases. Arabic (US-224) is the right-to-left script with the longest texts.
const LANGUAGES = ["en", "fr", "de", "it", "nl", "hr", "bg", "hy", "el", "ar"] as const;

const EXEMPTIONS: Exemption[] = [
  {
    selector: "input.box",
    invariant: "touch",
    below: 340,
    reason: "six boxes of 44 px need 284 px and the card of a 320 px screen leaves 248 px; they are 37 px wide, side by side, and the code can be pasted"
  }
];

const signedIn = { signedIn: true, name: LONG_NAMES[0] };

/** The page fits and no label is cut or wrapped beyond its layout. */
async function expectFits(page: Page, step: string, options: Parameters<typeof expectLayout>[2] = { exemptions: EXEMPTIONS }) {
  await expectLayout(page, step, options);
  const size = page.viewportSize();
  expect(await findTextFaults(page), `text of "${step}" at ${size?.width}×${size?.height}`).toEqual([]);
}

test("the worst-case fixture is as bad as the story says", () => {
  expect(LONG_NAMES).toHaveLength(4);
  expect(new Set(LONG_NAMES).size).toBe(4);
  for (const name of LONG_NAMES) {
    expect([...name]).toHaveLength(MAX_NAME_LENGTH);
    expect(name).not.toMatch(/\s/);
    expect(name).toMatch(/[éëïöåñžÉÅŽ]/);
    expect(name).toMatch(/🐝/);
  }
  expect(LONG_CODE).toHaveLength(6);
  expect(LONG_CREW_NAME).toHaveLength(LONG_NAMES[0].length);
  const mid = worstCase("trick_under_review");
  expect(mid.board.hand).toHaveLength(8);
  expect(mid.table.seats.map((seat: { name: string }) => seat.name)).toEqual(LONG_NAMES);
  expect(mid.board.eastWestScore).toBe(LARGEST_SCORE);
  const result = worstCase("round_over_with_announcements").board.roundResult;
  expect(result.announcements).toHaveLength(4);
  expect(result.announcements[0].announcements).toHaveLength(4);
  expect(worstCase("lobby_waiting").table.invitationCode).toBe(LONG_CODE);
});

for (const language of LANGUAGES) {
  test.describe(`in ${language}`, () => {
    test.use({ language });

    test("the Classic and the Contrée auctions", async ({ page }) => {
      await serveApi(page, { table: worstCase("classic_auction_round_2") });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.auction")).toBeVisible();
      await expectFits(page, `the Classic auction in ${language}`, TABLE);
      await expectAuctionSheet(page, `the Classic auction in ${language}`);
      const contree = worstCase("contree_bidding");
      Object.assign(contree.bidding, { coincheAllowed: true, highestBidder: LONG_NAMES[1], highestBid: 110, highestBidSuit: "HEARTS" });
      await serveApi(page, { table: contree });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.auction")).toBeVisible();
      await expectFits(page, `the Contrée auction in ${language}`, TABLE);
      await expectAuctionSheet(page, `the Contrée auction in ${language}`);
      const bulgarian = worstCase("contree_bidding");
      Object.assign(bulgarian.bidding, { variant: "BULGARIAN", coincheAllowed: false, highestBidder: LONG_NAMES[1], highestBid: 3, highestBidSuit: "HEARTS" });
      await serveApi(page, { table: bulgarian });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.auction")).toBeVisible();
      await expectFits(page, `the Bulgarian Belot auction in ${language}`, TABLE);
      await expectAuctionSheet(page, `the Bulgarian Belot auction in ${language}`);
      // Bazar Blot (US-216): eighteen values, the four suits and no trumps, and contra; then, after a contra, pass and recontra.
      const open = worstCase("contree_bidding");
      Object.assign(open.bidding, { variant: "BAZAR_BLOT", coincheAllowed: true, highestBidder: LONG_NAMES[1], highestBid: 9, highestBidSuit: "HEARTS" });
      await serveApi(page, { table: open });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.auction")).toBeVisible();
      await expectFits(page, `the Bazar Blot auction in ${language}`, TABLE);
      await expectAuctionSheet(page, `the Bazar Blot auction in ${language}`);
      const bazar = worstCase("contree_bidding");
      Object.assign(bazar.bidding, {
        variant: "BAZAR_BLOT",
        coincheAllowed: false,
        recontraAllowed: true,
        contra: true,
        highestBidder: LONG_NAMES[1],
        highestBid: 24,
        highestBidSuit: "NO_TRUMPS"
      });
      await serveApi(page, { table: bazar });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.auction")).toBeVisible();
      await expectFits(page, `the Bazar Blot auction after a contra in ${language}`, TABLE);
      await expectAuctionSheet(page, `the Bazar Blot auction after a contra in ${language}`);
      // Pilotta (US-217): eighteen values and the four suits, and the double; then, at the Greek ladder's third step, pass
      // and the fourth vida, the longest name of a step.
      const pilotta = worstCase("contree_bidding");
      Object.assign(pilotta.bidding, { variant: "PILOTTA", coincheAllowed: true, highestBidder: LONG_NAMES[1], highestBid: 9, highestBidSuit: "HEARTS" });
      await serveApi(page, { table: pilotta });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.auction")).toBeVisible();
      await expectFits(page, `the Pilotta auction in ${language}`, TABLE);
      await expectAuctionSheet(page, `the Pilotta auction in ${language}`);
      const vida = worstCase("contree_bidding");
      Object.assign(vida.bidding, {
        variant: "PILOTTA",
        coincheAllowed: false,
        recontraAllowed: true,
        contra: true,
        doublings: 3,
        highestBidder: LONG_NAMES[1],
        highestBid: 25,
        highestBidSuit: "SPADES"
      });
      Object.assign(vida.table, { variant: "PILOTTA", pilottaRules: "VIDA" });
      await serveApi(page, { table: vida });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.auction")).toBeVisible();
      await expectFits(page, `the Pilotta auction at the third vida in ${language}`, TABLE);
      await expectAuctionSheet(page, `the Pilotta auction at the third vida in ${language}`);
      // Schieber (US-220): the six modes with their multipliers and Schieben.
      const schieber = worstCase("classic_auction_round_2");
      Object.assign(schieber.bidding, { variant: "SCHIEBER", round: 1, upturnedCard: null });
      Object.assign(schieber.table, { variant: "SCHIEBER", schieberRules: { multipliers: true } });
      await serveApi(page, { table: schieber });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("button.mode")).toHaveCount(6);
      await expectFits(page, `the Schieber choice in ${language}`, TABLE);
      await expectAuctionSheet(page, `the Schieber choice in ${language}`);
      // Coiffeur (US-221): the ten cells, then a joker's ten contracts.
      const coiffeur = coiffeurChoice(worstCase("classic_auction_round_2"), ["SLALOM", "GUSTAV", "JOKER1", "JOKER2"]);
      await serveApi(page, { table: coiffeur });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("[data-multiplier]")).toHaveCount(10);
      await expectFits(page, `the Coiffeur choice in ${language}`, TABLE);
      await expectAuctionSheet(page, `the Coiffeur choice in ${language}`);
      await page.locator('button[data-choice="JOKER1"]').click();
      await expect(page.locator("[data-play]")).toHaveCount(10);
      await expectFits(page, `the joker's contract in ${language}`, TABLE);
    });

    test("Differenzler's prediction, trick, result and match end, with the longest names and numbers", async ({ page }) => {
      const open = async (table: ReturnType<typeof worstCase>, path: string) => {
        await serveApi(page, { table });
        await page.goto(path, { waitUntil: "networkidle" });
      };
      await open(differenzlerPrediction(worstCase("classic_auction_round_2"), true), `/play/bot/bidding/${TABLE_ID}`);
      await expect(page.locator("section.auction input")).toBeVisible();
      await expectScoresClear(page);
      await expectFits(page, `the Differenzler prediction in ${language}`, TABLE);
      await expectAuctionSheet(page, `the Differenzler prediction in ${language}`);
      await open(differenzlerTrick(worstCase("trick_under_review"), 4, true), `/online/private/table/${TABLE_ID}`);
      await expect(page.locator(".hand .hand-card")).toHaveCount(9);
      await expectScoresClear(page);
      await expectFits(page, `a Differenzler trick in ${language}`, TABLE);
      await open(differenzlerResult(worstCase("round_over_with_announcements"), false, true), `/play/bot/game/${TABLE_ID}`);
      await expect(page.locator("section.result tbody tr")).toHaveCount(4);
      await expectFits(page, `the Differenzler round result in ${language}`, TABLE);
      await open(differenzlerResult(worstCase("round_over_with_announcements"), true, true), `/play/bot/game/${TABLE_ID}`);
      await expect(page.getByRole("dialog").locator("tbody tr")).toHaveCount(4);
      await expectFits(page, `the Differenzler match end in ${language}`);
    });

    test("mid-trick, with eight cards in hand", async ({ page }) => {
      await serveApi(page, { table: worstCase("trick_under_review") });
      await page.goto(`/online/private/table/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator(".hand .hand-card")).toHaveCount(8);
      await expectFits(page, `mid-trick in ${language}`, TABLE);
    });

    test("the round result and the match end", async ({ page }) => {
      const result = worstCase("round_over_with_announcements");
      await serveApi(page, { table: result });
      await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.result")).toBeVisible();
      await expectFits(page, `the round result in ${language}`, TABLE);
      // Bazar Blot (US-216): the longest score text, a failed bid under recontra written in tens.
      const bazar = worstCase("round_over_with_announcements");
      Object.assign(bazar.board, { variant: "BAZAR_BLOT", coinched: true, recontra: true });
      Object.assign(bazar.board.roundResult, { contractMade: false, capotTeam: null, northSouthBid: 24, eastWestBid: 0 });
      await serveApi(page, { table: bazar });
      await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.result")).toBeVisible();
      await expectFits(page, `the Bazar Blot round result in ${language}`, TABLE);
      // Pilotta (US-217): a failed bid under the fourth vida, written in tens.
      const pilotta = worstCase("round_over_with_announcements");
      Object.assign(pilotta.board, { variant: "PILOTTA", coinched: true, recontra: true, doublings: 4 });
      Object.assign(pilotta.board.roundResult, { contractMade: false, capotTeam: null, northSouthBid: 25, eastWestBid: 0 });
      await serveApi(page, { table: pilotta });
      await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.result")).toBeVisible();
      await expectFits(page, `the Pilotta round result in ${language}`, TABLE);
      // Schieber (US-220): a match under the Undenufe's four times.
      const schieber = worstCase("round_over_with_announcements");
      Object.assign(schieber.board, { variant: "SCHIEBER", multiplier: 4 });
      Object.assign(schieber.board.roundResult, { capotTeam: "North–South", multiplier: 4 });
      await serveApi(page, { table: schieber });
      await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.result")).toBeVisible();
      await expectFits(page, `the Schieber round result in ${language}`, TABLE);
      // Coiffeur (US-221): a full slate of the largest scores, 2,570 a cell and five-digit totals.
      const coiffeur = coiffeurResult(worstCase("round_over_with_announcements"), 10, true);
      await serveApi(page, { table: coiffeur });
      await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.result tbody tr")).toHaveCount(10);
      await expectFits(page, `the Coiffeur slate in ${language}`, TABLE);
      const end = worstCase("round_over_with_announcements");
      end.match = {
        complete: true,
        eastWest: LARGEST_SCORE,
        northSouth: LARGEST_SCORE - 1,
        winner: LONG_NAMES[0],
        target: 1000,
        recap: {
          rounds: 99,
          biggestRound: { round: 99, team: LONG_NAMES[0], points: LARGEST_SCORE },
          announcements: {
            northSouth: { tierce: 99, cinquante: 99, cent: 99, carre: 99 },
            eastWest: { tierce: 99, cinquante: 99, cent: 99, carre: 99 }
          }
        }
      };
      await serveApi(page, { table: end });
      await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.getByRole("dialog")).toBeVisible();
      await expectFits(page, `the match end in ${language}`, TABLE);
    });

    test("the round review with a bid mistake and two card mistakes", async ({ page }) => {
      const mistakes = [
        { code: "BID_TOO_HIGH", seat: 1 },
        { code: "FORGOT_TRUMP_COUNT", seat: 1, trick: 0, position: 0 },
        { code: "HELD_BACK_POINTS", seat: 2, trick: 0, position: 1 }
      ];
      await serveApi(page, { table: worstCase("round_over_with_announcements"), routes: { [`/api/tables/${TABLE_ID}/mistakes`]: mistakes } });
      await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
      await page
        .locator("section.result button")
        .filter({ has: page.locator(".lucide-history") })
        .click();
      const review = page.getByRole("dialog");
      await expect(review.locator("ul.mistakes li")).toHaveCount(1);
      await expectFits(page, `the review's bid mistake in ${language}`, TABLE);
      await review.locator(".actions button").last().click();
      await expect(review.locator("ul.mistakes li")).toHaveCount(2);
      await expectFits(page, `the review's card mistakes in ${language}`, TABLE);
    });

    test("the lobby, with a long code", async ({ page }) => {
      await serveApi(page, { table: worstCase("lobby_waiting") });
      await page.goto(`/online/private/table/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expect(page.locator("section.lobby")).toBeVisible();
      await expectFits(page, `the lobby in ${language}`, TABLE);
      await expectLobbySeatsVisible(page, `the lobby in ${language}`);
    });

    test("the friends panel with long friends and the private panel with a long name", async ({ page }) => {
      const friends = {
        code: LONG_CODE,
        friends: LONG_NAMES.map((name, index) => ({ id: `f${index}`, name, online: index % 2 === 0 })),
        requests: [{ id: "r1", name: LONG_CREW_NAME }],
        invites: []
      };
      await serveApi(page, { account: signedIn, routes: { "/api/friends": friends } });
      await page.goto("/tables?panel=friends", { waitUntil: "networkidle" });
      await expect(page.getByText(LONG_NAMES[1]).first()).toBeVisible();
      await expectFits(page, `the friends panel in ${language}`);
      await page.goto("/online/private", { waitUntil: "networkidle" });
      await page.locator("input[name=playerName]").first().fill(LONG_NAMES[2]);
      await expectFits(page, `the private panel in ${language}`);
    });

    test("the statistics and the leaderboard with the largest numbers", async ({ page }) => {
      const row = (key: string) => ({ key, played: LARGEST_SCORE, won: LARGEST_SCORE - 1, lost: 1, winRate: 100 });
      const match = {
        endedAt: "2026-11-20T18:00:00Z",
        mode: "SOLO",
        difficulty: "CHALLENGING",
        variant: "CONTREE",
        target: 2000,
        partner: LONG_NAMES[1],
        opponents: [LONG_NAMES[2], LONG_NAMES[3]],
        teamScore: LARGEST_SCORE,
        opponentScore: LARGEST_SCORE - 1,
        won: true
      };
      const rows = LONG_NAMES.map((name, index) => ({ rank: index + 1, name, rating: 2999 - index, matches: LARGEST_SCORE }));
      await serveApi(page, {
        account: signedIn,
        routes: {
          "/api/statistics": {
            overall: { played: LARGEST_SCORE, won: LARGEST_SCORE - 1, lost: 1, winRate: 100 },
            contracts: {
              taken: LARGEST_SCORE,
              made: LARGEST_SCORE,
              coinchesByTeam: 9999,
              coinchesByTeamWon: 9999,
              coinchesAgainstTeam: 9999,
              coinchesAgainstTeamWon: 9999,
              capots: 9999,
              belotes: 9999
            },
            averagePointsPerRound: 162,
            byVariant: [row("CLASSIC"), row("CONTREE")],
            byDifficulty: [row("RELAXED"), row("CHALLENGING")],
            recentMatches: [match, match, match]
          },
          "/api/ratings": { ratings: [{ variant: "CLASSIC", rating: 2999, deviation: 350, matches: LARGEST_SCORE, history: [{ rating: 1500 }, { rating: 2999 }] }] },
          "/api/leaderboard?variant=CLASSIC": { rows, mine: { rank: 4321, name: LONG_NAMES[3], rating: 2999, matches: LARGEST_SCORE }, minMatches: 10 },
          "/api/daily?day=today": { day: "2026-11-24", variant: "CLASSIC", rows: rows.map((entry) => ({ rank: entry.rank, name: entry.name, score: 162 })) }
        }
      });
      await page.goto("/stats", { waitUntil: "networkidle" });
      await expect(page.getByText(LONG_NAMES[1]).first()).toBeVisible();
      await expectFits(page, `the statistics in ${language}`);
      await page.goto("/leaderboard", { waitUntil: "networkidle" });
      await expect(page.getByText(LONG_NAMES[0]).first()).toBeVisible();
      await expectFits(page, `the leaderboard in ${language}`);
    });

    test("settings with a long name, the Me tab and the sheets", async ({ page }) => {
      await serveApi(page, { account: signedIn });
      await page.goto("/settings", { waitUntil: "networkidle" });
      await expectFits(page, `settings in ${language}`);
      await serveApi(page);
      for (const [path, step] of [
        ["/settings", "the Me tab"],
        ["/play/bot", "the setup sheet"],
        ["/online/private/new", "the crew setup sheet"],
        ["/play/local", "the pass and play sheet"],
        ["/rules", "the rules sheet"],
        ["/tutorial", "the tutorial"],
        ["/privacy", "the privacy policy"]
      ] as const) {
        await page.goto(path, { waitUntil: "networkidle" });
        if (path === "/play/bot" || path === "/play/local") {
          for (const field of await page.locator("input.field").all()) if (await field.isVisible()) await field.fill(LONG_NAMES[0]);
        }
        await expectFits(page, `${step} in ${language}`);
      }
    });
  });
}

// The text-size cases run in Chromium, which can be told the font size the way the browser's setting does (the other engines
// have no such switch in Playwright). Every length of the page is in rem, so it follows the root font size, which is the setting.
test.describe("larger text", () => {
  // These cases set the size of their own window, so one project runs them: the others would repeat them.
  test.beforeEach(({ browserName }, testInfo) => {
    test.skip(browserName !== "chromium" || testInfo.project.name !== "desktop", "the cases bring their own window size");
  });

  /** The browser's default font size, as its setting (not a zoom): the root font size of a page that does not set one. */
  async function setDefaultFont(page: Page, px: number) {
    const session = await page.context().newCDPSession(page);
    await session.send("Page.setFontSizes", { fontSizes: { standard: px, fixed: px, sansSerif: px, serif: px } });
  }

  /** The controls are in the viewport or reached by scrolling, and nothing makes the page wider than the screen. */
  async function expectReachable(page: Page, step: string, options: Parameters<typeof findLayoutViolations>[1] = { exemptions: EXEMPTIONS }) {
    const violations = (await findLayoutViolations(page, options)).filter((violation) => violation.invariant === "scroll" || violation.invariant === "clipped");
    const size = page.viewportSize();
    expect(violations.map(describe), `reach of "${step}" at ${size?.width}×${size?.height}`).toEqual([]);
  }

  const screens: Array<[string, string, boolean]> = [
    ["/play/bot", "the setup sheet", true],
    ["/settings", "settings", true],
    ["/online/private", "the crew tab", true],
    ["/rules", "the rules sheet", true]
  ];

  test("the default font size at 200%, on a laptop", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await setDefaultFont(page, 32);
    await serveApi(page, { account: signedIn });
    for (const [path, step] of screens) {
      await page.goto(path, { waitUntil: "networkidle" });
      expect(await page.evaluate(() => parseFloat(getComputedStyle(document.documentElement).fontSize)), "the setting reaches the page").toBe(32);
      await expectReachable(page, `${step}, font at 200%`);
    }
  });

  test("the page zoomed to 200% at 1280 px", async ({ browser }) => {
    // A zoom of 200% halves the viewport in CSS pixels and doubles the pixel ratio: 1280×800 shows as 640×400.
    const context = await browser.newContext({ viewport: { width: 640, height: 400 }, deviceScaleFactor: 2, locale: "en-US" });
    try {
      await context.addInitScript(() => {
        try {
          localStorage.setItem("beelot.language", "en");
          localStorage.setItem("beelot.pace", "quick");
        } catch {
          /* storage is blocked: the defaults apply */
        }
      });
      const page = await context.newPage();
      await serveApi(page, { account: signedIn });
      for (const [path, step] of screens) {
        await page.goto(path, { waitUntil: "networkidle" });
        await expectReachable(page, `${step}, zoom at 200%`);
      }
      await serveApi(page, { table: worstCase("classic_auction_round_2") });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expectReachable(page, "the auction, zoom at 200%", TABLE);
    } finally {
      await context.close();
    }
  });

  test("large text on a phone", async ({ browser }) => {
    // What an Android phone does when its font size is set to the largest: the default font size grows to 150%.
    const context = await browser.newContext({ viewport: { width: 375, height: 667 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true, locale: "en-US" });
    try {
      await context.addInitScript(() => {
        try {
          localStorage.setItem("beelot.language", "en");
          localStorage.setItem("beelot.pace", "quick");
        } catch {
          /* storage is blocked: the defaults apply */
        }
      });
      const page = await context.newPage();
      await setDefaultFont(page, 24);
      await serveApi(page, { account: signedIn });
      for (const [path, step] of screens) {
        await page.goto(path, { waitUntil: "networkidle" });
        await expectReachable(page, `${step}, large text`);
      }
      await serveApi(page, { table: worstCase("classic_auction_round_2") });
      await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
      await expectReachable(page, "the auction, large text", TABLE);
    } finally {
      await context.close();
    }
  });

  // The text size chosen in Settings (US-236), at its largest, on a phone and on a laptop.
  for (const [label, viewport] of [
    ["a phone", { width: 375, height: 667 }],
    ["a laptop", { width: 1280, height: 800 }]
  ] as const) {
    test(`the extra large text size of Settings on ${label}`, async ({ browser }) => {
      const context = await browser.newContext({ viewport, deviceScaleFactor: 2, locale: "en-US" });
      try {
        await context.addInitScript(() => {
          try {
            localStorage.setItem("beelot.language", "en");
            localStorage.setItem("beelot.pace", "quick");
            localStorage.setItem("beelot.text-size", "extra-large");
          } catch {
            /* storage is blocked: the defaults apply */
          }
        });
        const page = await context.newPage();
        await serveApi(page, { account: signedIn });
        for (const [path, step] of screens) {
          await page.goto(path, { waitUntil: "networkidle" });
          expect(await page.evaluate(() => parseFloat(getComputedStyle(document.documentElement).fontSize)), "the setting reaches the page").toBe(24);
          await expectReachable(page, `${step}, extra large text size`);
        }
        await serveApi(page, { table: worstCase("classic_auction_round_2") });
        await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
        await expectReachable(page, "the auction, extra large text size", TABLE);
      } finally {
        await context.close();
      }
    });
  }
});
