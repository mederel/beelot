// US-268: the looks, as a browser computes them: each theme's felt, ring and card back, the night behind them, and how a
// stored motion choice and the system's request combine.
import { expect, test } from "./fixtures";
import { serveApi } from "./mock";

const THEMES = {
  comic: ["#0b352c", "#f2b84b", "#12604f"],
  "classic-green": ["#13704f", "#e3b45c", "#8a1c2c"],
  midnight: ["#1e1a3c", "#8b6cff", "#2a1f5e"],
  sunset: ["#7b2e63", "#ff9a6b", "#ff7a59"],
  forest: ["#2b4a2a", "#e7b355", "#3f6b2f"],
  ruby: ["#3a1a4a", "#ff5c7a", "#5a1a5c"],
  gilded: ["#1e1a3c", "#ffc22e", "#2a2052"]
};

for (const [theme, tokens] of Object.entries(THEMES)) {
  test(`the ${theme} theme keeps its felt, ring and card back`, async ({ page }) => {
    await serveApi(page);
    await page.emulateMedia({ colorScheme: "dark" });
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
    // Night, as asked below: Club Honey's own, and for the others the night they had before the two schemes.
    await expect(page.locator("html")).toHaveCSS("background-color", theme === "comic" ? "rgb(13, 21, 18)" : "rgb(11, 10, 20)");
  });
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
