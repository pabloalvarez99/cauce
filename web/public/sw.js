// Replaced at build time (vite.config.ts) with the list of files of that build.
const VERSION = "__VERSION__";
const FILES = __FILES__;

// Town maps kept one by one; one that cannot be had now is asked for again another time.
const save = (urls) =>
  caches.open(VERSION).then((c) => Promise.all(urls.map((url) => c.match(url).then((hit) => hit ?? c.add(url).catch(() => {})))));
// The maps a person had saved stay saved when the page is updated.
const saved = async () => {
  const old = (await caches.keys()).filter((k) => k.startsWith("cauce-") && k !== VERSION);
  const requests = await Promise.all(old.map((k) => caches.open(k).then((c) => c.keys())));
  return requests.flat().map((r) => r.url).filter((url) => url.includes("/towns/"));
};
addEventListener("install", (e) => {
  e.waitUntil(caches.open(VERSION).then((c) => c.addAll(FILES)).then(saved).then(save).then(() => skipWaiting()));
});
addEventListener("message", (e) => {
  if (e.data?.save) e.waitUntil(save(e.data.save));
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
