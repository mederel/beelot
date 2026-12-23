// Renders the Club artwork (US-281) from public/favicon.svg and build/artwork/og.html: the PWA, Android and Apple icons,
// the maskable icon, the Open Graph image and the Android launcher icon. Run by hand from the repository root:
//   node crates/beelot-server/web/build/render-artwork.mjs
// It uses the frontend's Playwright (npm ci && npx playwright install chromium in crates/beelot-server/web).
// The PNGs are committed; a change of the artwork regenerates them here and commits them with it.
import { createRequire } from "node:module";
import { fileURLToPath, pathToFileURL } from "node:url";
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

const here = path.dirname(fileURLToPath(import.meta.url));
const web = path.join(here, "..");
const root = path.join(web, "../../..");
const require = createRequire(path.join(web, "package.json"));
const { chromium } = require("playwright");

const svg = readFileSync(path.join(web, "public/favicon.svg"), "utf8");
// The maskable icon is a full bleed: no tile of its own, and the mark sits inside the 80 % safe zone.
const bleed = svg.replace(/<rect [^>]*\/>/, "").replace("<svg ", '<svg style="width:80%;height:80%;margin:10%" ');

const targets = [
  { file: path.join(web, "public/icon-192.png"), size: 192, html: svg },
  { file: path.join(web, "public/icon-512.png"), size: 512, html: svg },
  { file: path.join(web, "public/apple-touch-icon.png"), size: 180, html: svg },
  { file: path.join(web, "public/icon-maskable-512.png"), size: 512, html: bleed, background: "#0e4f41" },
  { file: path.join(root, "android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png"), size: 192, html: svg }
];

const dir = mkdtempSync(path.join(tmpdir(), "club-artwork-"));
const browser = await chromium.launch();
try {
  for (const target of targets) {
    const page = await browser.newPage({ viewport: { width: target.size, height: target.size }, deviceScaleFactor: 1 });
    const body = target.html.replace("<svg ", `<svg width="${target.size}" height="${target.size}" `);
    const file = path.join(dir, `${path.basename(target.file)}.html`);
    writeFileSync(
      file,
      `<!doctype html><html><head><style>html,body{margin:0;background:${target.background ?? "transparent"}}svg{display:block}</style></head><body>${body}</body></html>`
    );
    await page.goto(pathToFileURL(file).href);
    await page.screenshot({ path: target.file, omitBackground: !target.background, clip: { x: 0, y: 0, width: target.size, height: target.size } });
    await page.close();
  }

  const og = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
  await og.goto(pathToFileURL(path.join(web, "build/artwork/og.html")).href);
  await og.evaluate(() => document.fonts.ready);
  await og.screenshot({ path: path.join(web, "public/og-image.png") });
  await og.close();
} finally {
  await browser.close();
  rmSync(dir, { recursive: true, force: true });
}
console.log("artwork rendered");
