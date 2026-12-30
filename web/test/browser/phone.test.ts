// A cheap phone on a bad signal: CPU six times slower and a slow 3G link.
import assert from "node:assert/strict";
import { appendFileSync, cpSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { launch, sleep } from "../../scripts/chromium.ts";
import { visit } from "../../scripts/phone.ts";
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

  // Picking another region saves its maps too.
  await browser.evaluate(`(() => { const r = document.getElementById("region"); r.value = "coquimbo"; r.dispatchEvent(new Event("change")); })()`);
  const kept = `caches.keys().then(async ([k]) => (await (await caches.open(k)).keys()).filter((r) => r.url.includes("/towns/coquimbo/")).length)`;
  const coquimbo = readdirSync(join(import.meta.dirname, "../../dist/towns/coquimbo")).length;
  // Asked now and then: counting the cache all the time slows the phone being measured.
  for (let i = 0; i < 30 && (await browser.evaluate<number>(kept)) < coquimbo; i++) await sleep(2000);
  assert.equal(await browser.evaluate<number>(kept), coquimbo);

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
  // So does one of the region picked while there was signal. A region never picked says its map is not there.
  const first = (region: string) =>
    browser.evaluate(`(() => { const r = document.getElementById("region"); r.value = "${region}"; r.dispatchEvent(new Event("change")); const s = document.getElementById("town"); s.selectedIndex = 1; s.dispatchEvent(new Event("change")); })()`);
  await first("coquimbo");
  await until("!document.getElementById('town-figure').hidden");
  await first("antofagasta");
  await until("document.getElementById('town-unsaved').checkVisibility() && document.getElementById('town-figure').hidden");

  assert.ok(words <= 5, `words took ${words} s`);
  assert.ok(map <= 20, `map took ${map} s`);
  assert.ok(kb <= 700, `${kb} kB`);
});

// scripts/phone.ts measures it, five times over, when the figures themselves are wanted.
test("whom to call and what to do are laid out within 3 s, with the script, without it and with no signal", async (t) => {
  for (const script of ["arrives", "never comes"] as const) {
    const v = await visit(script);
    for (const [when, shown] of [["first visit", v.first], ["second visit, no signal", v.offline]] as const) {
      if (!shown) continue;
      t.diagnostic(`script ${script}, ${when}: numbers ${shown.numbers.toFixed(1)} s, what to do ${shown.todo.toFixed(1)} s`);
      assert.ok(shown.numbers < 3 && shown.todo < 3, `script ${script}, ${when}: ${shown.numbers} s, ${shown.todo} s`);
    }
  }
});

// Static hosts let the browser keep a file for some minutes (GitHub Pages: ten).
test("a new version is saved from the server, not from what the browser still holds", async (t) => {
  const root = mkdtempSync(join(tmpdir(), "cauce-update-"));
  cpSync(join(import.meta.dirname, "../../dist"), root, { recursive: true });
  const site = await serve(root);
  const browser = await launch();
  t.after(async () => {
    await browser.close();
    site.close();
    rmSync(root, { recursive: true, force: true });
  });
  const until = async (expression: string) => {
    for (let i = 0; !(await browser.evaluate<boolean>(expression).catch(() => false)); i++) {
      assert.ok(i < 300, `never: ${expression}`);
      await sleep(100);
    }
  };
  await browser.send("Page.navigate", { url: site.url });
  await until("!!navigator.serviceWorker.controller");

  appendFileSync(join(root, "index.html"), "<!-- next version -->");
  const sw = join(root, "sw.js");
  writeFileSync(sw, readFileSync(sw, "utf8").replace(/cauce-[0-9a-f]{12}/, "cauce-next"));
  await browser.evaluate("navigator.serviceWorker.getRegistration().then((r) => r.update())");
  await until("caches.keys().then((keys) => keys.join() === 'cauce-next')");
  const saved = await browser.evaluate<string>("caches.match('./').then((r) => r.text())");
  assert.ok(saved.includes("next version"), "the page saved is the one of the version before");
});
