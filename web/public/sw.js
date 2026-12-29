// Replaced at build time (vite.config.ts) with the list of files of that build.
const VERSION = "__VERSION__";
const FILES = __FILES__;

addEventListener("install", (e) => {
  e.waitUntil(caches.open(VERSION).then((c) => c.addAll(FILES)).then(() => skipWaiting()));
});
addEventListener("activate", (e) => {
  e.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k.startsWith("cauce-") && k !== VERSION).map((k) => caches.delete(k))))
      .then(() => clients.claim()),
  );
});
addEventListener("fetch", (e) => {
  if (e.request.method !== "GET") return;
  e.respondWith(caches.match(e.request, { ignoreSearch: true }).then((hit) => hit ?? fetch(e.request)));
});
