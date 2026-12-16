// The landscape table (US-263): a phone on its side gets a table of its own (docs/superpowers/specs/2026-12-16-landscape-table-design.md).
// On every landscape size the four layout checks hold with a trick on the table, the played cards are not covered, the header and the
// status are one bar, the hand takes no height of its own, and every name under a played card can be read. Tables of four, two and
// three seats, at the three text sizes of Settings (US-236). The other sizes run the specs of their own and skip these.
import type { Page } from "@playwright/test";
import { differenzlerTrick } from "./differenzler";
import { findTextFaults, worstCase } from "./extremes";
import { expect, test } from "./fixtures";
import { expectLayout } from "./layout";
import { fixture, serveApi, type Snapshot, TABLE_ID } from "./mock";
import { expectPlayedCardsVisible, TABLE } from "./table-layout";

/** A screen on its side and short enough for the landscape layout: the condition of the stylesheet (tests/landscape-condition.test.ts). */
const landscape = (page: Page): boolean => {
  const size = page.viewportSize();
  return size !== null && size.width > size.height && size.height <= 640;
};

const TABLES: [string, () => Snapshot, string][] = [
  ["four seats, mid-trick", () => fixture("trick_under_review"), `/online/private/table/${TABLE_ID}`],
  ["two seats, Klaberjass", () => fixture("klaberjass_trick"), `/play/bot/game/${TABLE_ID}`],
  ["three seats, Differenzler", () => differenzlerTrick(fixture("trick_under_review")), `/online/private/table/${TABLE_ID}`]
];
const TEXT_SIZES = ["normal", "large", "extra-large"] as const;

/** What the landscape layout promises, measured in the page. */
async function landscapeGeometry(page: Page) {
  return page.evaluate(() => {
    const box = (selector: string) => {
      const element = document.querySelector(selector);
      const rect = element?.getBoundingClientRect();
      return rect ? { top: rect.top, bottom: rect.bottom, height: rect.height } : null;
    };
    // A name under a played card is read when the point at its middle reaches it and not another element.
    const hidden = Array.from(document.querySelectorAll<HTMLElement>(".trick .who"))
      .filter((label) => {
        const rect = label.getBoundingClientRect();
        const hit = document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
        return !hit || !label.contains(hit);
      })
      .map((label) => label.textContent?.trim() ?? "");
    return { bar: box(".top"), scores: box(".scores, .individual-scores"), status: box(".status"), felt: box(".felt"), height: innerHeight, hidden };
  });
}

test.describe("the landscape table", () => {
  for (const [name, table, path] of TABLES) {
    for (const size of TEXT_SIZES) {
      test(`${name}, text ${size}: one bar, the hand over the felt's edge, every card and name visible`, async ({ page }) => {
        test.skip(!landscape(page), "a phone on its side");
        await page.addInitScript((value) => localStorage.setItem("beelot.text-size", value), size);
        await serveApi(page, { table: table() });
        await page.goto(path, { waitUntil: "networkidle" });
        await expect(page.locator(".trick")).toBeVisible();
        await expect(page.locator(".hand")).toBeVisible();

        await expectLayout(page, `the landscape table: ${name}`, TABLE);
        await expectPlayedCardsVisible(page, `the landscape table: ${name}`);

        const g = await landscapeGeometry(page);
        // The header and the status line are one bar of 44 px (and its margin), not two rows.
        expect(g.bar?.height ?? Infinity, "the bar").toBeLessThanOrEqual(size === "normal" ? 52 : 52 * 1.5);
        expect(g.status && g.scores && g.status.top < g.scores.bottom, "the status is in the scores' row").toBe(true);
        // The hand takes no height: the felt runs down to the bottom margin.
        expect(g.felt?.bottom ?? 0, "the felt reaches the bottom").toBeGreaterThanOrEqual(g.height - 12);
        expect(g.hidden, "names under a played card that something covers").toEqual([]);
      });
    }
  }

  test("the longest names in every seat: no label is cut and the layout holds", async ({ page }) => {
    test.skip(!landscape(page), "a phone on its side");
    await serveApi(page, { table: worstCase("trick_under_review") });
    await page.goto(`/online/private/table/${TABLE_ID}`, { waitUntil: "networkidle" });
    await expect(page.locator(".trick")).toBeVisible();
    await expectLayout(page, "the landscape table with the longest names", TABLE);
    await expectPlayedCardsVisible(page, "the landscape table with the longest names");
    expect(await findTextFaults(page), "labels cut or wrapped too far").toEqual([]);
  });
});
