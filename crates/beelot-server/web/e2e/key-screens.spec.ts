// The key screens, each driven to its state and checked for the four layout invariants (US-201): no sideways scroll, nothing
// clipped, nothing overlapping, touch targets of 44 px. The tables are the recorded snapshots of tests/contract, served from the
// page's side (mock.ts), so that a state like the match end is reached in one step and is the same on every run and every size.
// The tests that play a real round (solo-round, auction-layout) call the same helper on the live game.
import type { Page } from "@playwright/test";
import { tabs } from "../src/lib/models/routes";
import { expect, test } from "./fixtures";
import { describe, type Exemption, expectLayout, findLayoutViolations } from "./layout";
import { expectAuctionSheet, expectLegalCards, expectLobbySeatsVisible, expectPlayedCardsVisible, TABLE } from "./table-layout";
import { coiffeurChoice, coiffeurResult } from "./coiffeur";
import { differenzlerPrediction, differenzlerResult, differenzlerTrick, expectResultTitleClear, expectScoresClear } from "./differenzler";
import { fixture, serveApi, type Snapshot, TABLE_ID } from "./mock";

const EXEMPTIONS: Exemption[] = [
  {
    selector: "input.box",
    invariant: "touch",
    below: 340,
    reason: "six boxes of 44 px need 284 px and the card of a 320 px screen leaves 248 px; they are 37 px wide, side by side, and the code can be pasted"
  }
];

/** With the text at 200%: nothing makes the page wider than the screen, and nothing is cut off. */
async function expectReachable(page: Page, step: string) {
  const violations = (await findLayoutViolations(page, { exemptions: EXEMPTIONS })).filter((violation) => violation.invariant === "scroll" || violation.invariant === "clipped");
  expect(violations.map(describe), `reach of "${step}"`).toEqual([]);
}

const guest = { signedIn: false };
const signedIn = { signedIn: true, name: "Ana" };

/** The table of a snapshot, opened at the address of its kind. */
async function openTable(page: import("@playwright/test").Page, table: Snapshot, path: string, account: object = guest) {
  await serveApi(page, { table, account });
  await page.goto(path, { waitUntil: "networkidle" });
}

test.describe("the table", () => {
  test("the Classic auction, with the choices of the player's turn", async ({ page }) => {
    await openTable(page, fixture("classic_auction_round_2"), `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expect(page.locator(".hand")).toBeVisible();
    await expectLayout(page, "the Classic auction", TABLE);
    await expectAuctionSheet(page, "the Classic auction");
  });

  test("the Contrée auction, with a value, a suit and the coinche", async ({ page }) => {
    const table = fixture("contree_bidding");
    // An opponent holds the highest bid, and coinche is allowed: the panel shows its choices and the coinche button.
    Object.assign(table.bidding, { coincheAllowed: true, highestBidder: "Camille", highestBid: 110, highestBidSuit: "HEARTS" });
    await openTable(page, table, `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expect(page.getByRole("button", { name: /^Coinche/ })).toBeVisible();
    await expectLayout(page, "the Contrée auction with the coinche choice", TABLE);
    await expectAuctionSheet(page, "the Contrée auction", { highBid: true, shut: true });
  });

  test("a Contrée bidding lesson: the coach over the auction, and why not another call", async ({ page }) => {
    const table = fixture("contree_bidding");
    table.tutorial = {
      lesson: "how-high",
      lessonDone: false,
      callCoach: {
        progress: { step: 0, steps: 1, number: 4, lessons: 6 },
        call: { type: "contract", value: 100, suit: "CLUBS" },
        why: "BID_HAND_VALUE",
        others: [{ call: { type: "pass" }, whyNot: "HAND_IS_STRONG_ENOUGH" }]
      }
    };
    await openTable(page, table, `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expect(page.locator("section.coach")).toContainText(/Lesson 4 of 6/);
    await expect(page.locator(".hand")).toBeVisible();
    await expectLayout(page, "a Contrée bidding lesson", TABLE);
    // A call other than the coached one is explained, not made.
    await page.locator(".auction button:not([disabled])", { hasText: /^Pass/ }).first().click();
    await expect(page.locator("section.coach .why-not")).toContainText(/not pass/i);
    await expectLayout(page, "a Contrée bidding lesson, a wrong call explained", TABLE);
  });

  test("a Classic bidding lesson: the coach over the take or pass choice", async ({ page }) => {
    const table = fixture("classic_auction_round_2");
    table.tutorial = {
      lesson: "second-round",
      lessonDone: false,
      callCoach: {
        progress: { step: 1, steps: 2, number: 3, lessons: 6 },
        call: { type: "trump", suit: "SPADES" },
        why: "TAKE",
        others: [{ call: { type: "pass" }, whyNot: "HAND_IS_STRONG_ENOUGH" }]
      }
    };
    await openTable(page, table, `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expect(page.locator("section.coach")).toContainText(/Step 2 of 2/);
    await expect(page.locator(".hand")).toBeVisible();
    await expectLayout(page, "a Classic bidding lesson", TABLE);
  });

  test("the Bela auction, with the four suits and dalje, the dealer unable to pass", async ({ page }) => {
    const table = fixture("classic_auction_round_2");
    // Bela names the trump among six cards in one round; the viewer deals, so "Dalje" is disabled and says why (US-218).
    Object.assign(table.bidding, { variant: "BELA", round: 1, upturnedCard: null, dealerIndex: table.bidding.currentPlayerIndex });
    Object.assign(table.table, { variant: "BELA" });
    await openTable(page, table, `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expect(page.locator("button.trump")).toHaveCount(4);
    await expectLayout(page, "the Bela auction", TABLE);
    await expectAuctionSheet(page, "the Bela auction");
  });

  test("the Klaverjas auction, with the four suits and pass, the dealer bound to play", async ({ page }) => {
    const table = fixture("classic_auction_round_2");
    // Klaverjas names the trump among eight cards in one round; the viewer deals, so "Pass" is disabled and says why (US-213).
    Object.assign(table.bidding, { variant: "KLAVERJAS", round: 1, upturnedCard: null, dealerIndex: table.bidding.currentPlayerIndex });
    Object.assign(table.table, { variant: "KLAVERJAS" });
    await openTable(page, table, `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expect(page.locator("button.trump")).toHaveCount(4);
    await expectLayout(page, "the Klaverjas auction", TABLE);
  });

  // Every deck and an avatar on a trick (US-235): the same four layout invariants with the Belgian, Spanish and Swiss suits.
  for (const faces of ["french", "belgian", "spanish", "swiss"]) {
    test(`a trick with the ${faces} suits and an avatar at every human seat`, async ({ page }) => {
      const table = fixture("trick_under_review");
      Object.assign(table.table, { variant: faces === "swiss" ? "SCHIEBER" : table.table.variant });
      if (faces === "swiss") Object.assign(table.board, { variant: "SCHIEBER" });
      const avatars = ["bee", "fox", "owl", "crown"];
      table.table.seats.forEach((seat: { type: string; avatar?: string }, index: number) => {
        if (seat.type === "HUMAN") seat.avatar = avatars[index];
      });
      await page.addInitScript((value) => {
        localStorage.setItem("beelot.card-faces", value);
        localStorage.setItem("beelot.avatar", "bee");
      }, faces);
      await openTable(page, table, `/online/private/table/${TABLE_ID}`);
      await expect(page.locator(".hand")).toBeVisible();
      await expect(page.locator(".trick")).toBeVisible();
      await expectLayout(page, `a trick with the ${faces} suits`, TABLE);
    });
  }

  // The player's turn (US-270): the legal cards say Play, the others are dimmed, the status line states the rule, and with Confirm before
  // playing the first tap lifts a card and the second plays it.
  test("the player's turn: legal cards tagged, the rule in the status line, and Confirm before playing", async ({ page }) => {
    const table = fixture("trick_under_review");
    const { board } = table;
    Object.assign(board, { reviewingCompletedTrick: false, currentTrick: [], trickWinner: null });
    board.legalCards = board.hand.slice(0, 2);
    board.illegalCards = board.hand.slice(2).map((card: object) => ({ card, reason: "MUST_TRUMP", suit: null }));
    await page.addInitScript(() => localStorage.setItem("beelot.confirm-play", "true"));
    await openTable(page, table, `/online/private/table/${TABLE_ID}`);
    await expect(page.locator(".hand .hand-card.legal").first()).toBeVisible();
    await expect(page.locator(".status")).toContainText("You must trump.");
    await expectLayout(page, "the player's turn", TABLE);
    await expectLegalCards(page, "the player's turn");
    const posted: string[] = [];
    page.on("request", (request) => request.method() === "POST" && posted.push(request.url()));
    const card = page.locator(".hand .hand-card.legal").first();
    await card.click();
    await expect(card).toHaveClass(/lifted/);
    await expect(page.locator(".status")).toContainText("Tap again to play");
    expect(posted, "the first tap sends nothing").toEqual([]);
    await card.click();
    await expect.poll(() => posted.length, "the second tap plays the card").toBeGreaterThan(0);
  });

  test("the Schieber choice, with the six modes and their multipliers, and Schieben", async ({ page }) => {
    const table = fixture("classic_auction_round_2");
    // Forehand chooses the trump, Obenabe or Undenufe, or pushes the choice to the partner (US-220); with the Swiss cards.
    Object.assign(table.bidding, { variant: "SCHIEBER", round: 1, upturnedCard: null });
    Object.assign(table.table, { variant: "SCHIEBER", schieberRules: { multipliers: true } });
    await page.addInitScript(() => localStorage.setItem("beelot.card-faces", "swiss"));
    await openTable(page, table, `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expect(page.locator("button.mode")).toHaveCount(6);
    await expect(page.locator('button[data-choice="schieben"]')).toBeVisible();
    await expectLayout(page, "the Schieber choice", TABLE);
    // The partner the choice was pushed to must choose: no Schieben.
    Object.assign(table.bidding, { pushed: true });
    await openTable(page, table, `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator('button[data-choice="schieben"]')).toHaveCount(0);
    await expectLayout(page, "the Schieber choice after a push", TABLE);
  });

  test("the Coiffeur choice, with the ten cells of the slate, Schieben, and the second steps", async ({ page }) => {
    // Forehand chooses an open cell or pushes (US-221); Slalom asks its start, a joker the contract it plays.
    const table = coiffeurChoice(fixture("classic_auction_round_2"), ["CLUBS", "HEARTS", "SLALOM", "GUSTAV", "JOKER1", "JOKER2"]);
    await openTable(page, table, `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expect(page.locator("[data-multiplier]")).toHaveCount(10);
    await expect(page.locator('button[data-choice="SPADES"]')).toBeDisabled();
    await expect(page.locator('button[data-choice="schieben"]')).toBeVisible();
    await expectLayout(page, "the Coiffeur choice", TABLE);
    await page.locator('button[data-choice="SLALOM"]').click();
    await expect(page.locator("[data-play]")).toHaveCount(2);
    await expectLayout(page, "the Slalom's start", TABLE);
    await page.locator('button[data-choice="back"]').click();
    await page.locator('button[data-choice="JOKER2"]').click();
    await expect(page.locator("[data-play]")).toHaveCount(10);
    await expectLayout(page, "the joker's contract", TABLE);
  });

  test("the Coiffeur round result with the slate, and the slate from the header", async ({ page }) => {
    await openTable(page, coiffeurResult(fixture("round_over_with_announcements")), `/play/bot/game/${TABLE_ID}`);
    const result = page.locator("section.result");
    await expect(result).toBeVisible();
    await expect(result.locator("tbody tr")).toHaveCount(10);
    await expect(result.locator("[data-just]")).toHaveCount(1);
    await expectLayout(page, "the Coiffeur round result", TABLE);
    // The table menu opens it too, where the account button may cover the header on a phone (table-layout.ts).
    await page.getByRole("button", { name: "Menu" }).click();
    await page.locator("button[data-menu-slate]").click();
    await expect(page.getByRole("dialog", { name: /slate/i })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog", { name: /slate/i })).toHaveCount(0);
    await page.locator("button[data-slate]").click();
    const sheet = page.getByRole("dialog", { name: /slate/i });
    await expect(sheet).toBeVisible();
    await expect(sheet.locator("tbody tr")).toHaveCount(10);
    await expectLayout(page, "the Coiffeur slate", TABLE);
  });

  test("the Differenzler setup, the players to choose and no target", async ({ page }) => {
    await serveApi(page);
    await page.goto("/games/differenzler", { waitUntil: "networkidle" });
    await page.getByRole("radio", { name: "3 players" }).click();
    await expect(page.locator('input[name="setup-target"]')).toHaveCount(0);
    await expectLayout(page, "the Differenzler setup");
  });

  test("the Differenzler prediction, three players and twelve cards", async ({ page }) => {
    await openTable(page, differenzlerPrediction(fixture("classic_auction_round_2")), `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction input")).toBeVisible();
    await expect(page.locator(".hand .hand-card")).toHaveCount(12);
    await expect(page.locator("header [data-player]")).toHaveCount(3);
    // The earlier predictions stand at their seats.
    await expect(page.locator(".seat.left .call, .seat.right .call")).toHaveText(["157", "157"]);
    await expectScoresClear(page);
    // The empty field's hint is whole.
    const field = page.locator("section.auction input");
    const fits = await field.evaluate((input: HTMLInputElement) => {
      const context = document.createElement("canvas").getContext("2d")!;
      const style = getComputedStyle(input, "::placeholder");
      context.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
      return context.measureText(input.placeholder).width <= input.clientWidth - 4;
    });
    expect(fits, "the placeholder fits the field").toBe(true);
    await expectLayout(page, "the Differenzler prediction", TABLE);
  });

  test("a Differenzler trick at a table of three: the trump, each seat's points and the nine or twelve tricks", async ({ page }) => {
    await openTable(page, differenzlerTrick(fixture("trick_under_review")), `/online/private/table/${TABLE_ID}`);
    await expect(page.locator(".hand .hand-card")).toHaveCount(12);
    await expect(page.locator(".felt")).toHaveAttribute("aria-label", /three-player/i);
    await expect(page.locator("header .deal")).toContainText(/hearts/i);
    await expect(page.getByRole("group", { name: /your cards/i })).toBeVisible();
    for (const side of [".seat.left", ".seat.right", ".seat.bottom"]) await expect(page.locator(`${side} .progress`)).toBeVisible();
    await expectScoresClear(page);
    await expectLayout(page, "a Differenzler trick of three", TABLE);
  });

  test("the Differenzler round result and match end, four players", async ({ page }) => {
    await openTable(page, differenzlerResult(fixture("round_over_with_announcements")), `/play/bot/game/${TABLE_ID}`);
    await expect(page.locator("section.result tbody tr")).toHaveCount(4);
    await expectScoresClear(page);
    await expectResultTitleClear(page);
    await expectLayout(page, "the Differenzler round result", TABLE);
    await openTable(page, differenzlerResult(fixture("round_over_with_announcements"), true), `/play/bot/game/${TABLE_ID}`);
    await expect(page.getByRole("dialog").locator("tbody tr")).toHaveCount(4);
    await expectLayout(page, "the Differenzler match end");
  });

  test("the Klaberjass auction, two seats with the opponent across the felt", async ({ page }) => {
    await openTable(page, fixture("klaberjass_auction"), `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expect(page.locator(".hand")).toBeVisible();
    await expect(page.locator(".felt")).toHaveAttribute("aria-label", /two-player/i);
    await expectLayout(page, "the Klaberjass auction", TABLE);
  });

  test("a Klaberjass trick, the hand of nine cards and the scores", async ({ page }) => {
    await openTable(page, fixture("klaberjass_trick"), `/play/bot/game/${TABLE_ID}`);
    await expect(page.locator(".hand")).toBeVisible();
    await expect(page.locator(".trick")).toBeVisible();
    await expectLayout(page, "a Klaberjass trick", TABLE);
    await expectPlayedCardsVisible(page, "a Klaberjass trick");
  });

  test("mid-trick: the cards played, the hand and the scores", async ({ page }) => {
    await openTable(page, fixture("trick_under_review"), `/online/private/table/${TABLE_ID}`);
    await expect(page.locator(".hand")).toBeVisible();
    await expect(page.locator(".trick")).toBeVisible();
    await expectLayout(page, "mid-trick", TABLE);
    await expectPlayedCardsVisible(page, "mid-trick");
  });

  test("the round result and its review", async ({ page }) => {
    await openTable(page, fixture("round_over_with_announcements"), `/play/bot/game/${TABLE_ID}`);
    const result = page.locator("section.result");
    await expect(result).toBeVisible();
    await expectResultTitleClear(page);
    await expectLayout(page, "the round result", TABLE);
    await result.getByRole("button", { name: /review round/i }).click();
    await expect(page.getByRole("dialog", { name: /review round/i })).toBeVisible();
    await expectLayout(page, "the round review", TABLE);
  });

  test("the round review names a bot's mistake and explains it", async ({ page }) => {
    const mistakes = [{ code: "TRUMPED_PARTNER", seat: 2, trick: 0, position: 1 }];
    await serveApi(page, { table: fixture("round_over_with_announcements"), account: guest, routes: { [`/api/tables/${TABLE_ID}/mistakes`]: mistakes } });
    await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
    await page
      .locator("section.result")
      .getByRole("button", { name: /review round/i })
      .click();
    const review = page.getByRole("dialog", { name: /review round/i });
    await review.getByRole("button", { name: "Next" }).click();
    await expect(review.locator("ul.mistakes")).toContainText("Trumped partner's trick");
    await expect(review.locator("ul.mistakes")).toContainText("keep your trump for another trick");
    await expectLayout(page, "the round review with a mistake", TABLE);
  });

  test("the match end", async ({ page }) => {
    const table = fixture("round_over_with_announcements");
    table.match = {
      complete: true,
      eastWest: 1020,
      northSouth: 760,
      winner: "East–West",
      target: 1000,
      recap: {
        rounds: 6,
        biggestRound: { round: 3, team: "East–West", points: 182 },
        announcements: {
          northSouth: { tierce: 1, cinquante: 0, cent: 0, carre: 0 },
          eastWest: { tierce: 2, cinquante: 1, cent: 0, carre: 1 }
        }
      }
    };
    await openTable(page, table, `/play/bot/game/${TABLE_ID}`);
    await expect(page.getByRole("dialog", { name: /win the match/i })).toBeVisible();
    // The utilities of the match end are in its More menu (US-271): the game file is one tap away there.
    await expect(page.getByRole("button", { name: "Rematch" })).toBeVisible();
    await page.getByRole("button", { name: "More" }).click();
    await expect(page.getByRole("button", { name: "Download game file" })).toBeVisible();
    await expectLayout(page, "the match end", TABLE);
  });

  test("the table menu with the game file, which downloads", async ({ page }) => {
    await openTable(page, fixture("round_over_with_announcements"), `/play/bot/game/${TABLE_ID}`);
    // The server's file (US-262), served from the page's side: the name comes from its header.
    const file = { format: "beelot-debug-1", entries: [] };
    await page.route(`**/api/tables/${TABLE_ID}/debug-file`, (route) =>
      route.fulfill({ json: file, headers: { "Content-Disposition": 'attachment; filename="beelot-game-classic-2026-12-11.json"' } })
    );
    await page.getByRole("button", { name: "Menu" }).click();
    const entry = page.locator("button[data-menu-debug-file]");
    await expect(entry).toBeVisible();
    await expectLayout(page, "the table menu with the game file", TABLE);
    const download = page.waitForEvent("download");
    await entry.click();
    const saved = await download;
    expect(saved.suggestedFilename()).toBe("beelot-game-classic-2026-12-11.json");
    const path = await saved.path();
    expect(JSON.parse(await (await import("node:fs/promises")).readFile(path, "utf8")).format).toBe("beelot-debug-1");
  });
});

test.describe("a private table's lobby", () => {
  // Two players, each in a browser context of their own, see the same lobby from their seat.
  test("the lobby of the owner and of the guest", async ({ page, browser }, testInfo) => {
    const owner = fixture("lobby_waiting");
    for (const seat of owner.table.seats) seat.you = seat.position === 0;
    await openTable(page, owner, `/online/private/table/${TABLE_ID}`);
    await expect(page.locator("section.lobby")).toBeVisible();
    await expectLayout(page, "the lobby, as the owner", TABLE);
    await expectLobbySeatsVisible(page, "the lobby, as the owner");
    await page.getByRole("button", { name: "QR code" }).click();
    await expect(page.locator('dialog svg[role="img"]')).toBeVisible();
    await expectLayout(page, "the lobby's QR code", TABLE);
    await page.keyboard.press("Escape");
    await expect(page.locator('dialog svg[role="img"]')).toHaveCount(0);

    const { viewport, hasTouch, isMobile, deviceScaleFactor, userAgent } = testInfo.project.use;
    const context = await browser.newContext({ viewport, hasTouch, isMobile, deviceScaleFactor, userAgent, locale: "en-US" });
    try {
      await context.addInitScript(() => {
        try {
          localStorage.setItem("beelot.language", "en");
          localStorage.setItem("beelot.pace", "quick");
        } catch {
          /* storage is blocked: the defaults apply */
        }
      });
      const other = await context.newPage();
      const guestView = fixture("lobby_waiting");
      for (const seat of guestView.table.seats) seat.you = seat.position === 1;
      await openTable(other, guestView, `/online/private/table/${TABLE_ID}`);
      await expect(other.locator("section.lobby")).toBeVisible();
      await expectLayout(other, "the lobby, as the guest", TABLE);
      await expectLobbySeatsVisible(other, "the lobby, as the guest");
    } finally {
      await context.close();
    }
  });
});

test.describe("the pages", () => {
  const friends = {
    code: "ABC234",
    friends: [
      { id: "f1", name: "Camille", online: true },
      { id: "f2", name: "Luc", online: false }
    ],
    requests: [{ id: "r1", name: "Manon" }],
    invites: []
  };

  test("the friends panel, signed in", async ({ page }) => {
    await serveApi(page, { account: signedIn, routes: { "/api/friends": friends } });
    await page.goto("/tables?panel=friends", { waitUntil: "networkidle" });
    await expect(page.getByText("Camille")).toBeVisible();
    await expectLayout(page, "the friends panel", { exemptions: EXEMPTIONS });
  });

  // A shared hand (US-234): eight tricks, and the answer of a "what if" from the first card. Only the layout is under test.
  const sharedHand = () => {
    const ranks = ["7", "8", "9", "10", "J", "Q", "K", "A"];
    const suits = ["C", "D", "H", "S"];
    const tricks = ranks.map((rank, index) => ({
      winner: index % 4,
      cards: [0, 1, 2, 3].map((offset) => ({ seat: (index + offset) % 4, card: `${rank}${suits[offset]}` }))
    }));
    return { variant: "CONTREE", trump: "SPADES", declarer: 0, tricks, points: { northSouth: 81, eastWest: 81 } };
  };

  test("a shared hand, with the answer of a what if", async ({ page }) => {
    const hand = sharedHand();
    await serveApi(page, {
      routes: {
        "/api/hands/abcdefghijklmnopqrstuv": hand,
        "/api/hands/abcdefghijklmnopqrstuv/what-if": { tricks: hand.tricks, points: { northSouth: 92, eastWest: 70 }, original: hand.points, announcements: false }
      }
    });
    await page.goto("/hand/abcdefghijklmnopqrstuv", { waitUntil: "networkidle" });
    await expect(page.getByRole("heading", { name: "Shared hand" })).toBeVisible();
    await page.locator("button.try").first().click();
    await expect(page.getByRole("heading", { name: "What if" })).toBeVisible();
    await expectLayout(page, "a shared hand with a what if", { exemptions: EXEMPTIONS });
  });

  test("a shared hand that no longer exists", async ({ page }) => {
    await serveApi(page);
    await page.goto("/hand/abcdefghijklmnopqrstuv", { waitUntil: "networkidle" });
    await expect(page.getByRole("alert")).toBeVisible();
    await expectLayout(page, "a missing shared hand", { exemptions: EXEMPTIONS });
  });

  test("the private panel, as a guest", async ({ page }) => {
    await serveApi(page);
    await page.goto("/online/private", { waitUntil: "networkidle" });
    await expectLayout(page, "the private panel as a guest", { exemptions: EXEMPTIONS });
  });

  test("the statistics, with a record, a rating and recent matches", async ({ page }) => {
    const row = (key: string, played: number, won: number) => ({ key, played, won, lost: played - won, winRate: Math.round((100 * won) / played) });
    const match = (won: boolean) => ({
      endedAt: "2026-11-20T18:00:00Z",
      mode: "SOLO",
      difficulty: "RELAXED",
      variant: "CONTREE",
      target: 1000,
      partner: "Camille",
      opponents: ["Luc", "Manon"],
      teamScore: won ? 1020 : 870,
      opponentScore: won ? 870 : 1020,
      won
    });
    await serveApi(page, {
      account: signedIn,
      routes: {
        "/api/statistics": {
          overall: { played: 12, won: 7, lost: 5, winRate: 58 },
          contracts: { taken: 20, made: 14, coinchesByTeam: 2, coinchesByTeamWon: 1, coinchesAgainstTeam: 1, coinchesAgainstTeamWon: 0, capots: 1, belotes: 3 },
          averagePointsPerRound: 84,
          byVariant: [row("CLASSIC", 8, 5), row("CONTREE", 4, 2)],
          byDifficulty: [row("RELAXED", 9, 6), row("CHALLENGING", 3, 1)],
          recentMatches: [match(true), match(false), match(true)]
        },
        "/api/ratings": {
          ratings: [
            { variant: "CLASSIC", rating: 1520, deviation: 90, matches: 14, history: [{ rating: 1500 }, { rating: 1512 }, { rating: 1520 }] },
            { variant: "CONTREE", rating: 1480, deviation: 160, matches: 3, history: [{ rating: 1500 }, { rating: 1480 }] }
          ]
        }
      }
    });
    await page.goto("/stats", { waitUntil: "networkidle" });
    await expect(page.getByText("Matches played")).toBeVisible();
    await expectLayout(page, "the statistics", { exemptions: EXEMPTIONS });
  });

  test("the statistics, with the costly cards of four weeks and their kinds (US-243)", async ({ page }) => {
    const week = (monday: string, rounds: number, costly: number) => ({ week: monday, rounds, costly, pointsLost: costly * 13 });
    await serveApi(page, {
      account: signedIn,
      routes: {
        "/api/statistics": {
          overall: { played: 4, won: 2, lost: 2, winRate: 50 },
          contracts: { taken: 6, made: 4, coinchesByTeam: 0, coinchesByTeamWon: 0, coinchesAgainstTeam: 0, coinchesAgainstTeamWon: 0, capots: 0, belotes: 1 },
          averagePointsPerRound: 80,
          byVariant: [],
          byDifficulty: [],
          recentMatches: [],
          mistakes: {
            weeks: [week("2026-11-02", 3, 5), week("2026-11-16", 4, 4), week("2026-11-23", 2, 1), week("2026-11-30", 5, 2)],
            kinds: [
              { reason: "WIN_CHEAPLY", count: 6 },
              { reason: "GIVE_POINTS", count: 4 },
              { reason: "LEAD_TRUMPS", count: 2 }
            ],
            analysedRounds: 14,
            partialRounds: 1
          }
        },
        "/api/ratings": { ratings: [] }
      }
    });
    await page.goto("/stats", { waitUntil: "networkidle" });
    await expect(page.getByRole("heading", { name: "My mistakes" })).toBeVisible();
    await expect(page.getByRole("img", { name: /Costly cards per round, by week/ })).toBeVisible();
    await expect(page.getByText("Win the trick cheaply (6)")).toBeVisible();
    await expectLayout(page, "the statistics with the costly cards", { exemptions: EXEMPTIONS });
  });

  test("the statistics, with the costly cards of two weeks: a list and no chart (US-243)", async ({ page }) => {
    await serveApi(page, {
      account: signedIn,
      routes: {
        "/api/statistics": {
          overall: { played: 2, won: 1, lost: 1, winRate: 50 },
          contracts: { taken: 2, made: 1, coinchesByTeam: 0, coinchesByTeamWon: 0, coinchesAgainstTeam: 0, coinchesAgainstTeamWon: 0, capots: 0, belotes: 0 },
          averagePointsPerRound: 70,
          byVariant: [],
          byDifficulty: [],
          recentMatches: [],
          mistakes: {
            weeks: [
              { week: "2026-11-23", rounds: 2, costly: 1, pointsLost: 12 },
              { week: "2026-11-30", rounds: 1, costly: 0, pointsLost: 0 }
            ],
            kinds: [{ reason: "LEAD_LOW", count: 1 }],
            analysedRounds: 3,
            partialRounds: 0
          }
        },
        "/api/ratings": { ratings: [] }
      }
    });
    await page.goto("/stats", { waitUntil: "networkidle" });
    await expect(page.getByText("The chart appears once you have played in three different weeks.")).toBeVisible();
    await expect(page.getByRole("img", { name: /Costly cards per round/ })).toHaveCount(0);
    await expectLayout(page, "the statistics with two weeks of costly cards", { exemptions: EXEMPTIONS });
  });

  test("the statistics, as a guest asked to sign in", async ({ page }) => {
    await serveApi(page, { routes: { "/api/statistics": { status: 401, json: {} } } });
    await page.goto("/stats", { waitUntil: "networkidle" });
    await expect(page.getByText(/sign in to see your statistics/i)).toBeVisible();
    await expectLayout(page, "the statistics as a guest", { exemptions: EXEMPTIONS });
  });

  test("the matches, with a score sheet open (US-276)", async ({ page }) => {
    const match = (id: string, variant: string) => ({
      id,
      endedAt: "2026-11-24T18:00:00Z",
      mode: "PUBLIC",
      variant,
      partner: "Maximilienne-Constance",
      opponents: ["Camille", "Bartholomew-Fitzgerald"],
      teamScore: 1020,
      opponentScore: 870,
      won: true,
      target: 1000
    });
    await serveApi(page, {
      account: signedIn,
      routes: {
        "/api/statistics": {
          overall: { played: 2, won: 2, lost: 0, winRate: 100 },
          contracts: { taken: 0, made: 0, coinchesByTeam: 0, coinchesByTeamWon: 0, coinchesAgainstTeam: 0, coinchesAgainstTeamWon: 0, capots: 0, belotes: 0 },
          averagePointsPerRound: null,
          byVariant: [],
          byDifficulty: [],
          recentMatches: [match("m1", "CONTREE"), match("m2", "BAZAR_BLOT")]
        },
        "/api/matches/m1/rounds/0": {
          variant: "SCHIEBER",
          players: ["You", "Camille", "Maximilienne-Constance", "Bartholomew-Fitzgerald"],
          trump: "HEARTS",
          declarer: 0,
          direction: "COUNTER_CLOCKWISE",
          whatIf: false,
          tricks: ["6", "7", "8", "9", "10", "J", "Q", "K", "A"].map((rank) => ({ winner: 0, cards: ["H", "D", "C", "S"].map((suit, seat) => ({ seat, card: `${rank}${suit}` })) }))
        },
        "/api/matches/m1": { variant: "CONTREE", rounds: [{ taker: "us", trump: "ALL_TRUMPS", contractValue: 160, coinched: true, made: false, us: 0, them: 322, replay: true }] }
      }
    });
    await page.goto("/stats?panel=matches", { waitUntil: "networkidle" });
    await page.getByRole("button", { name: "Score sheet" }).first().click();
    await expect(page.locator("ol.rounds li")).toBeVisible();
    await expectLayout(page, "the matches with a score sheet", { exemptions: EXEMPTIONS });
    // The widest round to replay: nine cards in each of four hands.
    await page.getByRole("button", { name: /^Replay/ }).click();
    await expect(page.getByRole("dialog").getByRole("button", { name: "Next" })).toBeVisible();
    await expectLayout(page, "the replay of a match's round", { exemptions: EXEMPTIONS });
  });

  // The open score sheet and the replay in the right-to-left language with the browser's text at 200% (US-276).
  test("the matches and a replay, in Arabic with larger text (US-276)", async ({ page, context, browserName }, testInfo) => {
    // Only Chromium can be told the font size; the case brings its own window, like the other larger-text checks.
    test.skip(browserName !== "chromium" || testInfo.project.name !== "desktop", "one window of its own");
    await page.setViewportSize({ width: 1280, height: 800 });
    await context.addInitScript(() => localStorage.setItem("beelot.language", "ar"));
    const session = await page.context().newCDPSession(page);
    await session.send("Page.setFontSizes", { fontSizes: { standard: 32, fixed: 32 } });
    const match = (id: string, variant: string) => ({
      id,
      endedAt: "2026-11-24T18:00:00Z",
      mode: "PUBLIC",
      variant,
      partner: "Maximilienne-Constance",
      opponents: ["Camille", "Bartholomew-Fitzgerald"],
      teamScore: 1020,
      opponentScore: 870,
      won: true,
      target: 1000
    });
    await serveApi(page, {
      account: signedIn,
      routes: {
        "/api/statistics": {
          overall: { played: 2, won: 2, lost: 0, winRate: 100 },
          contracts: { taken: 0, made: 0, coinchesByTeam: 0, coinchesByTeamWon: 0, coinchesAgainstTeam: 0, coinchesAgainstTeamWon: 0, capots: 0, belotes: 0 },
          averagePointsPerRound: null,
          byVariant: [],
          byDifficulty: [],
          recentMatches: [match("m1", "CONTREE"), match("m2", "BAZAR_BLOT")]
        },
        "/api/matches/m1/rounds/0": {
          variant: "SCHIEBER",
          players: ["You", "Camille", "Maximilienne-Constance", "Bartholomew-Fitzgerald"],
          trump: "HEARTS",
          declarer: 0,
          direction: "COUNTER_CLOCKWISE",
          whatIf: false,
          tricks: ["6", "7", "8", "9", "10", "J", "Q", "K", "A"].map((rank) => ({ winner: 0, cards: ["H", "D", "C", "S"].map((suit, seat) => ({ seat, card: `${rank}${suit}` })) }))
        },
        "/api/matches/m1": { variant: "CONTREE", rounds: [{ taker: "us", trump: "ALL_TRUMPS", contractValue: 160, coinched: true, made: false, us: 0, them: 322, replay: true }] }
      }
    });
    await page.goto("/stats?panel=matches", { waitUntil: "networkidle" });
    await page.locator("li.match button").first().click();
    await expect(page.locator("ol.rounds button")).toBeVisible();
    await expectReachable(page, "the score sheet in Arabic at 200%");
    await page.locator("ol.rounds button").click();
    await expect(page.getByRole("dialog").locator(".board")).toBeVisible();
    await expectReachable(page, "the replay in Arabic at 200%");
  });

  test("the leaderboard and the daily deal", async ({ page }) => {
    const rows = Array.from({ length: 8 }, (_, index) => ({
      rank: index + 1,
      name: ["Ana", "Camille", "Luc", "Manon", "Ben", "Zoé", "Inès", "Hugo"][index],
      rating: 1800 - index * 40,
      matches: 40 - index
    }));
    await serveApi(page, {
      account: signedIn,
      routes: {
        "/api/leaderboard?variant=CLASSIC": {
          rows,
          mine: { rank: 4, name: "Manon", rating: 1680, matches: 37 },
          minMatches: 10,
          season: null,
          seasons: ["2026-Q4", "2026-Q3", "2026-Q2", "2026-Q1", "2025-Q4", "2025-Q3"].map((id, index) => ({ id, current: index === 0 }))
        },
        "/api/daily?day=today": {
          day: "2026-11-24",
          variant: "CLASSIC",
          rows: rows.slice(0, 3).map((entry) => ({ rank: entry.rank, name: entry.name, score: 160 - entry.rank * 10 }))
        }
      }
    });
    await page.goto("/leaderboard", { waitUntil: "networkidle" });
    await expect(page.getByText("Camille").first()).toBeVisible();
    await expectLayout(page, "the leaderboard", { exemptions: EXEMPTIONS });
  });

  test("the public lobby with the players waiting and the tables in play", async ({ page }) => {
    await serveApi(page, { routes: { "/api/lobby/activity": { waiting: 1234, tables: 56 } } });
    await page.goto("/online/public", { waitUntil: "networkidle" });
    await expect(page.locator(".activity dd")).toHaveCount(2);
    await expectLayout(page, "the public lobby with its counts", { exemptions: EXEMPTIONS });
  });

  test("settings, signed in", async ({ page }) => {
    await serveApi(page, { account: signedIn });
    await page.goto("/settings", { waitUntil: "networkidle" });
    await expectLayout(page, "settings", { exemptions: EXEMPTIONS });
  });

  test("the Me tab with the sign-in panel, as a guest", async ({ page }) => {
    await serveApi(page);
    await page.goto("/settings", { waitUntil: "networkidle" });
    // Open the sign-in panel when the page offers it behind a button.
    const signIn = page.getByRole("button", { name: /^sign in/i }).first();
    if (await signIn.isVisible().catch(() => false)) await signIn.click();
    await expectLayout(page, "the Me tab with the sign-in panel", { exemptions: EXEMPTIONS });
  });

  test("the privacy policy", async ({ page }) => {
    await serveApi(page);
    await page.goto("/privacy", { waitUntil: "networkidle" });
    await expectLayout(page, "the privacy policy", { exemptions: EXEMPTIONS });
  });

  test("the tutorial: the course of lessons", async ({ page }) => {
    await serveApi(page);
    await page.goto("/tutorial", { waitUntil: "networkidle" });
    await expectLayout(page, "the tutorial", { exemptions: EXEMPTIONS });
  });

  test("the tutorial with the first lessons done", async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem("beelot.tutorial-lessons", JSON.stringify(["what-is-a-trick", "trump-and-jack"])));
    await serveApi(page);
    await page.goto("/tutorial", { waitUntil: "networkidle" });
    await expectLayout(page, "the tutorial with two lessons done", { exemptions: EXEMPTIONS });
  });
});

test.describe("the sheets", () => {
  test("the game library, and the setup of each variant with the bots' strength", async ({ page }) => {
    await serveApi(page);
    await page.goto("/games", { waitUntil: "networkidle" });
    await expectLayout(page, "the game library", { exemptions: EXEMPTIONS });
    for (const slug of ["classic", "contree", "bela", "klaverjas", "bazar-blot", "pilotta", "schieber"]) {
      await page.goto(`/games/${slug}`, { waitUntil: "networkidle" });
      await expectLayout(page, `the setup, ${slug}`, { exemptions: EXEMPTIONS });
    }
    // The collapsed rules: Klaverjas's rule sets (US-214), then Schieber's multipliers (US-220).
    await page.locator("details.more summary").click();
    await page.locator("label.pill", { has: page.locator('input[name="setup-multipliers"][value="off"]') }).click();
    await expectLayout(page, "the setup, Schieber without multipliers", { exemptions: EXEMPTIONS });
    await page.goto("/games/klaverjas", { waitUntil: "networkidle" });
    await page.locator("details.more summary").click();
    await page.locator("label.pill", { hasText: "Rotterdams" }).click();
    await expectLayout(page, "the setup, Klaverjas rules", { exemptions: EXEMPTIONS });
  });

  test("the setup sheet of a private table and of pass and play", async ({ page }) => {
    await serveApi(page);
    await page.goto("/online/private/new", { waitUntil: "networkidle" });
    await expectLayout(page, "the setup sheet, crew", { exemptions: EXEMPTIONS });
    await page.goto("/play/local", { waitUntil: "networkidle" });
    await expectLayout(page, "the setup sheet, pass and play", { exemptions: EXEMPTIONS });
  });

  test("the rules page, and the variants with the longest rules", async ({ page }) => {
    await serveApi(page);
    for (const path of ["/rules", "/rules?game=contree", "/rules?game=schieber"]) {
      await page.goto(path, { waitUntil: "networkidle" });
      await expect(page.locator("article.rules")).toBeVisible();
      await expectLayout(page, `the rules page at ${path}`, { exemptions: EXEMPTIONS });
    }
  });

  // US-251: the help of a table. Its link opens the tutorial in a new tab, so the table stays where it is, and a keyboard
  // reaches it.
  test("the help sheet opened from the table", async ({ page }) => {
    await openTable(page, fixture("classic_auction_round_2"), `/play/bot/bidding/${TABLE_ID}`);
    await page.getByRole("button", { name: "Menu" }).click();
    await page.getByRole("button", { name: "Help" }).click();
    const sheet = page.getByRole("dialog", { name: /rules reference/i });
    await expect(sheet).toBeVisible();
    const link = sheet.getByRole("link", { name: /3-minute tutorial/i });
    await expect(link).toHaveAttribute("target", "_blank");
    await expect(sheet.getByText(/your game goes on here/i)).toBeVisible();
    await link.scrollIntoViewIfNeeded();
    await expectLayout(page, "the help sheet of a table", { exemptions: EXEMPTIONS });
    await link.focus();
    await expect(link).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(sheet).toBeHidden();
    // The table is where it was: the auction is still there.
    await expect(page.locator("section.auction")).toBeVisible();
  });
});

// The home footer (#663): "Report a problem" is a link of the footer like the privacy policy, so it has the same height and sits on
// the same line. It is rendered by its own component, which must get the footer's link style too.
test.describe("the home footer", () => {
  for (const size of [
    { name: "a phone", width: 375, height: 667 },
    { name: "a wide screen", width: 1440, height: 900 }
  ]) {
    test(`its links are aligned on ${size.name}`, async ({ page }) => {
      await page.setViewportSize({ width: size.width, height: size.height });
      await serveApi(page, {
        routes: { "/api/version": { version: "9.43.0", releaseUrl: null, repositoryUrl: "https://github.com/mederel/beelot", browserTraces: false } }
      });
      await page.goto("/", { waitUntil: "networkidle" });
      const footer = page.locator("footer.footer");
      const privacy = footer.getByRole("link", { name: "Privacy policy" });
      const report = footer.getByRole("link", { name: "Report a problem" });
      await expect(report).toBeVisible();
      const [privacyBox, reportBox] = await Promise.all([privacy.boundingBox(), report.boundingBox()]);
      expect(privacyBox && reportBox, "both links are drawn").toBeTruthy();
      expect(reportBox?.height ?? 0, "the report link is a touch target").toBeGreaterThanOrEqual(44);
      expect(Math.abs((reportBox?.y ?? 0) - (privacyBox?.y ?? 0)), "the links sit on one line").toBeLessThan(1);
      // The text of each link is centred in its box, as the privacy policy's is (the report link's text was at the top).
      const offset = (link: typeof report) =>
        link.evaluate((el) => {
          const box = el.getBoundingClientRect();
          const range = document.createRange();
          range.selectNodeContents(el);
          const text = range.getBoundingClientRect();
          return (text.top + text.bottom) / 2 - (box.top + box.bottom) / 2;
        });
      expect(Math.abs(await offset(privacy)), "the privacy policy's text is centred").toBeLessThan(1);
      expect(Math.abs(await offset(report)), "the report link's text is centred").toBeLessThan(1);
      await expectLayout(page, `the home footer on ${size.name}`);
    });
  }
});

// The players online in the home hero (US-247): the line fits on the smallest common phone with a large number, in the
// language with the longest wording and in Arabic, and it says so when nobody is online.
test.describe("the players online in the home hero", () => {
  for (const [language, online, text] of [
    ["en", 1234567, "1,234,567 players online"],
    ["en", 0, "No players online"],
    ["fr", 1, "1 joueur en ligne"],
    ["ar", 1234567, null]
  ] as const) {
    test.describe(`in ${language} with ${online}`, () => {
      test.use({ language });
      test("is shown whole on a phone", async ({ page }) => {
        await page.setViewportSize({ width: 375, height: 667 });
        await serveApi(page, { routes: { "/api/lobby/activity": { waiting: 0, tables: 0, online } } });
        await page.goto("/", { waitUntil: "networkidle" });
        const line = page.getByTestId("players-online");
        if (text) await expect(line).toHaveText(text);
        else await expect(line).not.toBeEmpty();
        const box = await line.boundingBox();
        expect(box && box.x >= 0 && box.x + box.width <= 375, "the line is inside the viewport").toBeTruthy();
        await expectLayout(page, `the players online in ${language} with ${online}`);
      });
    });
  }

  test("is not there when the count is unavailable", async ({ page }) => {
    await serveApi(page);
    await page.goto("/", { waitUntil: "networkidle" });
    await expect(page.getByTestId("players-online")).toBeEmpty();
  });
});

// The fan of cards in the home hero (US-266): every card is inside the art that holds it (it clips sideways) and inside the
// viewport, the fan does not reach the text under it, and the page does not scroll sideways, on the sizes where the hero is
// tightest. Under the art the cards may hang a little into the gap: nothing clips them there.
test.describe("the home hero's fan of cards", () => {
  const sizes = [
    { name: "a 320 px phone", width: 320, height: 568 },
    { name: "a tablet", width: 768, height: 1024 },
    { name: "a phone on its side", width: 844, height: 390 }
  ];
  for (const language of ["en", "ar"] as const) {
    for (const textSize of ["normal", "extra-large"]) {
      test.describe(`in ${language} at the ${textSize} text size`, () => {
        test.use({ language });
        for (const size of sizes) {
          test(`is whole on ${size.name}`, async ({ page }) => {
            await page.addInitScript((value) => localStorage.setItem("beelot.text-size", value), textSize);
            await page.setViewportSize({ width: size.width, height: size.height });
            await serveApi(page);
            await page.goto("/", { waitUntil: "networkidle" });
            const cards = page.locator(".table-art .fan-card");
            await expect(cards).toHaveCount(5);
            const art = (await page.locator(".table-art").boundingBox())!;
            for (const card of await cards.all()) {
              const box = (await card.locator("[data-card]").boundingBox())!;
              expect(box.x, "the card's left edge").toBeGreaterThanOrEqual(Math.max(0, art.x) - 1);
              expect(box.x + box.width, "the card's right edge").toBeLessThanOrEqual(Math.min(size.width, art.x + art.width) + 1);
              expect(box.y, "the card's top edge").toBeGreaterThanOrEqual(art.y - 1);
              // The summary is under the table, or beside it on a phone on its side: the fan reaches neither.
              const text = (await page.getByTestId("usual").boundingBox())!;
              expect(box.y + box.height <= text.y || box.x + box.width <= text.x || box.x >= text.x + text.width, "the card is clear of the summary").toBeTruthy();
            }
            expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBeTruthy();
          });
        }
      });
    }
  }
});

// The key screens in Arabic, right to left (US-224): the same checks as above, with language-neutral selectors, plus the
// page's direction and language. The fixtures' `problems` fixture fails the test on any content security policy
// violation, so these passes also prove the Arabic font is served by the site itself.
test.describe("the key screens in Arabic", () => {
  test.use({ language: "ar" });

  test("the page is right to left and in Arabic", async ({ page }) => {
    await serveApi(page);
    await page.goto("/", { waitUntil: "networkidle" });
    await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
    await expect(page.locator("html")).toHaveAttribute("lang", "ar");
    await expectLayout(page, "the home in Arabic", { exemptions: EXEMPTIONS });
  });

  test("the setup sheet, the Classic auction, mid-trick and the round result in Arabic", async ({ page }) => {
    await serveApi(page);
    await page.goto("/play/bot", { waitUntil: "networkidle" });
    await expectLayout(page, "the setup sheet in Arabic", { exemptions: EXEMPTIONS });

    await openTable(page, fixture("classic_auction_round_2"), `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expect(page.locator(".hand")).toBeVisible();
    await expectLayout(page, "the Classic auction in Arabic", TABLE);

    const contree = fixture("contree_bidding");
    Object.assign(contree.bidding, { coincheAllowed: true, highestBidder: "Camille", highestBid: 110, highestBidSuit: "HEARTS" });
    await openTable(page, contree, `/play/bot/bidding/${TABLE_ID}`);
    await expect(page.locator("section.auction")).toBeVisible();
    await expectLayout(page, "the Contrée auction in Arabic", TABLE);

    await openTable(page, fixture("trick_under_review"), `/online/private/table/${TABLE_ID}`);
    await expect(page.locator(".hand")).toBeVisible();
    await expect(page.locator(".trick")).toBeVisible();
    await expectLayout(page, "mid-trick in Arabic", TABLE);

    await openTable(page, fixture("round_over_with_announcements"), `/play/bot/game/${TABLE_ID}`);
    await expect(page.locator("section.result")).toBeVisible();
    await expectLayout(page, "the round result in Arabic", TABLE);
  });

  test("the match end and the lobby in Arabic", async ({ page }) => {
    const table = fixture("round_over_with_announcements");
    table.match = {
      complete: true,
      eastWest: 1020,
      northSouth: 760,
      winner: "East–West",
      target: 1000,
      recap: {
        rounds: 6,
        biggestRound: { round: 3, team: "East–West", points: 182 },
        announcements: {
          northSouth: { tierce: 1, cinquante: 0, cent: 0, carre: 0 },
          eastWest: { tierce: 2, cinquante: 1, cent: 0, carre: 1 }
        }
      }
    };
    await openTable(page, table, `/play/bot/game/${TABLE_ID}`);
    await expect(page.getByRole("dialog").first()).toBeVisible();
    await expectLayout(page, "the match end in Arabic", TABLE);

    await openTable(page, fixture("lobby_waiting"), `/online/private/table/${TABLE_ID}`);
    await expect(page.locator("section.lobby")).toBeVisible();
    await expectLayout(page, "the lobby in Arabic", TABLE);
    await expectLobbySeatsVisible(page, "the lobby in Arabic");
  });

  test("the pages in Arabic: crew, statistics, leaderboard, Me, privacy, tutorial and rules", async ({ page }) => {
    await serveApi(page);
    await page.goto("/online/private", { waitUntil: "networkidle" });
    await expectLayout(page, "the crew tab in Arabic", { exemptions: EXEMPTIONS });

    await serveApi(page, { routes: { "/api/statistics": { status: 401, json: {} } } });
    await page.goto("/stats", { waitUntil: "networkidle" });
    await expectLayout(page, "the statistics as a guest in Arabic", { exemptions: EXEMPTIONS });

    const rows = Array.from({ length: 8 }, (_, index) => ({
      rank: index + 1,
      name: ["Ana", "Camille", "Luc", "Manon", "Ben", "Zoé", "Inès", "Hugo"][index],
      rating: 1800 - index * 40,
      matches: 40 - index
    }));
    await serveApi(page, {
      account: signedIn,
      routes: {
        "/api/leaderboard?variant=CLASSIC": { rows, mine: { rank: 4, name: "Manon", rating: 1680, matches: 37 }, minMatches: 10 }
      }
    });
    await page.goto("/leaderboard", { waitUntil: "networkidle" });
    await expectLayout(page, "the leaderboard in Arabic", { exemptions: EXEMPTIONS });

    await serveApi(page, { routes: { "/api/lobby/activity": { waiting: 1234, tables: 56 } } });
    await page.goto("/online/public", { waitUntil: "networkidle" });
    await expectLayout(page, "the public lobby with its counts in Arabic", { exemptions: EXEMPTIONS });

    await serveApi(page, { account: signedIn });
    await page.goto("/settings", { waitUntil: "networkidle" });
    await expectLayout(page, "the Me tab in Arabic", { exemptions: EXEMPTIONS });

    await serveApi(page);
    await page.goto("/privacy", { waitUntil: "networkidle" });
    await expectLayout(page, "the privacy policy in Arabic", { exemptions: EXEMPTIONS });

    await page.goto("/tutorial", { waitUntil: "networkidle" });
    await expectLayout(page, "the tutorial in Arabic", { exemptions: EXEMPTIONS });

    await page.goto("/rules", { waitUntil: "networkidle" });
    await expectLayout(page, "the rules page in Arabic", { exemptions: EXEMPTIONS });
  });
});

// The bee next to the name is the brand mark of the favicon and the README (US-267): the rail's on every tab of a wide
// screen, the home header's on a narrow one.
test("the name has the brand mark beside it, at the top left", async ({ page }) => {
  await serveApi(page);
  const width = page.viewportSize()?.width ?? 0;
  for (const { href } of tabs) {
    await page.goto(href, { waitUntil: "networkidle" });
    const names = page.locator(".logo:visible");
    if (width >= 1024 || href === "/") await expect(names, href).toHaveCount(1);
    else await expect(names, href).toHaveCount(0);
    if ((await names.count()) === 0) continue;
    const mark = names.locator("img");
    await expect(mark, href).toBeVisible();
    await expect(mark, href).toHaveAttribute("src", "/favicon.svg");
    expect(await mark.evaluate((img: HTMLImageElement) => img.complete && img.naturalWidth > 0), href).toBe(true);
    const box = await mark.boundingBox();
    expect(box?.width, href).toBeGreaterThan(20);
    expect(box?.x, href).toBeLessThan(width / 4);
    expect(box?.y, href).toBeLessThan(120);
  }
});
