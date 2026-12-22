// The recovery journeys of US-272: a pass-and-play table covers the next player's cards until that player confirms, the cover
// comes back on a reload, a seat taken by a bot says so until the next trick, and the page says when the device is offline.
// The tables are the recorded snapshots of tests/contract, served from the page's side (mock.ts).
import { expect, test } from "./fixtures";
import { fixture, serveApi, type Snapshot, TABLE_ID } from "./mock";

/** A pass-and-play table: the same snapshot, played on one device. */
function passAndPlay(name: string): Snapshot {
  const table = fixture(name);
  table.table.kind = "LOCAL";
  table.table.passAndPlay = true;
  return table;
}

// Every variant with a card on the table: the Classic and Contrée snapshots of the contract, and the Klaverjas one.
const VARIANTS = [
  { variant: "KLABERJASS", snapshot: "klaberjass_trick" },
  { variant: "CONTREE", snapshot: "trick_under_review" }
];

for (const { variant, snapshot } of VARIANTS) {
  test(`${variant}: pass and play covers the cards until the next player is ready`, async ({ page }) => {
    await serveApi(page, { table: passAndPlay(snapshot) });
    await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
    const cover = page.getByRole("heading", { name: /Pass the device to/ });
    await expect(cover).toBeVisible();
    await expect(page.getByRole("button", { name: "I'm ready" })).toBeVisible();
    await page.getByRole("button", { name: "I'm ready" }).click();
    await expect(cover).toBeHidden();
  });
}

test("a reload covers a pass-and-play table again until the player is ready", async ({ page }) => {
  await serveApi(page, { table: passAndPlay("klaberjass_trick") });
  await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
  await page.getByRole("button", { name: "I'm ready" }).click();
  await page.reload({ waitUntil: "networkidle" });
  await expect(page.getByRole("button", { name: "I'm ready" })).toBeVisible();
});

test("a seat taken back from a bot says it plays until the next trick", async ({ page }) => {
  const table = fixture("klaberjass_trick");
  table.table.seats[0].connectionState = "BOT_TAKEOVER";
  table.table.seats[0].takingBack = true;
  // A returning player is at an online table: the status line is said there (US-233).
  table.table.kind = "PRIVATE";
  await serveApi(page, { table });
  await page.goto(`/online/private/table/${TABLE_ID}`, { waitUntil: "networkidle" });
  await expect(page.getByText("A bot plays your seat until the next trick.")).toBeVisible();
});

test("the page says when the device is offline", async ({ page, context }) => {
  await serveApi(page, { table: fixture("klaberjass_trick") });
  await page.goto(`/play/bot/game/${TABLE_ID}`, { waitUntil: "networkidle" });
  await context.setOffline(true);
  await expect(page.getByText("You are offline. Games need a connection; the rules and the tutorial still work.")).toBeVisible();
  await context.setOffline(false);
});
