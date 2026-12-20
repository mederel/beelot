// US-268: the looks, as a browser computes them: each theme's felt, ring and card back, the night behind them, and how a
// stored motion choice and the system's request combine.
import { expect, test } from "./fixtures";
import { serveApi } from "./mock";

const THEMES = {
  comic: ["#221c4f", "#ffc22e", "#2c2266"],
  "classic-green": ["#13704f", "#e3b45c", "#8a1c2c"],
  midnight: ["#0c1a33", "#22e5ff", "#3b0a5c"],
  sunset: ["#7b2e63", "#ff9a6b", "#ff7a59"],
  forest: ["#2b4a2a", "#e7b355", "#3f6b2f"],
  ruby: ["#6e0f2a", "#f4b6a8", "#a3173d"],
  gilded: ["#1c1a16", "#d4af37", "#1a1712"]
};

for (const [theme, tokens] of Object.entries(THEMES)) {
  test(`the ${theme} theme keeps its felt, ring and card back`, async ({ page }) => {
    await serveApi(page);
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
    await expect(page.locator("html")).toHaveCSS("background-color", "rgb(11, 10, 20)");
    await expect(page.locator("body")).toHaveCSS("color", "rgb(246, 243, 255)");
  });
}
