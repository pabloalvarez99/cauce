// A cheap phone on a bad signal: CPU six times slower and a slow 3G link.
import assert from "node:assert/strict";
import { join } from "node:path";
import { test } from "node:test";
import { launch, sleep } from "../../scripts/chromium.ts";
import { serve } from "./serve.ts";

const LINK = { latencyMs: 400, bytesPerSecond: 50_000 };

test("the first visit is light enough and the page then opens with no signal", async (t) => {
  const site = await serve(join(import.meta.dirname, "../../dist"), LINK);
  const browser = await launch();
  t.after(async () => {
    await browser.close();
    site.close();
  });
  await browser.send("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 2, mobile: true });
  await browser.send("Emulation.setCPUThrottlingRate", { rate: 6 });

  const start = Date.now();
  const until = async (expression: string) => {
    while (!(await browser.evaluate<boolean>(expression).catch(() => false))) {
      assert.ok(Date.now() - start < 120_000, `never: ${expression}`);
      await sleep(100);
    }
    return (Date.now() - start) / 1000;
  };
  await browser.send("Page.navigate", { url: site.url });
  // Words first: the warning and what to do next to a ravine.
  const words = await until("!!document.querySelector('#ravine li')?.textContent");
  const map = await until("!!document.getElementById('title')?.textContent");
  const saved = await until("!!navigator.serviceWorker.controller");
  const kb = site.sent() / 1000;
  t.diagnostic(`words ${words.toFixed(1)} s, map ${map.toFixed(1)} s, saved for offline ${saved.toFixed(1)} s, ${kb.toFixed(0)} kB`);

  site.close();
  // Without the browser's own cache, only what the service worker saved is left.
  await browser.send("Network.enable");
  await browser.send("Network.setCacheDisabled", { cacheDisabled: true });
  await browser.send("Page.reload", { ignoreCache: false });
  await sleep(500);
  await until("!!document.getElementById('title')?.textContent && !document.getElementById('dam-lift').disabled");
  // A town never looked at while there was signal still has its map.
  await browser.evaluate(`(() => { const s = document.getElementById("town"); s.value = "near:CHAÑARAL"; s.dispatchEvent(new Event("change")); })()`);
  await until("!document.getElementById('town-figure').hidden");

  assert.ok(words <= 5, `words took ${words} s`);
  assert.ok(map <= 20, `map took ${map} s`);
  assert.ok(kb <= 700, `${kb} kB`);
});
