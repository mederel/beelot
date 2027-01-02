// A legal card lifts when the pointer rests on it (fine pointers). Its button keeps its place, so a click low on the card,
// where the pointer is after the hover, still lands on the card and plays it.
import { expect, test } from "./fixtures";

test("a click low on a legal card still plays it after the card lifts under the pointer", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("/", { waitUntil: "networkidle" });
  const fine = await page.evaluate(() => matchMedia("(hover: hover) and (pointer: fine)").matches);
  test.skip(!fine, "the pointer rests on a card only with a fine pointer");
  await page.getByRole("button", { name: /deal now/i }).click();

  const legal = page.locator("button.hand-card.legal").first();
  const take = page.locator(".auction button:not([disabled])", { hasText: /^(Take|Bid)/ }).first();
  const pass = page.locator(".auction button:not([disabled])", { hasText: /^Pass/ }).first();
  const deadline = Date.now() + 90_000;
  while (Date.now() < deadline && !(await legal.count())) {
    if (await take.count()) await take.click({ timeout: 2000 }).catch(() => {});
    else if (await pass.count()) await pass.click({ timeout: 2000 }).catch(() => {});
    await page.waitForTimeout(200);
  }
  await expect(legal).toBeVisible();

  const box = (await legal.boundingBox())!;
  const label = await legal.getAttribute("aria-label");
  const x = box.x + box.width * 0.5;
  // Low on the card, where a pointer often rests: each point is tried on its own, so that the card has lifted back first.
  for (const fraction of [0.7, 0.8, 0.9, 0.95]) {
    const y = box.y + box.height * fraction;
    await page.mouse.move(0, 0);
    await page.mouse.move(x, y);
    // The card lifts under the pointer: the point still belongs to this card.
    const under = await page.evaluate(([px, py]) => document.elementFromPoint(px, py)?.closest("button.hand-card")?.getAttribute("aria-label") ?? null, [x, y]);
    expect(under, `the pointer at ${fraction} of the card`).toBe(label);
  }
  const y = box.y + box.height * 0.85;
  await page.mouse.move(x, y);
  await page.mouse.click(x, y);
  await expect(page.locator("button.hand-card.playing")).toHaveCount(1);
});
