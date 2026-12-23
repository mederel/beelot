// The language landings (/{code}, US-282) on every size of the device matrix: no sideways scroll, the play link and the game
// list in view, the direction of the page, a larger text, and a long word that wraps. The pages are served by the Beelot
// server (BEELOT_URL), as in every browser check.
import { expect, test } from "./fixtures";

const CODES = ["fr", "en", "de", "it", "nl", "hr", "bg", "hy", "el", "ar"] as const;

for (const code of CODES) {
  test(`the landing in ${code} fits the screen, at the normal and at a larger text`, async ({ page }) => {
    await page.goto(`/${code}`, { waitUntil: "networkidle" });

    const direction = code === "ar" ? "rtl" : "ltr";
    await expect(page.locator("html")).toHaveAttribute("dir", direction);
    await expect(page.locator("h1")).toBeVisible();

    const fits = () => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1);
    const inView = async (selector: string) => {
      const box = await page.locator(selector).first().boundingBox();
      const width = page.viewportSize()?.width ?? 0;
      expect(box, selector).not.toBeNull();
      expect(box!.x, selector).toBeGreaterThanOrEqual(-1);
      expect(box!.x + box!.width, selector).toBeLessThanOrEqual(width + 1);
    };

    // The normal text: the page is no wider than the screen, and the play link and the games are in view.
    expect(await fits()).toBe(true);
    await inView("a.play");
    await expect(page.locator(".games li")).toHaveCount(13);
    await inView(".games");

    // A larger text (200%, as a reader's setting does): the page still fits and the play link is still in view.
    await page.evaluate(() => {
      document.documentElement.style.fontSize = "200%";
    });
    expect(await fits()).toBe(true);
    await inView("a.play");

    // A long word, as a long translation or a long name would be: it wraps rather than widening the page.
    await page.evaluate(() => {
      document.documentElement.style.fontSize = "";
      for (const item of Array.from(document.querySelectorAll(".games li"))) {
        item.textContent = "Supercalifragilisticexpialidociousantidisestablishmentarianism";
      }
    });
    expect(await fits()).toBe(true);
  });
}
