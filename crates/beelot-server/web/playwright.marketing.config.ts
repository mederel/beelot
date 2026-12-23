// The marketing images of the GitHub Pages site (docs/images): e2e/marketing-images.spec.ts, on a desktop and a phone size.
// The frontend is served by `npx vite preview` (or any static server with the SPA fallback) at BEELOT_URL.
// Run: npx playwright test -c playwright.marketing.config.ts
import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  testMatch: /marketing-images\.spec/,
  timeout: 120_000,
  workers: 1,
  reporter: "list",
  use: {
    baseURL: process.env.BEELOT_URL ?? "http://localhost:4173",
    locale: "en-US",
    serviceWorkers: "block",
    trace: "off",
    // The Chromium of the image (Playwright's pinned one is not always installed): PLAYWRIGHT_CHROMIUM overrides it.
    launchOptions: { executablePath: process.env.PLAYWRIGHT_CHROMIUM ?? "/opt/pw-browsers/chromium-1243/chrome-linux64/chrome" }
  },
  projects: [
    { name: "desktop", use: { viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 } },
    { name: "phone", use: { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true } },
    // 360x640 at 3x is 1080x1920, the Google Play phone screenshot size.
    { name: "store", use: { viewport: { width: 360, height: 640 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true } },
    { name: "store-fr", use: { viewport: { width: 360, height: 640 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true, locale: "fr-FR", language: "fr" } },
    { name: "store-nl", use: { viewport: { width: 360, height: 640 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true, locale: "nl-NL", language: "nl" } }
  ]
});
