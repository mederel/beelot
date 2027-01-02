// TEMPORARY experiment (not for merge): which button receives a touch on a legal card, under three CSS variants.
// A capture listener on the document records the click's target and stops it there, so no card is played.
import { writeFile } from "node:fs/promises";
import { expect, test } from "./fixtures";

const VARIANTS: Record<string, string> = {
  current: "",
  "flat-face": ".flip { transform-style: flat !important; }",
  "no-3d": ".flip, .lift, .hand-card { perspective: none !important; transform-style: flat !important; }"
};

test("a touch on a legal card reaches that card's button, under each variant", async ({ page }) => {
  test.setTimeout(240_000);
  await page.goto("/", { waitUntil: "networkidle" });
  const touch = await page.evaluate(() => navigator.maxTouchPoints > 0);
  test.skip(!touch, "the touch tap needs a touch device");
  await page.getByRole("button", { name: /deal now/i }).click();
  const take = page.locator(".auction button:not([disabled])", { hasText: /^(Take|Bid)/ }).first();
  const pass = page.locator(".auction button:not([disabled])", { hasText: /^Pass/ }).first();
  const legal = page.locator("button.hand-card.legal");
  const deadline = Date.now() + 120_000;
  while (Date.now() < deadline && !(await legal.count())) {
    if (await take.count()) await take.click({ timeout: 2000 }).catch(() => {});
    else if (await pass.count()) await pass.click({ timeout: 2000 }).catch(() => {});
    await page.waitForTimeout(200);
  }
  await expect(legal.first()).toBeVisible();

  await page.evaluate(() => {
    (window as unknown as { __hits: string[] }).__hits = [];
    document.addEventListener(
      "click",
      (e) => {
        const target = e.target as Element;
        const button = target.closest("button.hand-card");
        (window as unknown as { __hits: string[] }).__hits.push(button?.getAttribute("aria-label") ?? `none:${target.tagName}`);
        e.stopPropagation();
        e.preventDefault();
      },
      true
    );
  });

  const results: Record<string, Array<{ want: string; got: string | undefined }>> = {};
  for (const [name, css] of Object.entries(VARIANTS)) {
    await page.evaluate((text) => {
      // Adopted style sheets (not a <style> element): the page's CSP blocks inline styles, and the fixture fails on that.
      const sheet = new CSSStyleSheet();
      sheet.replaceSync(text);
      document.adoptedStyleSheets = [sheet];
    }, css);
    results[name] = [];
    const count = await legal.count();
    for (let i = 0; i < count; i++) {
      const card = legal.nth(i);
      const want = await card.getAttribute("aria-label");
      const box = await card.boundingBox();
      if (!box) continue;
      const x = box.x + box.width * 0.5;
      const y = box.y + box.height * 0.3;
      await page.evaluate(() => ((window as unknown as { __hits: string[] }).__hits = []));
      await page.touchscreen.tap(x, y);
      const got = await page.evaluate(() => (window as unknown as { __hits: string[] }).__hits[0]);
      results[name].push({ want: want ?? "", got });
    }
  }
  await writeFile(test.info().outputPath("variants.json"), JSON.stringify(results, null, 2));
  // Diagnostic only: the result is read from the attached file.
  expect(Object.keys(results).length).toBe(3);
});
