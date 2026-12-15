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
  },
  {
    selector: ".icon-button.hint, button[data-slate], a.account",
    invariant: "overlap",
    below: 600,
    reason:
      "KNOWN FAULT, needs a design decision: US-200 fixes the account button at the top right of the table, where the header's hint button is, and a phone in portrait has no room for both; the hint is also in the table menu, as is Coiffeur's slate (US-221), whose deal button the guest's pill covers in Armenian on a 320 px phone. Remove this exemption when the header leaves room for the account button"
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
