// Leaving a table (US-272): the question explains that a bot takes the seat, and confirming it lands on Play, not on the
// game setup. A private table is created on the real server and its page is opened with the owner's token.
import { expect, test } from "./fixtures";
import { fixture, serveApi, TABLE_ID } from "./mock";

test("leaving an online table explains the bot takeover and lands on Play", async ({ page, request }) => {
  const base = process.env.BEELOT_URL ?? "http://localhost:8080";
  const client = `10.${Math.floor(Math.random() * 250)}.${Math.floor(Math.random() * 250)}.${Math.floor(Math.random() * 250)}`;
  const created = await (
    await request.post(`${base}/api/tables`, {
      headers: { "X-Forwarded-For": client },
      data: { kind: "PRIVATE", variant: "CLASSIC", playerName: "Ana", target: 1000, difficulty: "RELAXED" }
    })
  ).json();
  await page.addInitScript(
    ([id, token]) => {
      try {
        sessionStorage.setItem("beelot.table-tokens", JSON.stringify({ [id]: token }));
      } catch {
        /* storage is blocked */
      }
    },
    [created.tableId, created.playerToken]
  );
  await page.goto(`/online/private/table/${created.tableId}`, { waitUntil: "networkidle" });
  await page.getByRole("button", { name: "Menu" }).first().click();
  await page.locator("[data-confirm-leave]").click();
  await expect(page.getByRole("heading", { name: "Leave this table?" })).toBeVisible();
  await expect(page.getByText("If you stay away, a bot will take over your seat.")).toBeVisible();
  await page.getByRole("button", { name: "Leave", exact: true }).click();
  // The Tables hub the online table leaves to is not the setup: the table is gone.
  await expect(page).toHaveURL(/\/online\/private$/);
  await expect(page.getByRole("heading", { name: "Leave this table?" })).toBeHidden();
});

test("leaving a solo table explains the game is abandoned and lands on Play", async ({ page }) => {
  await serveApi(page, { table: fixture("klaberjass_trick") });
  await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
  await page.getByRole("button", { name: "Menu" }).first().click();
  await page.locator("[data-confirm-leave]").click();
  await expect(page.getByText("The game will be abandoned.")).toBeVisible();
  await page.getByRole("button", { name: "Leave", exact: true }).click();
  await expect.poll(() => new URL(page.url()).pathname).toBe("/");
  await expect(page.getByRole("heading", { name: "Leave this table?" })).toBeHidden();
});
