// Classic Belote: the card to take is turned face up in the middle of the table only once the first packets are dealt,
// as at a real table where it is drawn after them (issues #550 and #587). It is there before the auction panel opens.
import { expect, test } from "./fixtures";

test("the turned-up card is laid in the centre after the first deal, not before", async ({ page }) => {
  // The deal is only played out with the effects on, and at the normal pace; the other tests turn both down.
  await page.addInitScript(() => {
    localStorage.setItem("beelot.effects", "full");
    localStorage.removeItem("beelot.pace");
  });
  await page.goto("/", { waitUntil: "networkidle" });
  await page.getByRole("button", { name: /play now/i }).click();
  await page.getByRole("button", { name: /deal the cards/i }).click();

  const upturned = page.locator(".centre .upturned-card");
  // The first packets are still being dealt: the card is not on the table yet.
  await expect(page.locator(".hand.dealing")).toBeVisible({ timeout: 5000 });
  await expect(upturned).toHaveCount(0);
  // Then it is turned up, with the auction panel still closed.
  await expect(upturned).toBeVisible({ timeout: 8000 });
  expect(await page.locator("section.auction").isVisible(), "the auction panel is still closed").toBe(false);
});
