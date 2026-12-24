// The Daily hub (US-274), driven with the API answered from the page's side (mock.ts): a guest reads the boards, a signed-in
// player sees the result and the rank, the deal starts from the hub, a lost connection says so, and the hub has no layout
// fault on any device of the matrix.
import { expect, test } from "./fixtures";
import { expectLayout } from "./layout";
import { LARGEST_SCORE, LONG_NAMES } from "./extremes";
import { fixture, serveApi, TABLE_ID } from "./mock";

const TODAY = { day: "2026-12-22", variant: "CLASSIC", today: true, rows: [{ rank: 1, name: "Ada", score: 88 }], mine: null };
const YESTERDAY = { day: "2026-12-21", variant: "BELA", today: false, rows: [{ rank: 1, name: "Grace", score: 91 }], mine: null };

test("a guest reads the boards, sees the deal, and learns that guests are not ranked", async ({ page }) => {
  await serveApi(page, { routes: { "/api/daily?day=today": TODAY, "/api/daily?day=yesterday": YESTERDAY } });
  await page.goto("/daily", { waitUntil: "networkidle" });
  await expect(page.getByRole("button", { name: "Play today's deal" })).toBeVisible();
  await expect(page.getByText("Guests can play it but are not ranked.").first()).toBeVisible();
  await expect(page.getByRole("cell", { name: "Ada" })).toBeVisible();
  await page.getByRole("radio", { name: "Yesterday" }).check();
  await expect(page.getByRole("cell", { name: "Grace" })).toBeVisible();
  await expectLayout(page, "the Daily hub");
});

test("a signed-in player who has finished sees the score and the rank", async ({ page }) => {
  const mine = { ...TODAY, mine: { score: 42, rank: 2 } };
  await serveApi(page, { account: { signedIn: true, name: "Ana" }, routes: { "/api/daily?day=today": mine, "/api/daily?day=yesterday": YESTERDAY } });
  await page.goto("/daily", { waitUntil: "networkidle" });
  await expect(page.getByText("Your score: 42")).toBeVisible();
  await expect(page.getByText("Your rank: 2 (42)")).toBeVisible();
  await expect(page.getByRole("button", { name: "Play today's deal" })).toHaveCount(0);
  await expectLayout(page, "the Daily hub, finished");
});

test("a signed-in player who has not played starts the deal from the hub", async ({ page }) => {
  await serveApi(page, { account: { signedIn: true, name: "Ana" }, routes: { "/api/daily?day=today": TODAY, "/api/daily?day=yesterday": YESTERDAY } });
  // Registered after serveApi, so it answers first: the POST that opens today's table.
  await page.route(
    (url) => url.pathname === "/api/daily",
    (route) =>
      route.request().method() === "POST"
        ? route.fulfill({ status: 201, json: { tableId: "01234567-89ab-cdef-0123-456789abcdef", playerToken: "t", day: TODAY.day, variant: "CLASSIC" } })
        : route.fallback()
  );
  await page.goto("/daily", { waitUntil: "networkidle" });
  await page.getByRole("button", { name: "Play today's deal" }).click();
  await expect(page).toHaveURL(/\/play\/bot\/bidding\/01234567-89ab-cdef-0123-456789abcdef/);
});

test("a lost connection says so, and the hub offers Retry", async ({ page }) => {
  await page.route(
    (url) => url.pathname === "/api/daily",
    (route) => route.abort("internetdisconnected")
  );
  await page.goto("/daily", { waitUntil: "domcontentloaded" });
  // The wrapper retries a lost connection for a while before it gives up.
  await expect(page.getByText("You are offline. The deal and the boards need a connection.")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("button", { name: "Retry" }).first()).toBeVisible();
});

test("a failed load shows the error with its Retry button clear of the text", async ({ page }) => {
  await page.route(
    (url) => url.pathname === "/api/daily",
    (route) => route.fulfill({ status: 500, json: { code: "internal", message: "Something went wrong. Please try again." } })
  );
  await page.goto("/daily", { waitUntil: "networkidle" });
  const message = page.getByRole("alert").filter({ hasText: "Something went wrong. Please try again." }).first();
  const retry = page.getByRole("button", { name: "Retry" }).first();
  await expect(message).toBeVisible();
  await expect(retry).toBeVisible();
  const text = await message.boundingBox();
  const button = await retry.boundingBox();
  // The button sits below the text with a visible gap, not touching it.
  expect(text && button && button.y - (text.y + text.height)).toBeGreaterThanOrEqual(8);
  await expectLayout(page, "the Daily hub after a failed load");
});

test("a refused request shows the server's message, not the generic text", async ({ page }) => {
  // The server answers 404 when the deal is not configured (BEELOT_DAILY_DEAL_SECRET); the page says what was refused.
  await page.route(
    (url) => url.pathname === "/api/daily",
    (route) => route.fulfill({ status: 404, json: { error: "not-found", message: "Not found.", code: "not-found", params: {} } })
  );
  await page.goto("/daily", { waitUntil: "networkidle" });
  const message = page.getByRole("alert").first();
  await expect(message).toBeVisible();
  await expect(message).not.toHaveText("Something went wrong. Please try again.");
  await expectLayout(page, "the Daily hub after a refused request");
});

test("the hub in Arabic, with the largest text, the longest names and the largest score, has no layout fault", async ({ page, context }) => {
  await context.addInitScript(() => {
    localStorage.setItem("beelot.language", "ar");
    localStorage.setItem("beelot.text-size", "extra-large");
  });
  const rows = LONG_NAMES.map((name, index) => ({ rank: index + 1, name, score: LARGEST_SCORE - index }));
  await serveApi(page, {
    account: { signedIn: true, name: LONG_NAMES[0] },
    routes: { "/api/daily?day=today": { ...TODAY, rows, mine: { score: LARGEST_SCORE, rank: 1 } }, "/api/daily?day=yesterday": { ...YESTERDAY, rows } }
  });
  await page.goto("/daily", { waitUntil: "networkidle" });
  await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
  await expectLayout(page, "the Daily hub in Arabic, largest text");
});

test("a finished daily deal offers the daily page at a phone size, not a next deal", async ({ page }) => {
  // The round of a daily deal is its only one (US-150): the panel must not offer a next deal, which the server refuses.
  const table = fixture("round_over_with_announcements");
  table.table.daily = true;
  await serveApi(page, { table });
  await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
  await expect(page.getByRole("button", { name: "Daily deal" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Deal next round" })).toHaveCount(0);
  await page.screenshot({ path: process.env.DAILY_END_SHOT ?? "daily-end.png", scale: "device" });
  await expectLayout(page, "the end of a daily deal");
});
