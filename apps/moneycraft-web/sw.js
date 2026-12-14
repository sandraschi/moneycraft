// MoneyCraft service worker: keeps the app shell (html, wasm, js, icons) available offline.
// Same-origin GET requests only. Market feed calls go to other origins and are never touched.
// Bump CACHE when this file's logic changes so old caches are dropped.
const CACHE = "moneycraft-shell-v1";

self.addEventListener("install", () => {
  self.skipWaiting();
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      const keys = await caches.keys();
      await Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k)));
      await self.clients.claim();
    })()
  );
});

self.addEventListener("fetch", (event) => {
  const req = event.request;
  if (req.method !== "GET") return;
  const url = new URL(req.url);
  if (url.origin !== self.location.origin) return;

  if (req.mode === "navigate") {
    // Network first so a new build shows up; fall back to the cached shell offline.
    event.respondWith(
      (async () => {
        const cache = await caches.open(CACHE);
        try {
          const fresh = await fetch(req);
          if (fresh.ok) cache.put("./", fresh.clone());
          return fresh;
        } catch (_) {
          const cached = (await cache.match("./")) || (await cache.match(req));
          return cached || Response.error();
        }
      })()
    );
    return;
  }

  // Hashed build assets: cache first, refresh in the background.
  event.respondWith(
    (async () => {
      const cache = await caches.open(CACHE);
      const cached = await cache.match(req);
      const refresh = fetch(req)
        .then((res) => {
          if (res.ok) cache.put(req, res.clone());
          return res;
        })
        .catch(() => null);
      return cached || (await refresh) || Response.error();
    })()
  );
});
