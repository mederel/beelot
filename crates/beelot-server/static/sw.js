// Offline shell (US-073), written by the build (build/service-worker.ts) with the list of files it produced.
// After a first visit the page, its script, styles and fonts are kept, so the rules and the tutorial open without a
// connection. Games and accounts live behind /api/, which is never cached; the music is streamed and not kept.
//
// Every file is asked from the server again every time (revalidated, so an unchanged file costs a 304: the server tags each
// with a hash of its content), and the copy kept here is only the fallback when offline. A new version is seen on the next
// load, and never a new page with old scripts. The cache's name changes with the content of the files, so a new build throws
// the old copies away.
const CACHE = "beelot-shell-877c46d3facb";
const FILES = [
  "/",
  "/apple-touch-icon.png",
  "/assets/Avatar.js",
  "/assets/Bee.js",
  "/assets/Button.js",
  "/assets/CardBack.js",
  "/assets/Crew.js",
  "/assets/HandReplay.js",
  "/assets/Icon.js",
  "/assets/Leaderboard.js",
  "/assets/PlayingCard.js",
  "/assets/Privacy.js",
  "/assets/ProgressTabs.js",
  "/assets/Public.js",
  "/assets/Segmented.js",
  "/assets/Settings.js",
  "/assets/Sheet.js",
  "/assets/SignInPanel.js",
  "/assets/Stats.js",
  "/assets/Suit.js",
  "/assets/SuitText.js",
  "/assets/TableView.js",
  "/assets/Tutorial.js",
  "/assets/account.svelte.js",
  "/assets/app.js",
  "/assets/ar.js",
  "/assets/arrow-right.js",
  "/assets/avatar-art.js",
  "/assets/bg.js",
  "/assets/bricolage-grotesque-latin-ext-wght-normal.woff2",
  "/assets/bricolage-grotesque-latin-wght-normal.woff2",
  "/assets/calendar-days.js",
  "/assets/check.js",
  "/assets/chevron-right.js",
  "/assets/client.js",
  "/assets/csrf.js",
  "/assets/de.js",
  "/assets/differenzler.js",
  "/assets/el.js",
  "/assets/fr.js",
  "/assets/geist-latin-ext-wght-normal.woff2",
  "/assets/geist-latin-wght-normal.woff2",
  "/assets/globe.js",
  "/assets/hr.js",
  "/assets/hy.js",
  "/assets/it.js",
  "/assets/keepInView.js",
  "/assets/motion.js",
  "/assets/nl.js",
  "/assets/notices.svelte.js",
  "/assets/noto-sans-arabic-arabic-wght-normal.woff2",
  "/assets/noto-sans-armenian-armenian-wght-normal.woff2",
  "/assets/noto-sans-greek-wght-normal.woff2",
  "/assets/router.svelte.js",
  "/assets/small.js",
  "/assets/style.css",
  "/assets/telemetry.js",
  "/assets/trophy.js",
  "/assets/user-plus.js",
  "/assets/x.js",
  "/favicon.svg",
  "/icon-192.png",
  "/icon-512.png",
  "/icon-maskable-512.png",
  "/landing.css",
  "/manifest.webmanifest",
  "/privacy-policy.json"
];

function cacheable(url, method, origin) {
  return method === "GET" && url.origin === origin && !url.pathname.startsWith("/api/") && !url.pathname.startsWith("/music/");
}

// The landing pages (US-227: /fr, /nl, ...) are the server's, not the app's: a navigation is kept as the app ("/"), so one of
// them would take the app's place offline. No page of the app is a single two-letter segment.
function landingPage(url) {
  return /^\/[a-z]{2}$/.test(url.pathname);
}

async function precache() {
  const cache = await caches.open(CACHE);
  await Promise.all(
    FILES.map(async (path) => {
      try {
        const response = await fetch(path, { cache: "reload" });
        if (response.ok) await cache.put(path, response);
      } catch (_) {
        // A file that cannot be fetched now is fetched again on its next use.
      }
    })
  );
}

// The server's answer, asked again every time; the kept copy only when there is no connection.
async function networkFirst(request, key = request) {
  const cache = await caches.open(CACHE);
  try {
    const response = await fetch(request, { cache: "no-cache" });
    if (response.ok) cache.put(key, response.clone());
    return response;
  } catch (_) {
    return (await cache.match(key)) ?? Response.error();
  }
}

self.addEventListener("install", (event) => event.waitUntil(precache().then(() => self.skipWaiting())));
self.addEventListener("activate", (event) =>
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key))))
      .then(() => self.clients.claim())
  )
);
self.addEventListener("fetch", (event) => {
  const { request } = event;
  const url = new URL(request.url);
  if (!cacheable(url, request.method, self.location.origin)) return;
  if (request.mode === "navigate" && landingPage(url)) return;
  if (request.mode === "navigate") event.respondWith(networkFirst(request, "/"));
  else event.respondWith(networkFirst(request));
});
