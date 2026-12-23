// US-268, US-278: the looks, as a browser computes them: each theme's felt, ring and card back in both Day and Night,
// the chrome behind them, and how a stored motion choice and the system's request combine.
import { expect, test } from "./fixtures";
import { serveApi } from "./mock";

const THEMES = {
  comic: { night: ["#0b352c", "#f2b84b", "#12604f"], day: ["#0e4f41", "#f2b84b", "#12604f"] },
  "classic-green": { night: ["#13704f", "#e3b45c", "#8a1c2c"], day: ["#157b57", "#e3b45c", "#8a1c2c"] },
  midnight: { night: ["#1e1a3c", "#8b6cff", "#2a1f5e"], day: ["#102242", "#8b6cff", "#2a1f5e"] },
  sunset: { night: ["#4a1a26", "#e0a58c", "#7a2638"], day: ["#8a3a4c", "#e0a58c", "#7a2638"] },
  forest: { night: ["#244d3a", "#f2e8d5", "#2f5f46"], day: ["#3f6b52", "#f2e8d5", "#2f5f46"] },
  ruby: { night: ["#3a1a4a", "#ff5c7a", "#5a1a5c"], day: ["#8f1437", "#ff5c7a", "#5a1a5c"] },
  gilded: { night: ["#1e1a3c", "#ffc22e", "#2a2052"], day: ["#24221d", "#ffc22e", "#2a2052"] }
};

for (const [theme, schemes] of Object.entries(THEMES)) {
  for (const [schemeName, tokens] of Object.entries(schemes)) {
    test(`the ${theme} theme keeps its felt, ring and card back by ${schemeName}`, async ({ page }) => {
      await serveApi(page);
      await page.emulateMedia({ colorScheme: schemeName === "day" ? "light" : "dark" });
      await page.addInitScript((theme) => {
        localStorage.setItem("beelot.theme", theme);
        localStorage.setItem("beelot.unlocked-themes", '["forest","ruby","gilded"]');
      }, theme);
      await page.goto("/");
      await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
      const computed = await page.evaluate(() => {
        const style = getComputedStyle(document.documentElement);
        return ["--felt-a", "--ring", "--back-a"].map((name) => style.getPropertyValue(name).trim());
      });
      expect(computed).toEqual(tokens);
      // US-278: every theme now follows the scheme. Day paints the light chrome, Night the dark. US-279: the Hive keys
      // paint their lavender glass by day, not the Club paper.
      const hive = ["midnight", "ruby", "gilded"].includes(theme);
      // US-280: Dusk and Grove paint espresso by night and cream by day.
      const cafe = ["sunset", "forest"].includes(theme);
      const bg =
        schemeName === "day"
          ? cafe
            ? "rgb(242, 232, 213)"
            : hive
              ? "rgb(246, 243, 255)"
              : "rgb(245, 240, 230)"
          : cafe
            ? "rgb(36, 26, 23)"
            : theme === "comic"
              ? "rgb(13, 21, 18)"
              : "rgb(11, 10, 20)";
      await expect(page.locator("html")).toHaveCSS("background-color", bg);
    });
  }
}

const DAY = "rgb(245, 240, 230)";
const NIGHT = "rgb(13, 21, 18)";
for (const [stored, system, colour] of [
  ["system", "light", DAY],
  ["system", "dark", NIGHT],
  ["light", "dark", DAY],
  ["dark", "light", NIGHT]
] as const) {
  test(`${stored} on a ${system} system is painted right without the app's script`, async ({ page }) => {
    await serveApi(page);
    await page.emulateMedia({ colorScheme: system });
    await page.addInitScript((scheme) => localStorage.setItem("beelot.color-scheme", scheme), stored);
    // The first paint: the app's own script never arrives.
    await page.route("**/assets/app.js", (route) => route.abort());
    await page.goto("/");
    await expect(page.locator("html")).toHaveCSS("background-color", colour);
  });
}

test("System follows the system while the page is open", async ({ page }) => {
  await serveApi(page);
  await page.emulateMedia({ colorScheme: "dark" });
  await page.goto("/");
  await expect(page.locator("html")).toHaveCSS("background-color", NIGHT);
  await page.emulateMedia({ colorScheme: "light" });
  await expect(page.locator("html")).toHaveCSS("background-color", DAY);
});

test("a table is dark on first paint under a light system, without the app's script", async ({ page }) => {
  await serveApi(page);
  await page.emulateMedia({ colorScheme: "light" });
  await page.route("**/assets/app.js", (route) => route.abort());
  await page.goto("/play/bot/game/01234567-89ab-cdef-0123-456789abcdef");
  await expect(page.locator("html")).toHaveCSS("background-color", NIGHT);
});
