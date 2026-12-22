// The pass-and-play handoff on every variant (US-272): a table of several people on one device covers the cards until the
// next player says they are ready, and the cover goes once they are. Each variant is started through its own setup screen
// on the real server, so the table it deals is the one the player gets.
import { expect, test } from "./fixtures";

const VARIANTS = ["classic", "contree", "bela", "bulgarian", "klaberjass", "klaverjas", "bazar-blot", "pilotta", "schieber", "coiffeur", "differenzler"];

for (const slug of VARIANTS) {
  test(`${slug}: pass and play covers the cards until the next player is ready`, async ({ page }) => {
    await page.goto(`/games/${slug}?mode=pass`, { waitUntil: "networkidle" });
    // The first two seats named, whatever the seats of the variant are called (two players for Klaberjass).
    const seats = page.locator('input[placeholder="Bot"]');
    await seats.nth(0).fill("Ana");
    await seats.nth(1).fill("Ben");
    await page.getByRole("button", { name: "Start pass and play" }).click();
    const cover = page.getByRole("heading", { name: /Pass the device to/ });
    await expect(cover).toBeVisible({ timeout: 15000 });
    await page.getByRole("button", { name: "I'm ready" }).click();
    await expect(cover).toBeHidden();
  });
}
