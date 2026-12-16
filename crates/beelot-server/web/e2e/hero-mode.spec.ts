// A game started from each mode of the home hero (US-248): the mode picked next to "Play now" is preselected in the setup
// sheet, is the variant of the table the server creates, and is still the choice on the next visit.
import { expect, test } from "./fixtures";
import { serveApi } from "./mock";

for (const [mode, variant] of [
  ["Contrée", "CONTREE"],
  ["Classic Belote", "CLASSIC"]
] as const) {
  test(`starts a ${mode} game from the hero`, async ({ page }) => {
    await page.goto("/", { waitUntil: "networkidle" });
    // Reached with the keyboard, the choice shows a focus ring.
    const pill = page.getByRole("radio", { name: mode, exact: true });
    await pill.focus();
    await page.keyboard.press("Space");
    await expect(pill).toBeChecked();
    await page.getByRole("button", { name: /play now/i }).click();
    // The sheet opens with the mode already chosen.
    await expect(page.getByRole("dialog").getByRole("radio", { name: new RegExp(`^${mode}`) })).toBeChecked();
    const created = page.waitForRequest((request) => request.method() === "POST" && new URL(request.url()).pathname === "/api/tables");
    await page.getByRole("button", { name: /deal the cards/i }).click();
    expect((await created).postDataJSON().variant).toBe(variant);
    await expect(page).toHaveURL(/\/play\/bot\/bidding\//);
    // The bots may take the contract before the player is asked: the dealt hand is the sign of a started game.
    await expect(page.locator(".hand")).toBeVisible({ timeout: 20_000 });

    // The next visit offers the same mode.
    await page.goto("/", { waitUntil: "networkidle" });
    await expect(page.getByRole("radio", { name: mode, exact: true })).toBeChecked();
  });
}

// The chosen pill keeps its honey background under the pointer (#677): the hover tint replaced it and left dark text on the
// dark page.
test("keeps the chosen mode readable under the pointer", async ({ page }) => {
  await serveApi(page);
  await page.goto("/");
  const pill = page.locator("label.pill", { hasText: "Contrée" });
  await pill.click();
  await pill.hover();
  await expect(pill).toHaveCSS("background-image", /linear-gradient/);
});
