// What the layout checks (layout.ts) accept on a table, each exemption with its reason (US-201), shared by the tests that look at
// a table: the key screens and the live auction.
import { expect, type Page } from "@playwright/test";
import type { Exemption } from "./layout";

// The exemptions the table needs, each with its reason (US-201). The table fills the screen and does not scroll: nothing of it
// may lie below the fold.
export const TABLE_EXEMPTIONS: Exemption[] = [
  {
    selector: "section.auction button",
    invariant: "touch",
    reason:
      "the auction panel's choices shrink with the screen so that the player's hand stays in view (auction-layout, #253): they are 38 to 43 px tall, at least 120 px wide and 0.4 rem apart"
  }
];
export const TABLE = { pageScrolls: false, exemptions: TABLE_EXEMPTIONS };

/**
 * The cards on the trick are drawn over by nothing but themselves (#666): a seat over the card of the player who sits across the
 * felt hid the top of his card and its points. Sampled on a 3 × 3 grid over each card's box, which holds its middle half.
 */
export async function expectPlayedCardsVisible(page: Page, step: string): Promise<void> {
  const covered = await page.evaluate(() => {
    const found: string[] = [];
    for (const card of Array.from(document.querySelectorAll<HTMLElement>(".trick .slot .card"))) {
      const box = card.getBoundingClientRect();
      if (box.width === 0 || box.height === 0) continue;
      const by = new Set<string>();
      for (let i = 1; i <= 3; i++) {
        for (let j = 1; j <= 3; j++) {
          const hit = document.elementFromPoint(box.left + (box.width * i) / 4, box.top + (box.height * j) / 4);
          if (hit && !card.contains(hit)) by.add(hit.closest("[class]")?.getAttribute("class") ?? hit.tagName);
        }
      }
      if (by.size) found.push(`${card.querySelector("[data-card]")?.getAttribute("data-card") ?? "a card"} is covered by ${[...by].join(", ")}`);
    }
    return found;
  });
  expect(covered, `${step}: the played cards must be visible`).toEqual([]);
}

/**
 * The lobby is the table (US-270): every seat of the felt is inside the screen, none lies under the lobby's sheet, and no two seats
 * overlap each other. Measured on the seats' boxes.
 */
export async function expectLobbySeatsVisible(page: Page, step: string): Promise<void> {
  const faults = await page.evaluate(() => {
    const boxes = Array.from(document.querySelectorAll<HTMLElement>(".felt .lobby-slot")).map((slot) => {
      const rect = slot.getBoundingClientRect();
      return {
        name: `seat ${slot.querySelector(".seat")?.getAttribute("data-position")} (${Math.round(rect.left)},${Math.round(rect.top)} ${Math.round(rect.width)}×${Math.round(rect.height)})`,
        rect
      };
    });
    const sheet = document.querySelector("section.lobby")?.getBoundingClientRect();
    const found: string[] = [];
    if (boxes.length === 0) found.push("no seat on the felt");
    for (const { name, rect } of boxes) {
      if (rect.left < 0 || rect.top < 0 || rect.right > innerWidth || rect.bottom > innerHeight) found.push(`${name} is outside the screen`);
      if (sheet && rect.bottom > sheet.top + 1 && rect.top < sheet.bottom && rect.right > sheet.left && rect.left < sheet.right) found.push(`${name} lies under the lobby's sheet`);
    }
    for (let i = 0; i < boxes.length; i++) {
      for (let j = i + 1; j < boxes.length; j++) {
        const a = boxes[i].rect;
        const b = boxes[j].rect;
        if (a.left < b.right - 1 && b.left < a.right - 1 && a.top < b.bottom - 1 && b.top < a.bottom - 1) found.push(`${boxes[i].name} overlaps ${boxes[j].name}`);
      }
    }
    return found;
  });
  expect(faults, `${step}: the lobby's seats`).toEqual([]);
}
