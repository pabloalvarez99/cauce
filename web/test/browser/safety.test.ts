// The texts that protect people are on screen, in both languages, on a phone and on a
// desktop, and no lower than what they warn about.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { launch, sleep, type Browser } from "../../scripts/chromium.ts";
import { DIST, halfUnseen, withWater } from "./fixture.ts";
import { SAFETY } from "./safety-texts.ts";
import { serve } from "./serve.ts";

let browser: Browser;
before(async () => {
  browser = await launch();
});
after(() => browser.close());

const SCREENS = { phone: { width: 390, height: 844, mobile: true }, desktop: { width: 1280, height: 800, mobile: false } };

async function open(url: string, screen: keyof typeof SCREENS): Promise<void> {
  await browser.send("Emulation.setDeviceMetricsOverride", { ...SCREENS[screen], deviceScaleFactor: 1 });
  await browser.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  await browser.send("Page.navigate", { url });
  for (let i = 0; i < 150; i++) {
    await sleep(100);
    const ready = "!!document.getElementById('title')?.textContent && !document.getElementById('dam-lift').disabled && !document.getElementById('status').textContent";
    if (await browser.evaluate(ready).catch(() => false)) return;
  }
  throw new Error("the page did not finish loading");
}

/** What is wrong with each text as the page stands. */
const inspect = (lang: "es" | "en", water: boolean) => {
  const wanted = SAFETY.filter((s) => !s.when || (s.when === "water") === water).map((s) => ({ what: s.what, text: s[lang], above: s.above, href: s.href?.[lang] }));
  return browser.evaluate<string[]>(`(() => {
    const flat = (e) => e.textContent.replace(/\\s+/g, " ").trim();
    const seen = (e) => {
      const r = e.getBoundingClientRect();
      return e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && r.width > 1 && r.height > 1 && r.left >= 0 && r.right <= innerWidth + 1;
    };
    return ${JSON.stringify(wanted)}.flatMap(({ what, text, above, href }) => {
      const holds = [...document.body.querySelectorAll(href ? "a" : "*")].filter(
        (e) => flat(e).includes(text) && (!href || e.getAttribute("href") === href));
      // The innermost elements that hold the whole text.
      const found = holds.filter((e) => !holds.some((other) => other !== e && e.contains(other)));
      if (!found.length) return [what + ": missing"];
      const shown = found.filter(seen);
      if (!shown.length) return [what + ": not visible"];
      const target = document.querySelector(above);
      if (!target || !seen(target)) return [what + ": nothing to compare with at " + above];
      const top = (e) => e.getBoundingClientRect().top;
      return shown.some((e) => top(e) <= top(target)) ? [] : [what + ": lower than " + above];
    });
  })()`);
};

for (const water of [false, true]) {
  test(`safety texts, ${water ? "with" : "without"} computed water`, async (t) => {
    const page = water ? await withWater() : undefined;
    const site = await serve(page?.root ?? DIST);
    t.after(() => {
      site.close();
      page?.remove();
    });
    for (const screen of ["phone", "desktop"] as const) {
      await open(site.url, screen);
      for (const lang of ["es", "en"] as const) {
        await browser.evaluate(`document.documentElement.lang.startsWith("${lang}") || document.getElementById("lang").click()`);
        assert.deepEqual(await inspect(lang, water), [], `${screen}, ${lang}`);
      }
    }
  });
}

test("the chosen language is remembered on this device", async (t) => {
  const site = await serve(DIST);
  t.after(() => site.close());
  await open(site.url, "phone");
  const lang = () => browser.evaluate<string>("document.documentElement.lang.slice(0, 2)");
  const other = (await lang()) === "es" ? "en" : "es";
  await browser.evaluate("document.getElementById('lang').click()");
  await open(site.url, "phone");
  assert.equal(await lang(), other);
});

test("where the satellite could not judge, the map does not look like clean ground", async (t) => {
  const page = halfUnseen();
  const site = await serve(page.root);
  t.after(() => {
    site.close();
    page.remove();
  });
  await open(site.url, "phone");
  // Share of 12 px squares with any ink, in each half, away from the border and its ticks.
  const [unseen, judged] = await browser.evaluate<number[]>(`(() => {
    const c = document.getElementById("chart");
    const { width: w, height: h } = c;
    const data = c.getContext("2d").getImageData(0, 0, w, h).data;
    return [[12, w / 2 - 12], [w / 2 + 12, w - 12]].map(([from, to]) => {
      let inked = 0, all = 0;
      for (let y = 12; y + 24 <= h; y += 12) for (let x = from; x + 12 <= to; x += 12) {
        all++;
        let ink = false;
        for (let v = y; v < y + 12; v++) for (let u = Math.ceil(x); u < x + 12; u++) ink ||= data[4 * (v * w + u) + 3] > 40;
        if (ink) inked++;
      }
      return inked / all;
    });
  })()`);
  assert.ok(unseen! > 0.99, `ink in ${unseen} of the unjudged half`);
  assert.ok(judged! < 0.2, `ink in ${judged} of the judged half`);
});
