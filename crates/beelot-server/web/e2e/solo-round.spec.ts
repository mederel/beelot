// A solo round played by tapping, from the deal to the review, and the result panel's text over the felt.
import { expect, test } from "./fixtures";
import type { Page } from "@playwright/test";
import { writeFile } from "node:fs/promises";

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

// What each tap landed on, kept in the test's output folder when a round does not finish: a stall shows as the same card
// tapped again and again with nothing hit but the hand.
async function tapVisiblePart(page: Page, log: string[]): Promise<boolean> {
  await page.mouse.move(0, 0);
  const narrow = (page.viewportSize()?.width ?? 0) <= 480;
  const tap = await visibleLegalCards(page);
  if (narrow) expect(tap.hidden, "every legal card shows a part to tap").toEqual([]);
  if (!tap.first) return false;
  // The pointer rests on the first legal card, as a mouse does on a desktop: the card it rests on is raised.
  await page.mouse.move(tap.first.x, tap.first.y);
  if (narrow) expect((await visibleLegalCards(page)).hidden, "a resting pointer does not hide a legal card").toEqual([]);
  const hit = await page.evaluate(
    ([x, y]) => {
      const el = document.elementFromPoint(x, y);
      const card = el?.closest("button.hand-card");
      return {
        target: el?.className?.toString().slice(0, 60) ?? null,
        card: card?.getAttribute("aria-label") ?? null,
        cardClass: card?.className?.toString().slice(0, 140) ?? null,
        // The guards of the table as the page shows them: the hand is live, a card is being played, the cards that are legal.
        handClass: document.querySelector(".hand")?.className?.toString().slice(0, 120) ?? null,
        playing: document.querySelectorAll("button.hand-card.playing").length,
        legal: document.querySelectorAll("button.hand-card.legal").length,
        status: document.querySelector("[role=status]")?.textContent?.slice(0, 80) ?? null
      };
    },
    [tap.first.x, tap.first.y]
  );
  log.push(JSON.stringify({ t: Date.now(), x: Math.round(tap.first.x), y: Math.round(tap.first.y), hit }));
  await page.mouse.click(tap.first.x, tap.first.y);
  return true;
}

test("a solo round plays to its result and the review shows its analysis", async ({ page }) => {
  test.setTimeout(240_000);
  await page.goto("/", { waitUntil: "networkidle" });
  await page.getByRole("button", { name: /deal now/i }).click();

  // The cards of a hand overlap, each over the one before it: a player taps the strip of a card that shows.
  // Take the contract when it can be taken, pass otherwise, and play the first card that follows the rules.
  const result = page.locator("section.result");
  const log: string[] = [];
  // Temporary: the page's diagnostic lines (TAPDBG) and its errors, kept with the taps.
  const pageLog: string[] = [];
  page.on("console", (m) => {
    if (m.text().startsWith("TAPDBG")) pageLog.push(`${Date.now()} ${m.text()}`);
  });
  page.on("pageerror", (e) => pageLog.push(`${Date.now()} PAGEERROR ${e.message}`));
  // The pointer and click events that reach the document, with what they hit: a tap the page ignores shows here.
  await page.evaluate(() => {
    const events: string[] = [];
    (window as unknown as { __events: string[] }).__events = events;
    for (const type of ["pointerdown", "pointerup", "click", "pointercancel"]) {
      document.addEventListener(
        type,
        (e) => {
          const target = e.target as HTMLElement;
          events.push(
            JSON.stringify({
              type,
              t: Date.now(),
              target: target.tagName + "." + String(target.className).slice(0, 50),
              detail: (e as MouseEvent).detail,
              pointer: (e as PointerEvent).pointerType ?? null,
              x: Math.round((e as MouseEvent).clientX),
              y: Math.round((e as MouseEvent).clientY)
            })
          );
        },
        true
      );
    }
  });
  const deadline = Date.now() + 130_000;
  while (Date.now() < deadline && !(await result.count())) {
    await page.waitForTimeout(300);
    const take = page.locator(".auction button:not([disabled])", { hasText: /^(Take|Bid)/ }).first();
    const pass = page.locator(".auction button:not([disabled])", { hasText: /^Pass/ }).first();
    if (await tapVisiblePart(page, log)) continue;
    else if (await take.count()) await take.click({ timeout: 2000 }).catch(() => {});
    else if (await pass.count()) await pass.click({ timeout: 2000 }).catch(() => {});
  }
  if (!(await result.count())) {
    const events = await page.evaluate(() => (window as unknown as { __events: string[] }).__events.slice(-200));
    await writeFile(test.info().outputPath("taps.log"), [...log.slice(-200), "--- events", ...events, "--- page", ...pageLog.slice(-300)].join("\n"));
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
