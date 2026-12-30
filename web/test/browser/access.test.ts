// The built page with a keyboard, a screen reader's view of it, and large text.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { launch, sleep, type Browser } from "../../scripts/chromium.ts";
import { strings } from "../../src/i18n.ts";
import { DIST } from "./fixture.ts";
import { serve } from "./serve.ts";

let browser: Browser;
let site: Awaited<ReturnType<typeof serve>>;
const errors: string[] = [];

async function open(width: number, scheme = "light"): Promise<void> {
  await browser.send("Emulation.setDeviceMetricsOverride", { width, height: 800, deviceScaleFactor: 1, mobile: true });
  await browser.send("Emulation.setEmulatedMedia", {
    features: [{ name: "prefers-color-scheme", value: scheme }, { name: "prefers-reduced-motion", value: "reduce" }],
  });
  await browser.send("Page.navigate", { url: site.url });
  for (let i = 0; i < 100; i++) {
    await sleep(100);
    if (await browser.evaluate("!!document.getElementById('title')?.textContent && !document.getElementById('dam-lift').disabled")) return;
  }
  throw new Error("the page did not finish loading");
}

before(async () => {
  site = await serve(join(import.meta.dirname, "../../dist"));
  browser = await launch();
  browser.on((method, params) => {
    if (method === "Runtime.exceptionThrown") errors.push(params.exceptionDetails.text);
  });
});
after(async () => {
  await browser.close();
  site.close();
});

test("Tab reaches every visible control, each with a name and a visible focus", async () => {
  await open(390);
  const expected = await browser.evaluate<number>(
    `[...document.querySelectorAll('a[href],button,input,summary')].filter((e) => e.checkVisibility() && !e.disabled).length`,
  );
  const seen = new Set<string>();
  for (let i = 0; i < expected; i++) {
    for (const type of ["rawKeyDown", "keyUp"]) {
      await browser.send("Input.dispatchKeyEvent", { type, key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 });
    }
    const at = await browser.evaluate<{ id: string; ring: boolean }>(`(() => {
      const e = document.activeElement;
      const s = getComputedStyle(e);
      // Two links may point at the same page: tell them apart by their place in the document.
      const nth = [...document.querySelectorAll('a[href],button,input,summary')].indexOf(e);
      return { id: nth + ' ' + (e.id || e.getAttribute('href') || e.textContent.trim()), ring: s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) >= 2 };
    })()`);
    assert.ok(at.ring, `no visible focus on ${at.id}`);
    seen.add(at.id);
  }
  assert.equal(seen.size, expected, `Tab visited ${[...seen].join(", ")}`);

  await browser.send("Accessibility.enable");
  const { nodes } = await browser.send("Accessibility.getFullAXTree");
  const unnamed = nodes.filter(
    (n: any) => !n.ignored && ["button", "link", "slider", "checkbox", "image", "DisclosureTriangle"].includes(n.role.value) && !n.name?.value,
  );
  assert.deepEqual(unnamed.map((n: any) => n.role.value), []);
  // A slider must say its value in words, not the position of the handle.
  const sliders = nodes.filter((n: any) => !n.ignored && n.role.value === "slider");
  assert.ok(sliders.length >= 3);
  for (const n of sliders) {
    const text = n.properties.find((p: any) => p.name === "valuetext")?.value.value;
    assert.ok(text, `slider "${n.name.value}" reads only ${n.value?.value}`);
  }
});

test("redrawing keeps the reader's place in a list", async () => {
  await open(390);
  const kept = await browser.evaluate<boolean>(`(async () => {
    const link = document.querySelector('#sources a');
    link.closest('details').open = true;
    link.focus();
    dispatchEvent(new Event('resize'));
    await new Promise(requestAnimationFrame);
    return document.activeElement === link;
  })()`);
  assert.ok(kept);
});

test("text at twice the size on a narrow phone needs no sideways scroll", async () => {
  for (const scheme of ["light", "dark"]) {
    await open(320, scheme);
    const wide = await browser.evaluate<string[]>(`(async () => {
      document.documentElement.style.fontSize = '200%';
      document.querySelectorAll('details').forEach((d) => (d.open = true));
      dispatchEvent(new Event('resize'));
      await new Promise((r) => setTimeout(r, 200));
      const limit = document.documentElement.clientWidth + 1;
      return [...document.querySelectorAll('body *')]
        .filter((e) => e.checkVisibility() && !e.closest('.sr') && e.getBoundingClientRect().right > limit)
        .map((e) => e.tagName + '#' + e.id + '.' + e.className);
    })()`);
    assert.deepEqual(wide, []);
  }
});

// A phone's own font may be narrow enough to hide an overflow that another reader gets.
test("large text with a wide font needs no sideways scroll, in both languages and for every town", async () => {
  await open(320);
  const seen = await browser.evaluate<{ font: number; alphabet: number; screens: number; wide: string[] }>(`(async () => {
    const style = document.createElement("style");
    style.textContent = '* { font-family: "DejaVu Sans", Verdana, monospace !important }';
    document.head.append(style);
    document.documentElement.style.fontSize = "200%";
    document.querySelectorAll("details").forEach((d) => (d.open = true));
    const probe = document.body.appendChild(document.createElement("span"));
    probe.style.cssText = "position:absolute;white-space:nowrap;font-size:100px";
    probe.textContent = "abcdefghijklmnopqrstuvwxyz";
    const alphabet = probe.offsetWidth;
    probe.remove();
    const town = document.getElementById("town");
    const wide = new Set();
    let screens = 0;
    for (let language = 0; language < 2; language++) {
      for (const value of [...town.options].map((o) => o.value).filter(Boolean)) {
        town.value = value;
        town.dispatchEvent(new Event("change"));
        dispatchEvent(new Event("resize"));
        await new Promise(requestAnimationFrame);
        const limit = document.documentElement.clientWidth + 1;
        for (const e of document.querySelectorAll("body *")) {
          if (e.checkVisibility() && !e.closest(".sr") && e.getBoundingClientRect().right > limit) {
            wide.add(document.documentElement.lang + " " + e.tagName + "#" + e.id + "." + e.className);
          }
        }
        screens++;
      }
      document.getElementById("lang").click();
    }
    return { font: parseFloat(getComputedStyle(document.documentElement).fontSize), alphabet, screens, wide: [...wide] };
  })()`);
  // Without these three the run would prove nothing.
  assert.equal(seen.font, 32);
  assert.ok(seen.alphabet >= 1400, `no wide font here: the alphabet is ${seen.alphabet} px at 100 px`);
  assert.ok(seen.screens >= 20, `${seen.screens} screens`);
  assert.deepEqual(seen.wide, []);
});

test("text keeps AA contrast on paper, light and dark", async () => {
  for (const scheme of ["light", "dark"]) {
    await open(390, scheme);
    const low = await browser.evaluate<string[]>(`(() => {
      const light = (c) => {
        const [r, g, b] = c.match(/[\\d.]+/g).slice(0, 3).map((v) => v / 255).map((v) => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
      };
      const paper = light(getComputedStyle(document.body).backgroundColor);
      return [...document.querySelectorAll('body *')]
        .filter((e) => e.checkVisibility() && [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim()))
        .map((e) => [e, light(getComputedStyle(e).color)])
        .filter(([, l]) => (Math.max(l, paper) + 0.05) / (Math.min(l, paper) + 0.05) < 4.5)
        .map(([e]) => e.tagName + '#' + e.id);
    })()`);
    assert.deepEqual(low, [], scheme);
  }
  assert.deepEqual(errors, []);
});

// On a bad signal the script can take long, or never come.
test("without the script the page still says whom to call and what to do", async (t) => {
  const site = await serve(DIST);
  const browser = await launch();
  t.after(async () => {
    await browser.close();
    site.close();
  });
  // The styles come in the page itself, with no second request to wait for.
  const page = await (await fetch(site.url)).text();
  assert.ok(page.includes("<style>") && !page.includes('rel="stylesheet"'));
  // Scripts allowed but the page's own never arriving: there <noscript> shows nothing.
  await browser.send("Network.enable", {});
  await browser.send("Network.setBlockedURLs", { urls: ["*.js"] });
  await browser.send("Page.navigate", { url: site.url });
  await sleep(2000);
  const waiting = await browser.evaluate<string>("document.body.innerText");
  assert.equal(await browser.evaluate("document.getElementById('title').textContent"), "", "the script did arrive");
  for (const key of ["unsure", "noCross", "do2", "do3", "do6", "doStuck"] as const) {
    for (const lang of ["es", "en"] as const) assert.ok(waiting.includes(strings[lang][key]), `${lang}.${key}, script on its way`);
  }
  // An empty list of towns, or nothing under «what happened before», is not being safe.
  const unloaded = () =>
    browser.evaluate<string[]>(`[document.getElementById("towns"), document.getElementById("before").nextElementSibling].map((e) => e.innerText)`);
  const notLoaded = [
    "Esta parte todavía no se carga. Eso no significa que estés a salvo.",
    "This part has not loaded yet. That does not mean you are safe.",
  ];
  const lacking = (parts: string[]) => parts.flatMap((part, i) => notLoaded.filter((text) => !part.includes(text)).map((text) => `${i}: ${text}`));
  assert.deepEqual(lacking(await unloaded()), [], "script on its way");
  await browser.send("Network.setBlockedURLs", { urls: [] });
  await browser.send("Emulation.setScriptExecutionDisabled", { value: true });
  await browser.send("Page.navigate", { url: site.url });
  await sleep(2000);
  // innerText holds only what is shown. Evaluating from outside still works.
  const shown = await browser.evaluate<string>("document.body.innerText");
  assert.deepEqual(lacking(await unloaded()), [], "without scripts");
  const s = strings.es;
  const e = strings.en;
  const flood = ["floodShort", "floodAny", "floodNight", "floodRead", "floodAgain", "unsure", "noCross", "do2", "do3", "do6", "doStuck"] as const;
  for (const text of [s.past, s.official, s.stayWeather, s.sign1, s.do1, s.do2, s.do3, s.do4, s.do5, s.do6, s.toRavine, e.signsTitle, e.sign1, e.sign2, e.sign3, e.sign4, e.sign5, ...flood.flatMap((k) => [s[k], e[k]])]) {
    assert.ok(shown.includes(text), text);
  }
  // What to do is in the file as built, three times in Spanish and once in English, with nothing left empty.
  assert.deepEqual(await browser.evaluate(`[document.querySelectorAll(".todo").length,
    [...document.querySelectorAll(".todo *:not(noscript), #numbers, #numbers *")].filter((e) => !e.textContent.trim()).map((e) => e.outerHTML)]`), [4, []]);
  // It says what still works, and no longer that nothing does.
  for (const text of ["Sin JavaScript se leen «Qué hacer» y los teléfonos.", "No funcionan el mapa, las horas ni la lista de poblados.", "Without JavaScript you can read what to do and the phone numbers.", "The map, the hours and the list of towns do not work.", "https://senapred.cl"]) {
    assert.ok(shown.includes(text), text);
  }
  assert.ok(!shown.includes("necesita JavaScript"));
  assert.deepEqual(await browser.evaluate("[document.getElementById('town').options.length <= 1, document.getElementById('hour').textContent]"), [true, ""]);
  const calls = await browser.evaluate<string[]>(`[...document.querySelectorAll("#sos a")].filter((a) => a.offsetHeight).map((a) => a.getAttribute("href"))`);
  for (const number of ["131", "132", "133"]) assert.ok(calls.includes(`tel:${number}`), number);
});

// The first link goes straight to what to do, so the warning that no rain is needed has to
// come before it, and what the link jumps over has to be within reach at the end.
test("one tap leads to what to do, past no warning, at 320 px and twice the text size", async (t) => {
  const site = await serve(DIST);
  const browser = await launch();
  t.after(async () => {
    await browser.close();
    site.close();
  });
  await browser.send("Emulation.setDeviceMetricsOverride", { width: 320, height: 568, deviceScaleFactor: 1, mobile: true });
  await browser.send("Network.enable", {});
  await browser.send("Network.setCacheDisabled", { cacheDisabled: true });
  await browser.send("Network.setBypassServiceWorker", { bypass: true });
  const lacking = async (id: string, lang: "es" | "en") => {
    const said = await browser.evaluate<string>(`document.getElementById("${id}").innerText.replace(/\\s+/g, " ")`);
    const read = ["floodAny", "floodNight", "notAgain", "do5", "do6", "stayWeather", "stayAlerts", "signsTitle", "sign1", "sign2", "sign3", "sign4", "sign5"] as const;
    return read.filter((key) => !said.includes(strings[lang][key]));
  };
  for (const [script, lang] of [["held", "es"], ["run", "es"], ["run", "en"]] as const) {
    for (const size of ["100%", "200%"]) {
      const at = `script ${script}, ${lang}, ${size}`;
      await browser.send("Network.setBlockedURLs", { urls: script === "held" ? ["*.js"] : [] });
      await browser.send("Page.navigate", { url: "about:blank" });
      await browser.send("Page.navigate", { url: site.url });
      await sleep(script === "held" ? 1000 : 2000);
      if (script === "run") await browser.evaluate(`document.documentElement.lang.startsWith("${lang}") || document.getElementById("lang").click()`);
      await browser.evaluate(`document.documentElement.style.fontSize = "${size}"`);
      const seen = await browser.evaluate<{ said: string; href: string; above: number; top: number; bottom: number }>(`(() => {
        scrollTo(0, 0);
        const warned = document.querySelector('.warning [data-t="floodShort"]');
        const link = document.querySelector('.warning [data-t="toRavine"]');
        // The screen on which the whole link first shows, coming down the page.
        scrollTo(0, Math.max(0, link.getBoundingClientRect().bottom - innerHeight));
        const w = warned.getBoundingClientRect(), l = link.getBoundingClientRect();
        return { said: warned.textContent, href: link.getAttribute("href"), above: l.top - w.bottom, top: w.top, bottom: l.bottom + scrollY };
      })()`);
      assert.equal(seen.said, strings[lang].floodShort, at);
      assert.equal(seen.href, "#do", at);
      assert.ok(seen.above >= 0 && seen.above < 20, `${at}: ${seen.above} px between the warning and the link`);
      assert.ok(seen.top >= 0, `${at}: the warning starts ${-seen.top} px above the screen that shows the link`);
      // At the usual size both are on the first screen. At twice the size neither fits there.
      if (size === "100%") assert.ok(seen.bottom <= 568, `${at}: the link ends at ${seen.bottom} px`);
      const landed = await browser.evaluate<[number, string]>(`(() => {
        document.querySelector('.warning [data-t="toRavine"]').click();
        const back = document.querySelector('#do > .todo ~ p a');
        return [document.querySelector('#do .todo-head').getBoundingClientRect().top, back?.getAttribute("href") + " " + back?.textContent];
      })()`);
      assert.ok(landed[0] > -1 && landed[0] < 100, `${at}: what to do starts at ${landed[0]} px`);
      assert.equal(landed[1], `#ravine ${strings[lang].toSigns}`, at);
      assert.deepEqual(await lacking("do", lang), [], at);
    }
  }
  // Before the script, a reader of English has the guide in English, with the same way back.
  await browser.send("Network.setBlockedURLs", { urls: ["*.js"] });
  await browser.send("Page.navigate", { url: "about:blank" });
  await browser.send("Page.navigate", { url: site.url });
  await sleep(1000);
  await browser.evaluate("document.querySelector('#do-en > .todo ~ p a').click()");
  const signs = await browser.evaluate<[string, number, string]>(`[document.querySelector('#do-en > .todo ~ p a').textContent,
    document.getElementById("signs-en").getBoundingClientRect().top, document.getElementById("signs-en").innerText]`);
  assert.equal(signs[0], strings.en.toSigns);
  assert.ok(signs[1] > -1 && signs[1] < 100, `the signs in English start at ${signs[1]} px`);
  for (const key of ["signsTitle", "sign1", "sign2", "sign3", "sign4", "sign5", "floodNight"] as const) assert.ok(signs[2].includes(strings.en[key]), key);
  assert.deepEqual(await lacking("do-en", "en"), []);
  // With the script in English the block as written is gone: a link to it still leads to the signs.
  await browser.send("Network.setBlockedURLs", { urls: [] });
  await browser.evaluate(`localStorage.setItem("cauce-lang", "en")`);
  await browser.send("Page.navigate", { url: "about:blank" });
  await browser.send("Page.navigate", { url: `${site.url}#signs-en` });
  await sleep(2000);
  const [hash, at] = await browser.evaluate<[string, number]>(`[location.hash, document.getElementById("signs").getBoundingClientRect().top]`);
  assert.equal(hash, "#signs");
  assert.ok(at > -1 && at < 100, `the signs start at ${at} px`);
});

/** Processes whose command line names a file under `folder`. */
const alive = (folder: string) =>
  execFileSync("ps", ["-A", "-ww", "-o", "args="], { encoding: "utf8", maxBuffer: 16e6 }).split("\n").filter((line) => line.includes(folder + "/")).length;

// Windows has no SIGTERM to catch and no `ps`.
const skip = process.platform === "win32" && "POSIX processes only";
for (const [how, end, signal] of [
  ["a script that exits without closing", "process.exit(0)", undefined],
  ["a script that throws", "throw new Error('on purpose')", undefined],
  ["a script stopped with SIGTERM", "setInterval(() => {}, 1000)", "SIGTERM"],
  ["a script stopped with SIGINT", "setInterval(() => {}, 1000)", "SIGINT"],
] as const) {
  test(`no browser is left by ${how}`, { timeout: 60_000, skip }, async () => {
    const folder = mkdtempSync(join(tmpdir(), "orphan-"));
    const code = `const { launch } = await import(${JSON.stringify(new URL("../../scripts/chromium.ts", import.meta.url).href)});
      await launch();
      console.log("ready");
      ${signal ? end : `process.stdin.once("data", () => { ${end}; });`}`;
    const child = spawn(process.execPath, ["--experimental-strip-types", "--input-type=module", "-e", code], { env: { ...process.env, TMPDIR: folder }, stdio: ["pipe", "pipe", "ignore"] });
    const gone = new Promise((resolve) => child.once("exit", resolve));
    await Promise.race([new Promise((resolve) => child.stdout!.once("data", resolve)), gone]);
    const seen = alive(folder);
    if (signal) child.kill(signal);
    else child.stdin!.write("go\n");
    await gone;
    for (let i = 0; i < 100 && alive(folder); i++) await new Promise((resolve) => setTimeout(resolve, 100));
    const left = alive(folder);
    rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
    assert.ok(seen > 0, "the browser was never seen, so finding none would prove nothing");
    assert.equal(left, 0);
  });
}

// On a bad signal the script lands while somebody is already reading what was written.
test("the script arriving does not take away what is being read, in English or in Spanish", async (t) => {
  const site = await serve(DIST);
  const browser = await launch();
  t.after(async () => {
    await browser.close();
    site.close();
  });
  await browser.send("Emulation.setDeviceMetricsOverride", { width: 320, height: 640, deviceScaleFactor: 1, mobile: true });
  const held: string[] = [];
  browser.on((method, params) => {
    if (method === "Fetch.requestPaused") held.push(params.requestId);
  });
  // Or the second visit takes the script from what the first one kept, with nothing to hold.
  await browser.send("Network.enable", {});
  await browser.send("Network.setCacheDisabled", { cacheDisabled: true });
  await browser.send("Network.setBypassServiceWorker", { bypass: true });
  await browser.send("Page.enable");
  await browser.send("Fetch.enable", { patterns: [{ urlPattern: "*/assets/index-*.js" }] });
  const until = async (what: string, ok: () => boolean | Promise<boolean>) => {
    for (let i = 0; i < 100; i++) {
      if (await ok()) return;
      await sleep(100);
    }
    throw new Error(`never: ${what}`);
  };
  // The page as written, the script still on its way.
  const written = async (lang: string, size: string) => {
    await browser.send("Page.navigate", { url: "about:blank" });
    held.length = 0;
    const { identifier } = await browser.send("Page.addScriptToEvaluateOnNewDocument", { source: `localStorage.setItem("cauce-lang", "${lang}")` });
    await browser.send("Page.navigate", { url: site.url });
    await until("script asked for", () => held.length > 0);
    await until("page laid out", () => browser.evaluate("!!document.getElementById('do-en') && [...document.styleSheets].length > 0"));
    await browser.send("Page.removeScriptToEvaluateOnNewDocument", { identifier });
    await browser.evaluate(`document.documentElement.style.fontSize = "${size}"`);
  };
  const arrive = async (lang: string) => {
    await browser.send("Fetch.continueRequest", { requestId: held[0] });
    await until("script run", () => browser.evaluate("!!document.getElementById('title').textContent"));
    await sleep(300);
    assert.equal(await browser.evaluate("document.documentElement.lang.slice(0, 2)"), lang);
  };
  // Where each shown copy of a sentence is, from the top of the screen.
  const tops = (text: string) =>
    browser.evaluate<number[]>(`[...document.querySelectorAll("body p, body q, body span, body h3, body li")]
      .filter((e) => e.checkVisibility() && e.textContent.includes(${JSON.stringify(text)}))
      .map((e) => Math.round(e.getBoundingClientRect().top))`);
  // Puts the start of a sentence a little below the top of the screen, with the wheel: to the
  // browser only that says a person is reading, and it stops going back to the link's target.
  const scrollTo = async (within: string, text: string) => {
    const deltaY = await browser.evaluate<number>(`[...document.querySelectorAll('${within} p, ${within} q, ${within} li')].concat(...document.querySelectorAll('${within}'))
      .find((e) => e.textContent.includes(${JSON.stringify(text)})).getBoundingClientRect().top - 40`);
    await browser.send("Input.dispatchMouseEvent", { type: "mouseWheel", x: 160, y: 320, deltaX: 0, deltaY });
    await sleep(500);
  };
  const { es, en } = strings;
  for (const size of ["100%", "200%"]) {
    const reads = [
      { who: "English phone, on the guide", lang: "en", text: en.noCross, go: () => scrollTo("#do-en", en.noCross) },
      { who: "Spanish phone, on the English guide", lang: "es", text: en.noCross, go: () => scrollTo("#do-en", en.noCross) },
      { who: "Spanish phone, followed the link", lang: "es", text: en.doDown, go: () => browser.evaluate(`document.querySelector('a[href="#do-en"]').click()`) },
      { who: "English phone, on the English paragraph", lang: "en", text: en.floodAny, go: () => scrollTo("#ravine p.until-script", en.floodAny) },
      { who: "Spanish phone, on the English paragraph", lang: "es", text: en.floodAny, go: () => scrollTo("#ravine p.until-script", en.floodAny) },
      { who: "Spanish phone, from the English guide to its signs", lang: "es", text: en.sign1, go: async () => {
        await browser.evaluate(`document.querySelector('a[href="#do-en"]').click()`);
        await browser.evaluate(`document.querySelector('#do-en a[href="#signs-en"]').click()`);
      } },
      { who: "English phone, on the English signs", lang: "en", text: en.sign1, go: () => scrollTo("#signs-en", en.sign1) },
      { who: "English phone, on the night line under the English signs", lang: "en", text: en.floodNight, go: () => scrollTo("#signs-en", en.floodNight) },
      { who: "Spanish phone, on the Spanish guide", lang: "es", text: es.noCross, go: () => scrollTo("#do", es.noCross) },
      { who: "Spanish phone, one tap from the first screen", lang: "es", text: es.doDown, go: () => browser.evaluate(`document.querySelector('.warning a[href="#do"]').click()`) },
    ];
    for (const { who, lang, text, go } of reads) {
      await written(lang, size);
      await go();
      const before = (await tops(text)).filter((y) => y >= -2 && y < 640);
      assert.equal(before.length, 1, `${who} at ${size}: not on screen before the script`);
      await arrive(lang);
      const after = (await tops(text)).filter((y) => y >= -2 && y < 640);
      // Once, and where it was.
      assert.ok(after.length === 1 && Math.abs(after[0]! - before[0]!) <= 2, `${who} at ${size}: was at ${before[0]}, now at [${after}]`);
    }

    // A Spanish reader who is elsewhere gets no English in the way, and still has the way to it.
    await written("es", size);
    await arrive("es");
    assert.deepEqual([await tops(en.noCross), await tops(en.floodAny)], [[], []], size);
    await browser.evaluate(`document.querySelector('a[href="#do-en"]').click()`);
    assert.deepEqual([(await tops(en.noCross)).length, (await tops(en.floodAny)).length], [1, 2], `${size}, after the link`);

    // Changing the language while on the English leaves it on screen, said once.
    await written("es", size);
    await arrive("es");
    await browser.evaluate(`document.querySelector('a[href="#do-en"]').click()`);
    await scrollTo("#do-en", en.noCross);
    const before = (await tops(en.noCross))[0]!;
    await browser.evaluate(`document.getElementById("lang").click()`);
    const after = (await tops(en.noCross)).filter((y) => y >= -2 && y < 640);
    assert.ok(after.length === 1 && Math.abs(after[0]! - before) <= 2, `language changed at ${size}: was at ${before}, now at [${after}]`);
  }
});
