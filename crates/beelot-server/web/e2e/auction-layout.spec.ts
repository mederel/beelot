// The bidding player's hand stays on screen while the auction panel is open: the panel's choices shrink with the screen, so a
// Contrée call with a coinche still leaves the cards to play in view on a phone.
import { expect, test } from "./fixtures";
import { expectLayout } from "./layout";
import { TABLE } from "./table-layout";

test("the hand stays on screen while the auction panel is open", async ({ page }) => {
  test.setTimeout(300_000);
  await page.goto("/", { waitUntil: "networkidle" });
  await page.getByRole("button", { name: /play now/i }).click();
  await page.locator("label.variant", { hasText: "Contrée" }).click();
  await page.getByRole("button", { name: /deal the cards/i }).click();

  const auction = page.locator("section.auction");
  let deadline = Date.now() + 240_000;
  let checked = 0;
  while (Date.now() < deadline && checked < 2) {
    if (await auction.isVisible().catch(() => false)) {
      // The panel flies in and out: measure it once it has settled, and only while it is still open.
      await page.waitForTimeout(500);
      if (await auction.isVisible().catch(() => false)) {
        // The hand is drawn, inside the screen and not under the panel (the helper's clipped and overlap invariants).
        await expect(page.locator(".hand")).toBeVisible();
        await expectLayout(page, "the auction panel over the table", TABLE);
        checked++;
        // A second call comes within seconds when the auction goes round again; when the first call ended it, none comes,
        // and waiting out the whole deadline cost four minutes a size.
        deadline = Math.min(deadline, Date.now() + 20_000);
        // Pass when the player may, so that the auction moves on to the next call.
        await page
          .locator(".auction button:not([disabled])", { hasText: /^Pass/ })
          .first()
          .click({ timeout: 2000 })
          .catch(() => {});
      }
    }
    await page.waitForTimeout(300);
  }
  expect(checked, "the player's auction was shown").toBeGreaterThan(0);
});

// A bidding lesson (US-244): the coach sits above the auction panel, a wrong call explains itself, and the coached call
// ends in the round the bots played, with the hand and the coach still inside the screen.
test("a bidding lesson shows its coach over the auction, then what the bots made of the call", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("/tutorial", { waitUntil: "networkidle" });
  await page.locator("li", { hasText: "How high to bid" }).getByRole("button").click();

  await expect(page.locator("section.auction")).toBeVisible({ timeout: 30_000 });
  // The panel flies in: measure it once it has settled.
  await page.waitForTimeout(600);
  await expect(page.locator(".hand")).toBeVisible();
  await expect(page.locator("section.coach")).toContainText(/Lesson 4 of 6/);
  await expectLayout(page, "a bidding lesson: the coach over the auction panel", TABLE);

  // Another call is explained, not made.
  await page.locator(".auction button:not([disabled])", { hasText: /^Pass/ }).first().click();
  await expect(page.locator("section.coach .why-not")).toContainText(/not pass/i);
  await expectLayout(page, "a bidding lesson: a wrong call explained", TABLE);

  // The coached call is the one that glows; making it plays the round.
  await page.locator(".auction button.hinted:not([disabled])").first().click();
  await expect(page.getByText("Lesson complete!")).toBeVisible({ timeout: 60_000 });
  await expect(page.locator("section.coach")).toContainText(/Played by the bots/);
  await expectLayout(page, "a bidding lesson: done", TABLE);
});
