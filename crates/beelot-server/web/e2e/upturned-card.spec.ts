// Classic Belote: the card to take is turned face up in the middle of the table only once the first packets are dealt,
// as at a real table where it is drawn after them (issues #550 and #587). It is there before the auction panel opens.
import { expect, test } from "./fixtures";

test("the turned-up card is laid in the centre after the first deal, not before", async ({ page }) => {
  // The deal is only played out with the effects on, and at the normal pace; the other tests turn both down.
  await page.addInitScript(() => {
    localStorage.setItem("beelot.effects", "full");
    localStorage.removeItem("beelot.pace");
    // When each first shows, noted by the page itself: reading the auction panel after the card was seen is a race a slow runner
    // loses (the panel opens a moment after the card), and what matters is the order, not what a later read finds.
    const seen: Record<string, number> = {};
    (window as unknown as { seen: Record<string, number> }).seen = seen;
    const note = () => {
      if (!("card" in seen) && document.querySelector(".centre .upturned-card")) seen.card = performance.now();
      if (!("auction" in seen) && document.querySelector("section.auction")) seen.auction = performance.now();
    };
    new MutationObserver(note).observe(document, { childList: true, subtree: true });
  });
  await page.goto("/", { waitUntil: "networkidle" });
  await page.getByRole("button", { name: /play now/i }).click();
  await page.getByRole("button", { name: /deal the cards/i }).click();

  const upturned = page.locator(".centre .upturned-card");
  // The first packets are still being dealt: the card is not on the table yet.
  await expect(page.locator(".hand.dealing")).toBeVisible({ timeout: 5000 });
  await expect(upturned).toHaveCount(0);
  // Then it is turned up, before the auction panel opens.
  await expect(upturned).toBeVisible({ timeout: 8000 });
  const seen = await page.evaluate(() => (window as unknown as { seen: Record<string, number> }).seen);
  expect(seen.card, "the card was noted when it first showed").toBeDefined();
  expect(seen.auction ?? Number.POSITIVE_INFINITY, "the auction panel opens after the card is turned up").toBeGreaterThan(seen.card);
});
