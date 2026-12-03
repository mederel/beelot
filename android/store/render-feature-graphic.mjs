// Renders feature-graphic.html to feature-graphic.png (1024×500), the Google Play feature graphic.
// Run from the repository root: node android/store/render-feature-graphic.mjs
// It uses the frontend's Playwright (crates/beelot-server/web: npm ci && npx playwright install chromium).
import { createRequire } from "node:module";
import { fileURLToPath, pathToFileURL } from "node:url";
import path from "node:path";

const here = path.dirname(fileURLToPath(import.meta.url));
const require = createRequire(path.join(here, "../../crates/beelot-server/web/package.json"));
const { chromium } = require("playwright");

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1024, height: 500 }, deviceScaleFactor: 1 });
await page.goto(pathToFileURL(path.join(here, "feature-graphic.html")).href);
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: path.join(here, "feature-graphic.png"), omitBackground: false });
await browser.close();
