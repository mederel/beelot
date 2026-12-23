// US-279: the Hive look of Neon, Ruby and Gold, as a browser computes it. Each key in each scheme paints the right chrome, and
// the front page passes the layout checks on every device, in larger text and in Arabic (right to left).
import { expect, test } from "./fixtures";
import { type Exemption, expectLayout } from "./layout";
import { serveApi } from "./mock";

const HIVE = ["midnight", "ruby", "gilded"] as const;
// Six code boxes share one row. On a 320 CSS pixel screen they are 41.7px wide, under the 44px target, for every theme (the
// default one too). Fixing that changes the shared CodeBoxes layout and the screenshots of every theme, so it is a separate
// change; this exemption only covers the narrowest screens and names it.
const CODE_BOXES: Exemption[] = [
  {
    selector: ".boxes .box",
    invariant: "touch",
    below: 360,
    reason: "six code boxes share a 320px row, so each is 41.7px wide; a fix changes the shared CodeBoxes layout for every theme"
  }
];
// The page background is the night-900 of each scheme: indigo by night (#0b0a14), lavender glass by day (#f6f3ff).
const NIGHT = "rgb(11, 10, 20)";
const DAY = "rgb(246, 243, 255)";

for (const theme of HIVE) {
  for (const [stored, system, colour] of [
    ["system", "dark", NIGHT],
    ["system", "light", DAY],
    ["dark", "light", NIGHT],
    ["light", "dark", DAY]
  ] as const) {
    test(`${theme}: stored ${stored} on a ${system} system paints ${colour === DAY ? "day" : "night"}`, async ({ page }) => {
      await serveApi(page);
      await page.emulateMedia({ colorScheme: system });
      await page.addInitScript(
        ([theme, scheme]) => {
          localStorage.setItem("beelot.theme", theme);
          localStorage.setItem("beelot.unlocked-themes", '["forest","ruby","gilded"]');
          localStorage.setItem("beelot.color-scheme", scheme);
        },
        [theme, stored]
      );
      await page.goto("/");
      await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
      await expect(page.locator("html")).toHaveCSS("background-color", colour);
    });
  }
}

for (const theme of HIVE) {
  test(`${theme}: the front page passes the layout checks by day and by night`, async ({ page }) => {
    await serveApi(page);
    await page.addInitScript((theme) => {
      localStorage.setItem("beelot.theme", theme);
      localStorage.setItem("beelot.unlocked-themes", '["forest","ruby","gilded"]');
    }, theme);
    await page.emulateMedia({ colorScheme: "dark" });
    await page.goto("/");
    await expectLayout(page, `${theme} by night`, { exemptions: CODE_BOXES });
    await page.emulateMedia({ colorScheme: "light" });
    await expectLayout(page, `${theme} by day`, { exemptions: CODE_BOXES });
  });
}

test("the Hive look in Arabic with larger text stays inside the screen (Chromium only)", async ({ page, context, browserName }, testInfo) => {
  test.skip(browserName !== "chromium" || testInfo.project.name !== "desktop", "one window of its own");
  await page.setViewportSize({ width: 1280, height: 800 });
  await context.addInitScript(() => {
    localStorage.setItem("beelot.language", "ar");
    localStorage.setItem("beelot.theme", "midnight");
    localStorage.setItem("beelot.unlocked-themes", '["forest","ruby","gilded"]');
  });
  const session = await page.context().newCDPSession(page);
  await session.send("Page.setFontSizes", { fontSizes: { standard: 32, fixed: 32 } });
  await serveApi(page);
  await page.goto("/");
  await expectLayout(page, "midnight, Arabic, larger text", { exemptions: CODE_BOXES });
});
