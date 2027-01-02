// A solo round played by tapping, from the deal to the review, and the result panel's text over the felt.
import { expect, test } from "./fixtures";
import type { Page } from "@playwright/test";

// Cards of a hand overlap, and a card can be covered by its neighbour: at a phone's width a legal card can have no part that
// shows at all. A player taps a part that shows, so the test taps the first point of the first legal card that the page
// reports as that card, and passes over the legal cards that are covered.
async function tapVisiblePart(page: Page): Promise<boolean> {
  const tap = await page.evaluate(() => {
    const cards = [...document.querySelectorAll("button.hand-card.legal")];
    for (const card of cards) {
      const box = card.getBoundingClientRect();
      const y = box.y + box.height * 0.5;
      for (let x = box.x; x <= box.x + box.width; x += 2) {
        if (document.elementFromPoint(x, y)?.closest("button.hand-card.legal") === card) return { x, y };
      }
    }
    return null;
  });
  if (!tap) return false;
  await page.mouse.click(tap.x, tap.y);
  return true;
}

test("a solo round plays to its result and the review shows its analysis", async ({ page }) => {
  test.setTimeout(240_000);
  await page.goto("/", { waitUntil: "networkidle" });
  await page.getByRole("button", { name: /deal now/i }).click();

  // The cards of a hand overlap, each over the one before it: a player taps the strip of a card that shows.
  // Take the contract when it can be taken, pass otherwise, and play the first card that follows the rules.
  const result = page.locator("section.result");
  const deadline = Date.now() + 130_000;
  while (Date.now() < deadline && !(await result.count())) {
    await page.waitForTimeout(300);
    const take = page.locator(".auction button:not([disabled])", { hasText: /^(Take|Bid)/ }).first();
    const pass = page.locator(".auction button:not([disabled])", { hasText: /^Pass/ }).first();
    if (await tapVisiblePart(page)) continue;
    else if (await take.count()) await take.click({ timeout: 2000 }).catch(() => {});
    else if (await pass.count()) await pass.click({ timeout: 2000 }).catch(() => {});
  }
  await expect(result).toBeVisible();
  await expect(result.getByRole("button", { name: /review round/i })).toBeVisible();

  // Nothing of the table is drawn over the panel, and the panel itself is opaque.
  await expect.poll(() => result.evaluate((panel) => getComputedStyle(panel).opacity)).toBe("1");
  const box = (await result.boundingBox())!;
  const top = await page.evaluate(({ x, y }) => document.elementFromPoint(x, y)?.closest("section.result") !== null, {
    x: box.x + box.width / 2,
    y: box.y + box.height / 2
  });
  expect(top, "the result panel is on top").toBe(true);
  const background = await result.evaluate((panel) => getComputedStyle(panel).backgroundImage);
  expect(background, "the panel's colours have no transparency").not.toMatch(/rgba\(/);

  await result.getByRole("button", { name: /review round/i }).click();
  await expect(page.getByText(/Costly cards: \d+|No costly card/i).first()).toBeVisible({ timeout: 15_000 });
});
