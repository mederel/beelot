// The marketing images of the GitHub Pages site (docs/images, US-282): the app's key screens at the sizes the site shows
// them, photographed from the recorded snapshots (mock.ts) with the same steps as the screenshots (screens.ts). Run by hand
// with playwright.marketing.config.ts, which writes the PNGs to $BEELOT_MARKETING_OUT/<project>; the WebP files and the store
// screenshots are then made from them.
import { test } from "./fixtures";
import { SHOW } from "./screens";
import { mkdirSync } from "node:fs";

const NOW = new Date("2026-11-20T12:00:00Z");
const OUT = process.env.BEELOT_MARKETING_OUT ?? "/tmp/marketing";

/** The images the site shows, by project: the name of the image, the screen it shows, and the language of the page. */
const IMAGES: Record<string, [string, keyof typeof SHOW][]> = {
  desktop: [
    ["desktop-home", "home"],
    ["desktop-play", "mid-trick"],
    ["desktop-auction", "auction"],
    ["desktop-review", "round-result"],
    ["desktop-crew", "lobby"]
  ],
  // The Google Play phone screenshots (android/store): 1080x1920, the same screens in English.
  store: [
    ["home", "home"],
    ["play", "mid-trick"],
    ["auction", "auction"],
    ["review", "round-result"]
  ],
  // The same four store screens in French and in Dutch, the app in that language (the fixture's language option).
  "store-fr": [
    ["home", "home"],
    ["play", "mid-trick"],
    ["auction", "auction"],
    ["review", "round-result"]
  ],
  "store-nl": [
    ["home", "home"],
    ["play", "mid-trick"],
    ["auction", "auction"],
    ["review", "round-result"]
  ],
  phone: [
    ["phone-home", "home"],
    ["phone-play", "mid-trick"],
    ["phone-auction", "auction"],
    ["phone-review", "round-result"],
    ["phone-result", "match-end"],
    ["phone-setup", "setup"],
    ["phone-crew", "lobby"]
  ]
};

for (const [project, images] of Object.entries(IMAGES)) {
  test(`the ${project} images`, async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== project, "another size");
    const dir = `${OUT}/${project}`;
    mkdirSync(dir, { recursive: true });
    for (const [image, screen] of images) {
      await page.clock.setFixedTime(NOW);
      await SHOW[screen](page);
      await page.evaluate(() => document.fonts.ready);
      await page.waitForTimeout(300);
      await page.screenshot({ path: `${dir}/${image}.png` });
    }
  });
}
