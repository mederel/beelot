// The shared hand (US-272): the replay fills the screen, names the winner of each finished trick, offers Share, and keeps its
// layout on every size (the four layout invariants of layout.ts). The hand is answered by serveApi, so no game is played.
import { expect, test } from "./fixtures";
import { expectLayout } from "./layout";
import { serveApi } from "./mock";

const TOKEN = "replaytoken";
const hand = {
  trump: "SPADES",
  declarer: 0,
  points: { northSouth: 80, eastWest: 82 },
  tricks: [
    {
      winner: 1,
      cards: [
        { seat: 0, card: "7H" },
        { seat: 1, card: "AH" },
        { seat: 2, card: "8H" },
        { seat: 3, card: "9H" }
      ]
    },
    {
      winner: 0,
      cards: [
        { seat: 1, card: "10S" },
        { seat: 2, card: "7S" },
        { seat: 3, card: "8S" },
        { seat: 0, card: "JS" }
      ]
    }
  ]
};

test("the replay names the winner of each finished trick and offers Share", async ({ page }) => {
  await serveApi(page, { routes: { [`/api/hands/${TOKEN}`]: hand } });
  await page.goto(`/hand/${TOKEN}`, { waitUntil: "networkidle" });
  await expect(page.getByRole("button", { name: "Share hand" })).toBeVisible();
  await expect(page.getByText("Deal", { exact: true })).toBeVisible();
  // Four cards on the table make the first trick finished: East takes it.
  for (let i = 0; i < 4; i++) await page.getByRole("button", { name: "Next" }).click();
  await expect(page.getByText("East takes trick 1.")).toBeVisible();
});

test("the replay keeps its layout after each step", async ({ page }) => {
  await serveApi(page, { routes: { [`/api/hands/${TOKEN}`]: hand } });
  await page.goto(`/hand/${TOKEN}`, { waitUntil: "networkidle" });
  await expectLayout(page, "the deal");
  for (let i = 0; i < 4; i++) await page.getByRole("button", { name: "Next" }).click();
  await expectLayout(page, "after the first trick");
});

// The replay in the languages that stretch its labels most, and in Arabic, which is right to left (US-272). The seats are named
// by their words, not by the players' names, so the longest words of each language are the worst case here.
for (const language of ["fr", "de", "it", "nl", "hr", "bg", "hy", "el", "ar"] as const) {
  test.describe(`in ${language}`, () => {
    test.use({ language });
    test("the replay keeps its layout after a trick", async ({ page }) => {
      await serveApi(page, { routes: { [`/api/hands/${TOKEN}`]: hand } });
      await page.goto(`/hand/${TOKEN}`, { waitUntil: "networkidle" });
      for (let i = 0; i < 4; i++)
        await page
          .getByRole("button", {
            name: { fr: "Suivant", de: "Weiter", it: "Successiva", nl: "Volgende", bg: "Следваща", hy: "Հաջորդ", el: "Επόμενο", ar: "التالي" }[language] ?? "Next"
          })
          .first()
          .click();
      await expectLayout(page, `the replay after a trick in ${language}`);
    });
  });
}

test("the replay keeps its layout at the extra large text size", async ({ page }) => {
  await page.addInitScript(() => {
    try {
      localStorage.setItem("beelot.text-size", "extra-large");
    } catch {
      /* storage is blocked: the default size applies */
    }
  });
  await serveApi(page, { routes: { [`/api/hands/${TOKEN}`]: hand } });
  await page.goto(`/hand/${TOKEN}`, { waitUntil: "networkidle" });
  await expectLayout(page, "the replay at the extra large text size");
});
