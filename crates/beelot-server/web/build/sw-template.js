// Offline shell (US-073), written by the build (build/service-worker.ts) with the list of files it produced.
// After a first visit the page, its script, styles and fonts are kept, so the rules and the tutorial open without a
// connection. Games and accounts live behind /api/, which is never cached; the music is streamed and not kept.
//
// Every file is asked from the server again every time (revalidated, so an unchanged file costs a 304: the server tags each
// with a hash of its content), and the copy kept here is only the fallback when offline. A new version is seen on the next
// load, and never a new page with old scripts. The cache's name changes with the content of the files, so a new build throws
// the old copies away.
const CACHE = "__CACHE__";
const FILES = __FILES__;
// Addresses the server redirects (US-268): asked from the network only, never kept and never answered with the kept app.
const REDIRECTS = __REDIRECTS__;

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
  if (request.mode === "navigate" && REDIRECTS.includes(url.pathname)) return event.respondWith(fetch(request));
  if (request.mode === "navigate") event.respondWith(networkFirst(request, "/"));
  else event.respondWith(networkFirst(request));
});
