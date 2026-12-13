// The bidding player's hand stays on screen while the auction panel is open: the panel's choices shrink with the screen, so a
// Contrée call with a coinche still leaves the cards to play in view on a phone.
import type { Page } from "@playwright/test";
import { expect, test } from "./fixtures";
import { expectLayout } from "./layout";
import { TABLE } from "./table-layout";

test("the hand stays on screen while the auction panel is open", async ({ page }) => {
  test.setTimeout(300_000);
  // The deal decides whether the player is asked to bid: a coinche called before their turn ends the auction without it, and the
  // test never plays a card, so no second auction would come. Such a deal is dealt again instead of waited out (4 minutes a size).
  let checked = 0;
  for (let deal = 1; deal <= 8 && checked === 0; deal++) {
    await page.goto("/", { waitUntil: "networkidle" });
    await page.getByRole("button", { name: /play now/i }).click();
    await page.locator("label.variant", { hasText: "Contrée" }).click();
    await page.getByRole("button", { name: /deal the cards/i }).click();
    checked = await measureAuction(page);
  }
  expect(checked, "the player's auction was shown").toBeGreaterThan(0);
});

/** Measures the auction panel over the table while the player bids, up to twice; 0 when the auction ends without the player. */
async function measureAuction(page: Page): Promise<number> {
  const auction = page.locator("section.auction");
  const over = page.getByText("The auction is over");
  let deadline = Date.now() + 60_000;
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
        // A second call comes within seconds when the auction goes round again; when the first call ended it, none comes.
        deadline = Math.min(deadline, Date.now() + 20_000);
        // Pass when the player may, so that the auction moves on to the next call.
        await page
          .locator(".auction button:not([disabled])", { hasText: /^Pass/ })
          .first()
          .click({ timeout: 2000 })
          .catch(() => {});
      }
    } else if (checked === 0 && (await over.isVisible().catch(() => false))) {
      return 0;
    }
    await page.waitForTimeout(300);
  }
  return checked;
}
