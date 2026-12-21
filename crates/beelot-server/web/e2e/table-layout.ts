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

/**
 * The auction is a sheet over the table that keeps the hand in view (US-270): the sheet ends above the hand's cards, the current high
 * bid is marked in its history (`aria-current`), and a choice that is shut is struck through and points to the line that says why.
 */
export async function expectAuctionSheet(page: Page, step: string, expected: { highBid: boolean; shut: boolean } = { highBid: false, shut: false }): Promise<void> {
  const state = await page.evaluate(() => {
    const sheet = document.querySelector("section.auction")?.getBoundingClientRect();
    const cards = Array.from(document.querySelectorAll<HTMLElement>(".hand .hand-card")).map((card) => card.getBoundingClientRect());
    const top = cards.length ? Math.min(...cards.map((box) => box.top)) : null;
    const high = document.querySelectorAll('section.auction .history [aria-current="true"]');
    const shut = Array.from(document.querySelectorAll<HTMLInputElement>("section.auction input:disabled"));
    return {
      sheetBottom: sheet?.bottom ?? null,
      handTop: top,
      highBids: high.length,
      shut: shut.length,
      struck: shut.filter(
        (input) =>
          getComputedStyle(input.parentElement!).textDecorationLine.includes("line-through") ||
          getComputedStyle(input.parentElement!, "::after").content !== "none" ||
          getComputedStyle(input.parentElement!, "::after").content !== "none"
      ).length,
      described: shut.filter((input) => input.getAttribute("aria-describedby") === "auction-reason").length
    };
  });
  expect(state.sheetBottom, `${step}: the sheet is shown`).not.toBeNull();
  expect(state.handTop, `${step}: the hand is shown`).not.toBeNull();
  expect(state.sheetBottom!, `${step}: the sheet ends above the hand's cards`).toBeLessThanOrEqual(state.handTop! + 1);
  expect(state.highBids, `${step}: at most one call holds the contract`).toBeLessThanOrEqual(1);
  if (expected.highBid) expect(state.highBids, `${step}: the call that holds the contract is marked`).toBe(1);
  if (expected.shut) expect(state.shut, `${step}: some choice is shut`).toBeGreaterThan(0);
  expect(state.struck, `${step}: every shut choice is struck through`).toBe(state.shut);
  expect(state.described, `${step}: every shut choice points to its reason`).toBe(state.shut);
}

/**
 * On the player's turn the cards that can be played rise and carry a "Play" tag, in words (US-270); the others are dimmed. Every tag is
 * inside the screen and no card without the class carries one.
 */
export async function expectLegalCards(page: Page, step: string): Promise<void> {
  const state = await page.evaluate(() => {
    const cards = Array.from(document.querySelectorAll<HTMLElement>(".hand .hand-card"));
    const legal = cards.filter((card) => card.classList.contains("legal"));
    const tags = legal.map((card) => card.querySelector<HTMLElement>(".tag"));
    return {
      legal: legal.length,
      tagged: tags.filter((tag) => tag !== null && tag.textContent?.trim() === "Play").length,
      strayTags: cards.filter((card) => !card.classList.contains("legal") && card.querySelector(".tag")).length,
      tagsInside: tags.every((tag) => {
        const box = tag?.getBoundingClientRect();
        return Boolean(box) && box!.left >= 0 && box!.right <= innerWidth && box!.top >= 0;
      }),
      dimmed: cards.filter((card) => !card.classList.contains("legal")).every((card) => getComputedStyle(card).filter !== "none")
    };
  });
  expect(state.legal, `${step}: some card can be played`).toBeGreaterThan(0);
  expect(state.tagged, `${step}: every legal card says Play`).toBe(state.legal);
  expect(state.strayTags, `${step}: no other card says Play`).toBe(0);
  expect(state.tagsInside, `${step}: the tags are inside the screen`).toBe(true);
  expect(state.dimmed, `${step}: the other cards are dimmed`).toBe(true);
}
