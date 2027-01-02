// A solo round played by tapping, from the deal to the review, and the result panel's text over the felt.
import { expect, test } from "./fixtures";
import type { Page } from "@playwright/test";

// Cards of a hand overlap: a player taps the part of a card that shows. On a phone's width every legal card must show a part
// that can be tapped, whether the pointer rests on a card or not: a raised card must not hide the legal card beside it.
type Visible = { first: { x: number; y: number } | null; hidden: string[] };

async function visibleLegalCards(page: Page): Promise<Visible> {
  return page.evaluate(() => {
    const cards = [...document.querySelectorAll("button.hand-card.legal")];
    const hidden: string[] = [];
    let first: { x: number; y: number } | null = null;
    for (const card of cards) {
      const box = card.getBoundingClientRect();
      const y = box.y + box.height * 0.5;
      let shown = false;
      for (let x = box.x; x <= box.x + box.width; x += 2) {
        if (document.elementFromPoint(x, y)?.closest("button.hand-card.legal") === card) {
          shown = true;
          first ??= { x, y };
          break;
        }
      }
      if (!shown) hidden.push(card.getAttribute("aria-label") ?? "a card");
    }
    return { first, hidden };
  });
}

async function tapVisiblePart(page: Page): Promise<boolean> {
  await page.mouse.move(0, 0);
  const narrow = (page.viewportSize()?.width ?? 0) <= 480;
  const tap = await visibleLegalCards(page);
  if (narrow) expect(tap.hidden, "every legal card shows a part to tap").toEqual([]);
  if (!tap.first) return false;
  // The pointer rests on the first legal card, as a mouse does on a desktop: the card it rests on is raised.
  await page.mouse.move(tap.first.x, tap.first.y);
  if (narrow) expect((await visibleLegalCards(page)).hidden, "a resting pointer does not hide a legal card").toEqual([]);
  await page.mouse.click(tap.first.x, tap.first.y);
  return true;
}

test("a solo round plays to its result and the review shows its analysis", async ({ page }) => {
  // WebKit is slower per action than Chromium: in CI it had played 4 of a round's 8 tricks when the 130 s loop below ended.
  test.setTimeout(420_000);
  await page.goto("/", { waitUntil: "networkidle" });
  await page.getByRole("button", { name: /deal now/i }).click();

  // The cards of a hand overlap, each over the one before it: a player taps the strip of a card that shows.
  // Take the contract when it can be taken, pass otherwise, and play the first card that follows the rules.
  const result = page.locator("section.result");
  const deadline = Date.now() + 330_000;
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
