// How long a cheap phone on a bad signal takes to show whom to call and what to do, and what
// the visit weighs. CPU six times slower, 400 kbit/s, 400 ms before each answer, nothing cached.
// npm run build && node scripts/phone.ts [runs]
import { loadavg } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { serve } from "../test/browser/serve.ts";
import { launch, sleep, type Browser } from "./chromium.ts";

const DIST = join(import.meta.dirname, "../dist");
const LINK = { latencyMs: 400, bytesPerSecond: 50_000 };
const SCREEN = { width: 390, height: 844 };

// Runs in the page: the first frame in which each is laid out. No frame is drawn until the
// stylesheet is here, so these are times at which a person could read it.
const WATCH = `{
  const at = (window.shown = {});
  const there = (q) => (document.querySelector(q)?.getBoundingClientRect().height ?? 0) > 0;
  const tick = () => {
    if (!at.numbers && [131, 132, 133].every((n) => there('#sos a[href="tel:' + n + '"]'))) at.numbers = performance.now();
    if (!at.todo && there('#do .todo a[href="tel:133"]')) at.todo = performance.now();
    if (!at.numbers || !at.todo) requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}`;

export interface Shown {
  /** Seconds from asking for the page. */
  numbers: number;
  todo: number;
}

async function until(browser: Browser, expression: string): Promise<void> {
  const start = Date.now();
  while (!(await browser.evaluate<boolean>(expression).catch(() => false))) {
    if (Date.now() - start > 120_000) throw new Error(`never: ${expression}`);
    await sleep(100);
  }
}

const shown = async (browser: Browser): Promise<Shown> => {
  await until(browser, "!!(window.shown?.numbers && window.shown.todo)");
  const at = await browser.evaluate<Shown>("window.shown");
  return { numbers: at.numbers / 1000, todo: at.todo / 1000 };
};

/** A first visit and, when the page's script arrives, a second one with no signal. */
export async function visit(script: "arrives" | "never comes") {
  const site = await serve(DIST, LINK);
  const browser = await launch();
  try {
    await browser.send("Emulation.setDeviceMetricsOverride", { ...SCREEN, deviceScaleFactor: 2, mobile: true });
    await browser.send("Emulation.setCPUThrottlingRate", { rate: 6 });
    await browser.send("Page.enable");
    await browser.send("Network.enable");
    if (script === "never comes") await browser.send("Network.setBlockedURLs", { urls: ["*/assets/index-*.js"] });
    await browser.send("Page.addScriptToEvaluateOnNewDocument", { source: WATCH });
    await browser.send("Page.navigate", { url: site.url });
    const first = await shown(browser);
    // Whether the script ran is what tells the two cases apart.
    const ran = () => browser.evaluate<boolean>("!!document.getElementById('title')?.textContent");
    // Screens the reader has to go down to reach what to do, for lack of a link.
    const screens = await browser.evaluate<number>("(document.getElementById('do').getBoundingClientRect().top + scrollY) / innerHeight");
    if (script === "never comes") {
      await sleep(1000);
      if (await ran()) throw new Error("the script arrived");
      return { first, screens, bytes: site.sent(), files: site.files(), offline: undefined };
    }
    // Done when the page is kept for later and nothing more is being sent.
    await until(browser, "!!document.getElementById('title')?.textContent && !!navigator.serviceWorker.controller");
    for (let sent = -1; sent !== site.sent(); ) {
      sent = site.sent();
      await sleep(3000);
    }
    const bytes = site.sent();
    const files = [...site.files()];
    site.close();
    await browser.send("Network.setCacheDisabled", { cacheDisabled: true });
    await browser.evaluate("window.shown = null");
    await browser.send("Page.reload");
    await until(browser, "performance.getEntriesByType('navigation')[0].workerStart > 0 && !!document.getElementById('title')?.textContent");
    const offline = await shown(browser);
    return { first, screens, bytes, files, offline };
  } finally {
    await browser.close();
    site.close();
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const runs = Number(process.argv[2] ?? 5);
  const rows = new Map<string, number[]>();
  const note = (name: string, value: number) => rows.set(name, [...(rows.get(name) ?? []), value]);
  let files: [string, number][] = [];
  for (let run = 1; run <= runs; run++) {
    for (const script of ["arrives", "never comes"] as const) {
      const v = await visit(script);
      note(`script ${script}: numbers, s`, v.first.numbers);
      note(`script ${script}: what to do, s`, v.first.todo);
      note(`script ${script}: first visit, kB`, v.bytes / 1000);
      if (!v.offline) note("what to do starts, screens down", v.screens);
      if (v.offline) {
        note("second visit, no signal: numbers, s", v.offline.numbers);
        note("second visit, no signal: what to do, s", v.offline.todo);
      } else files = v.files;
      console.error(`run ${run}, script ${script}: ${v.first.todo.toFixed(2)} s, load ${loadavg()[0]!.toFixed(0)}`);
    }
  }
  console.log(`${runs} runs each, median (min to max)`);
  for (const [name, values] of rows) {
    const sorted = values.sort((a, b) => a - b);
    const median = (sorted[(runs - 1) >> 1]! + sorted[runs >> 1]!) / 2;
    console.log(`${name}\t${median.toFixed(2)} (${sorted[0]!.toFixed(2)} to ${sorted.at(-1)!.toFixed(2)})`);
  }
  console.log("asked for before the script could arrive:", files.map(([path, bytes]) => `${path} ${(bytes / 1000).toFixed(1)} kB`).join(", "));
}
