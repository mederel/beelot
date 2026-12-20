// US-268: the first game, from the home page to a card the rules let the player play, and what a deal does when it goes wrong.
import { expect, test } from "./fixtures";

const GAMES = { en: "CLASSIC", fr: "CLASSIC", de: "SCHIEBER", it: "SCHIEBER", nl: "KLAVERJAS", hr: "BELA", bg: "BULGARIAN", hy: "BAZAR_BLOT", el: "PILOTTA", ar: "CLASSIC" };
const deal = ".usual .btn.primary";

for (const [language, variant] of Object.entries(GAMES)) {
  test.describe(`a first visit in ${language}`, () => {
    test.use({ language });

    test("deals its own game and reaches a playable card without any setup", async ({ page }) => {
      await page.goto("/");
      const request = page.waitForRequest((asked) => asked.url().endsWith("/api/tables") && asked.method() === "POST");
      await page.locator(deal).click();
      expect((await request).postDataJSON().variant).toBe(variant);
      await expect(page).toHaveURL(/\/play\/bot\/bidding\//);
      // Whatever the auction of this game asks, the first choice it offers leads on to the cards.
      const card = page.locator("button.hand-card.legal").first();
      const call = page.locator("section.auction button:not([disabled])").first();
      await expect(async () => {
        if (await call.isVisible()) await call.click({ timeout: 1000 }).catch(() => {});
        await expect(card).toBeVisible({ timeout: 1000 });
      }).toPass({ timeout: 45_000 });
    });
  });
}

test("a double tap sends one request", async ({ page }) => {
  let requests = 0;
  await page.route("**/api/tables", async (route) => {
    requests++;
    await new Promise((resolve) => setTimeout(resolve, 500));
    await route.continue();
  });
  await page.goto("/");
  await page.locator(deal).dblclick();
  await expect(page).toHaveURL(/\/play\/bot\/bidding\//);
  expect(requests).toBe(1);
});

test("a failed deal keeps the screen, sends nothing by itself and Retry deals", async ({ page }) => {
  let requests = 0;
  await page.route("**/api/tables", async (route) => (++requests === 1 ? route.fulfill({ status: 500, json: {} }) : route.continue()));
  await page.goto("/");
  await page.locator(deal).click();
  await expect(page.getByTestId("deal-failed")).toBeVisible();
  await expect(page.locator(".btn.primary")).toHaveCount(1);
  await page.waitForTimeout(2000);
  expect(requests).toBe(1);
  await page.getByTestId("retry-deal").click();
  await expect(page).toHaveURL(/\/play\/bot\/bidding\//);
  expect(requests).toBe(2);
});

test("a reload during the deal sends nothing again", async ({ page }) => {
  let requests = 0;
  await page.route("**/api/tables", () => void requests++);
  await page.goto("/");
  await page.locator(deal).click();
  await expect(page.locator(deal)).toHaveAttribute("aria-busy", "true");
  await page.reload({ waitUntil: "networkidle" });
  await expect(page.locator(deal)).toBeEnabled();
  expect(requests).toBe(1);
});

test("a custom game goes through the library and the setup, and becomes the usual one", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("link", { name: "Choose game" }).click();
  await page.getByRole("searchbox").fill("croatia");
  await page.locator(".tile", { hasText: "Bela" }).locator("label").click();
  await page.getByRole("button", { name: "Continue" }).click();
  await page.getByRole("button", { name: "Deal the cards" }).click();
  await expect(page).toHaveURL(/\/play\/bot\/bidding\//);
  await page.goto("/");
  await expect(page.getByTestId("usual")).toContainText("Bela");
  await expect(page.getByTestId("usual-reason")).toHaveCount(0);
});

test("Deal now is on the first screen, clear of the navigation", async ({ page }) => {
  await page.goto("/", { waitUntil: "networkidle" });
  const button = (await page.locator(deal).boundingBox())!;
  const nav = (await page.locator("nav.nav .tabs").boundingBox())!;
  const height = page.viewportSize()!.height;
  expect(button.y + button.height).toBeLessThanOrEqual(height);
  // The rail of a wide screen is beside the page, the dock of a narrow one under it.
  if (page.viewportSize()!.width < 1024) expect(button.y + button.height).toBeLessThanOrEqual(nav.y);
});
