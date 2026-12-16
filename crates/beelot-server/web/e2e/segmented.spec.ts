// The chosen pill of a segmented control keeps its honey background under the pointer (#677): the hover tint replaced it
// and left dark text on the dark page.
import { expect, test } from "./fixtures";
import { serveApi } from "./mock";

test("keeps the chosen pill readable under the pointer", async ({ page }) => {
  await serveApi(page);
  await page.goto("/play/bot");
  // The match target is under "More rules".
  await page.getByRole("dialog").locator("summary").click();
  const pill = page.getByRole("dialog").locator("label.pill", { has: page.locator('input[name="setup-target"]:checked') });
  await pill.hover();
  await expect(pill).toHaveCSS("background-image", /linear-gradient/);
});
