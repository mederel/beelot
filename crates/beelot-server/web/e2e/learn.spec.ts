// US-275: Learn and Rules from a cold start without a connection, served by the service worker.
import { expect, test } from "./fixtures";
import { expectLayout } from "./layout";

// The other specs block the worker (page.route does not see its requests); these journeys are about it.
test.use({ serviceWorkers: "allow" });

test.beforeEach(async ({ page, context, browserName }) => {
  test.skip(browserName !== "chromium", "the offline emulation of a service worker is Chromium's");
  await page.goto("/", { waitUntil: "networkidle" });
  // The worker controls the page once it has kept every file.
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null);
  await context.setOffline(true);
});

test("the course is listed offline and its lessons wait for a connection", async ({ page }) => {
  await page.goto("/tutorial");
  await expect(page.getByRole("heading", { name: "Coached lessons" })).toBeVisible();
  await expect(page.getByText("The lessons need a connection.")).toBeVisible();
  await expect(page.getByRole("button", { name: /Start lesson/ }).first()).toBeDisabled();
});

test("every variant has its rules offline", async ({ page }) => {
  await page.goto("/rules");
  const links = page.getByRole("navigation", { name: "Game variant" }).getByRole("link");
  await expect(links).toHaveCount(11);
  const slugs = await links.evaluateAll((all) => all.map((link) => new URL((link as HTMLAnchorElement).href).searchParams.get("game")));
  for (const slug of slugs) {
    await page.goto(`/rules?game=${slug}`);
    await expect(page.locator(`article[data-variant="${slug}"] h3`).first()).toBeVisible();
    // The offline note has flown in before the layout is judged: it must cover no control.
    await expect(page.getByText(/You are offline\./)).toBeVisible();
    await page.waitForTimeout(600);
    await expectLayout(page, `the rules of ${slug}, offline`);
  }
});

test("a table's address offline is the offline page, and an unknown one the not-found page", async ({ page }) => {
  await page.goto("/join/ABC234");
  await expect(page.getByRole("heading", { name: "You are offline" })).toBeVisible();
  for (const name of ["Play", "Learn", "Docs"]) await expect(page.locator("main").getByRole("link", { name, exact: true })).toBeVisible();
  await expect(page.locator("main").getByRole("button", { name: "Retry" })).toBeVisible();
  await expectLayout(page, "the offline page");
  // A table's own address, loaded cold: the offline page, below the note, not under it.
  await page.goto("/play/bot/game/0b9c2a4e-offline");
  await expect(page.getByRole("heading", { name: "You are offline" })).toBeVisible();
  await page.waitForTimeout(600);
  await expectLayout(page, "the offline page at a table's address");
  await page.goto("/no-such-page");
  await expect(page.getByRole("heading", { name: "Page not found" })).toBeVisible();
});
