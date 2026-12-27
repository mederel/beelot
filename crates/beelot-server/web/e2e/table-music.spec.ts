// The table's music (US-297) on a real table page, with the server's own manifest: the sets are listed relative to the music
// folder, so the track must come from /music/, and the audio must play once the player taps (a browser refuses sound before).
import { expect, test } from "./fixtures";
import { fixture, serveApi, TABLE_ID } from "./mock";

test("the table plays its set from the server's manifest, and the time advances", async ({ page }) => {
  let trackRequests = 0;
  await page.route("**/music/sets.json", (route) => route.fulfill({ json: [{ key: "comic-day", theme: "comic", mode: "day", tracks: ["sets/comic-day/01.mp3"] }] }));
  await page.route("**/music/sets/**", (route) => {
    trackRequests += 1;
    return route.fulfill({ path: "e2e/fixtures/tone.mp3", contentType: "audio/mpeg" });
  });
  await page.addInitScript(() => {
    localStorage.setItem("beelot.music-enabled", "true");
    localStorage.setItem("beelot.theme", "comic");
    localStorage.setItem("beelot.color-scheme", "light");
    const playing: HTMLMediaElement[] = [];
    (window as unknown as { __playing: HTMLMediaElement[] }).__playing = playing;
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function () {
      if (!playing.includes(this)) playing.push(this);
      return play.call(this);
    };
  });
  await serveApi(page, { table: fixture("trick_under_review") });
  await page.goto(`/online/private/table/${TABLE_ID}`, { waitUntil: "networkidle" });
  // The browser refuses sound until a tap: tap the table, then wait for the set to play.
  await page.mouse.click(10, 10);
  await expect.poll(() => trackRequests, { timeout: 10_000 }).toBeGreaterThan(0);
  await expect
    .poll(() => page.evaluate(() => (window as unknown as { __playing: HTMLMediaElement[] }).__playing.some((a) => a.src.includes("/music/sets/") && a.currentTime > 0.3)), {
      timeout: 15_000
    })
    .toBe(true);
});
