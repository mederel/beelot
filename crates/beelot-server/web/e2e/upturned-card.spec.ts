// Classic Belote: the card to take lies face up in the middle of the table from the very start of the bidding, while the
// deal is still being played out, not only once the auction panel opens (issue #550).
import { expect, test } from "./fixtures";

test("the turned-up card is face up in the centre while the deal plays out", async ({ page }) => {
  // The deal is only played out with the effects on, and at the normal pace; the other tests turn both down.
  await page.addInitScript(() => {
    localStorage.setItem("beelot.effects", "full");
    localStorage.removeItem("beelot.pace");
  });
  await page.goto("/", { waitUntil: "networkidle" });
  await page.getByRole("button", { name: /play now/i }).click();
  await page.getByRole("button", { name: /deal the cards/i }).click();

  const upturned = page.locator(".centre .upturned-card");
  await expect(upturned).toBeVisible({ timeout: 5000 });
  // The auction panel has not come up yet: the card was there before the first call.
  expect(await page.locator("section.auction").isVisible(), "the auction panel is still closed").toBe(false);
});
