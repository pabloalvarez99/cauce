// The texts that protect people are on screen, in both languages, on a phone and on a
// desktop, and no lower than what they warn about.
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { launch, sleep, type Browser } from "../../scripts/chromium.ts";
import { DIST, halfUnseen, withWater } from "./fixture.ts";
import { POSTER, SAFETY } from "./safety-texts.ts";
import { TIMES } from "../times.ts";
import { dots } from "../../src/town-map.ts";
import { channelCheck } from "../../src/channel.ts";
import { histories, when } from "../../src/history.ts";
import { plans } from "../../src/plans.ts";
import { serve } from "./serve.ts";
import { strings } from "../../src/i18n.ts";

let browser: Browser;
before(async () => {
  browser = await launch();
});
after(() => browser.close());

const SCREENS = { phone: { width: 390, height: 844, mobile: true }, desktop: { width: 1280, height: 800, mobile: false } };

async function open(url: string, screen: keyof typeof SCREENS, on = browser): Promise<void> {
  await on.send("Emulation.setDeviceMetricsOverride", { ...SCREENS[screen], deviceScaleFactor: 1 });
  await on.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  await on.send("Page.navigate", { url });
  for (let i = 0; i < 150; i++) {
    await sleep(100);
    const ready = "!!document.getElementById('title')?.textContent && !document.getElementById('dam-lift').disabled && !document.getElementById('status').textContent";
    if (await on.evaluate(ready).catch(() => false)) return;
  }
  throw new Error("the page did not finish loading");
}

/** What is wrong with each text as the page stands. */
const SHOWN = { dry: ["dry"], water: ["water"], partial: ["water", "partial"] };
const inspect = (lang: "es" | "en", state: keyof typeof SHOWN, on = browser, town?: string) => {
  const wanted = SAFETY.filter((s) => (!s.when || SHOWN[state].includes(s.when)) && (!s.town || s.town === town)).map((s) => ({ what: s.what, text: s[lang], above: s.above, href: s.href?.[lang] }));
  return on.evaluate<string[]>(`(() => {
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

for (const state of ["dry", "water", "partial"] as const) {
  test(`safety texts: ${state}`, async (t) => {
    const page = state === "dry" ? undefined : await withWater(state === "partial" ? 100 : undefined);
    const site = await serve(page?.root ?? DIST);
    t.after(() => {
      site.close();
      page?.remove();
    });
    for (const screen of ["phone", "desktop"] as const) {
      await open(site.url, screen);
      for (const lang of ["es", "en"] as const) {
        await browser.evaluate(`document.documentElement.lang.startsWith("${lang}") || document.getElementById("lang").click()`);
        assert.deepEqual(await inspect(lang, state), [], `${screen}, ${lang}`);
      }
    }
  });
}

const pick = (group: string) =>
  browser.evaluate(`(() => { const s = document.getElementById("town"); s.value = [...s.options].find((o) => o.value.startsWith("${group}:")).value; s.dispatchEvent(new Event("change")); })()`);

const pickTown = (place: string) =>
  browser.evaluate(`(() => { const s = document.getElementById("town"); s.value = "near:${place}"; s.dispatchEvent(new Event("change")); })()`);

test("safety texts: a town picked, on screen", async (t) => {
  const site = await serve(DIST);
  t.after(() => site.close());
  for (const screen of ["phone", "desktop"] as const) {
    await open(site.url, screen);
    for (const lang of ["es", "en"] as const) {
      await browser.evaluate(`document.documentElement.lang.startsWith("${lang}") || document.getElementById("lang").click()`);
      for (const group of ["near", "close"]) {
        await pick(group);
        // Its map is there, with ink on it.
        const inked = `(() => { const c = document.getElementById("town-map"); return c.checkVisibility() && c.getContext("2d").getImageData(0, 0, c.width, c.height).data.filter((v, i) => i % 4 === 3 && v > 200).length > 500; })()`;
        for (let i = 0; i < 50 && !(await browser.evaluate(inked)); i++) await sleep(100);
        assert.equal(await browser.evaluate(inked), true, `map of a ${group} town`);
        assert.deepEqual(await inspect(lang, "dry", browser, group).then((all) => all.filter((x) => !x.startsWith("estimated") && !x.startsWith("no water"))), [], `${screen}, ${lang}, ${group}`);
        // Outside an event's own story, hidden or not, no travel time of a past flood.
        const outside = await browser.evaluate<string>("(() => { const b = document.body.cloneNode(true); b.querySelector('#event').remove(); return b.textContent; })()");
        assert.doesNotMatch(outside, TIMES, `${lang}, ${group}`);
      }
    }
  }
});

/** A wide font, as a @font-face named Wide: a sheet that fits with it fits with the narrower
 * ones people have. Without one the test cannot say that, so it fails. */
function wideFont(): string {
  const matplotlib = (version: string) => `/usr/lib/python${version}/site-packages/matplotlib/mpl-data/fonts/ttf`;
  const found = [
    ["/usr/share/fonts/truetype/dejavu", "DejaVuSans.ttf", "DejaVuSans-Bold.ttf"],
    ["/usr/share/fonts/TTF", "DejaVuSans.ttf", "DejaVuSans-Bold.ttf"],
    [matplotlib("3.14"), "DejaVuSans.ttf", "DejaVuSans-Bold.ttf"],
    ["C:/Windows/Fonts", "verdana.ttf", "verdanab.ttf"],
  ].find(([dir, ...files]) => files.every((f) => existsSync(`${dir}/${f}`)));
  assert.ok(found, "no DejaVu Sans or Verdana on this machine");
  const [dir, regular, bold] = found;
  return [[regular, "100 500"], [bold, "600 900"]]
    .map(([file, weight]) => `@font-face { font-family: Wide; font-weight: ${weight}; src: url(data:font/ttf;base64,${readFileSync(`${dir}/${file}`, "base64")}); }`)
    .join("") + ":root { --sans: Wide !important; }";
}

test("the sheet for the door: every town fits one side and says what protects", async (t) => {
  const site = await serve(DIST);
  t.after(async () => {
    await browser.send("Emulation.setEmulatedMedia", { media: "" });
    site.close();
  });
  await open(site.url, "desktop");
  await browser.evaluate(`(async () => {
    document.head.append(Object.assign(document.createElement("style"), { textContent: ${JSON.stringify(wideFont())} }));
    await Promise.all([document.fonts.load("18pt Wide"), document.fonts.load("bold 18pt Wide")]);
  })()`);
  assert.equal(await browser.evaluate("[...document.fonts].filter((f) => f.family === 'Wide' && f.status === 'loaded').length"), 2);
  // Paper in inches. Oficio is as wide as carta and taller, so it is checked by it too, but it
  // is what many printers hold here.
  const papers = [["carta", 8.5, 11], ["oficio", 8.5, 12.99], ["A4", 8.27, 11.69]] as const;
  // The margins of style.css, in inches, do not count as room to spare.
  const margins = 12 / 25.4;
  const spilled: string[] = [];
  const pick = (region: string) =>
    browser.evaluate<string[]>(`(() => { const r = document.getElementById("region"); r.value = "${region}"; r.dispatchEvent(new Event("change")); return [...document.getElementById("town").options].map((o) => o.value).filter(Boolean); })()`);
  for (const lang of ["es", "en"] as const) {
    await browser.evaluate(`document.documentElement.lang.startsWith("${lang}") || document.getElementById("lang").click()`);
    const towns: [string, string][] = [];
    for (const region of ["antofagasta", "atacama", "coquimbo"]) towns.push(...(await pick(region)).map((v): [string, string] => [region, v]));
    assert.equal(towns.length, 151);
    assert.equal(new Set(towns.map(([region, value]) => `${region} ${value}`)).size, 151);
    for (const [region, value] of towns) {
      await pick(region);
      await browser.evaluate(`(() => { const s = document.getElementById("town"); s.value = ${JSON.stringify(value)}; s.dispatchEvent(new Event("change")); })()`);
      for (let i = 0; i < 50 && (await browser.evaluate("document.getElementById('poster-figure').hidden")); i++) await sleep(100);
      await browser.send("Emulation.setEmulatedMedia", { media: "print" });
      const found = await browser.evaluate<{ text: string; numbers: string[]; small: string[]; map: boolean }>(`(() => {
        const sheet = document.getElementById("poster");
        const others = [...document.body.children].filter((e) => e !== sheet && e.checkVisibility());
        const big = [...sheet.querySelectorAll("h1, h2, .big-line, li b")];
        return {
          text: others.length ? "" : sheet.innerText.replace(/\\s+/g, " ").replace(/(13[123]) /g, "$1"),
          numbers: [...sheet.querySelectorAll("li b")].map((e) => e.textContent),
          // Read from a metre: nothing that says where or what to do is under 18 pt.
          small: big.filter((e) => !e.checkVisibility() || parseFloat(getComputedStyle(e).fontSize) < 24).map((e) => e.textContent),
          map: document.getElementById("poster-map").checkVisibility(),
        };
      })()`);
      assert.deepEqual(POSTER.filter((p) => !found.text.includes(((value.startsWith("none:") && p.none) || (region === "antofagasta" && p.official) || p)[lang])).map((p) => p.what), [], `${value}, ${lang}`);
      assert.deepEqual([found.numbers, found.small, found.map], [["131", "132", "133"], [], true], `${value}, ${lang}`);
      assert.doesNotMatch(found.text, TIMES);
      // At least 8 % of the height stays free: one side even on paper that much shorter.
      for (const [name, paperWidth, paperHeight] of papers) {
        const shorter = paperHeight - 0.08 * (paperHeight - margins);
        const { data } = await browser.send("Page.printToPDF", { paperWidth, paperHeight: shorter });
        const sides = Buffer.from(data, "base64").toString("latin1").match(/\/Type\s*\/Page\b/g)!.length;
        if (sides !== 1) spilled.push(`${value}, ${lang}, ${name}: ${sides} sides`);
      }
      await browser.send("Emulation.setEmulatedMedia", { media: "" });
    }
  }
  assert.deepEqual(spilled, [], `${spilled.length} sheets do not fit`);
});

test("a town says first how many official watercourses the map misses", async (t) => {
  const site = await serve(DIST);
  t.after(() => site.close());
  await open(site.url, "phone");
  await browser.evaluate(`document.documentElement.lang.startsWith("es") || document.getElementById("lang").click()`);
  await browser.evaluate(`(() => { const s = document.getElementById("town"); s.value = "near:CHAÑARAL"; s.dispatchEvent(new Event("change")); })()`);
  const said = "Encontramos 2 de 3 cauces oficiales. Se nos escaparon: 1. Tramos que dibujamos y no están en ese mapa: 1. Lo nuestro es calculado, no comprobado en terreno. Contamos a 500 m o menos de las manzanas. Nuestro cálculo no ve todos los cauces.";
  // After how near the watercourse is and what to do, and not in small print. The sheet
  // for the door draws the official watercourses themselves (its own test).
  const where = `(() => { const e = document.getElementById("town-channel"); return [e.textContent, e.previousElementSibling.id, e.checkVisibility(), e.classList.contains("note")]; })()`;
  assert.deepEqual(await browser.evaluate(where), [said, "town-edge", true, false]);
  // What to do and whom to call, then the distance.
  assert.deepEqual(await browser.evaluate("[...document.querySelectorAll('#town-nearest, #town-edge, #town-do, #town-channel, #print-first')].map((e) => e.id)"), ["town-do", "town-nearest", "town-edge", "town-channel", "print-first"]);
  // The watercourse we missed is told before the distance to the one we found, on screen and on paper.
  for (const id of ["town-nearest", "poster-nearest"]) {
    assert.match(await browser.evaluate<string>(`document.getElementById("${id}").textContent`), /^Aquí nuestro cálculo no encontró 1 de 3 cauces oficiales\. El cauce más cercano/);
  }
  // Whoever asks what to do finds the way there before the accounts of past flows.
  assert.equal(await browser.evaluate("document.querySelector('#ravine-title').nextElementSibling.querySelector('a').getAttribute('href')"), "#do");
  // Written once: the same words on the sheet, the paper and the general advice.
  assert.equal(await browser.evaluate("new Set([...document.querySelectorAll('.todo')].map((e) => e.textContent.replace(/\\s+/g, ' '))).size + ':' + document.querySelectorAll('.todo').length"), "1:3");
  assert.deepEqual(await browser.evaluate("[...document.querySelectorAll('#town-do a[href^=\"tel:\"]')].filter((a) => a.checkVisibility()).map((a) => a.getAttribute('href'))"), ["tel:131", "tel:132", "tel:133"]);
  await browser.evaluate(`(() => { const s = document.getElementById("town"); s.value = "near:TIERRA AMARILLA"; s.dispatchEvent(new Event("change")); })()`);
  assert.match(await browser.evaluate<string>(where + "[0]"), /^Encontramos 1 de 2 .*no están en ese mapa: 4\./);
});

// SENAPRED's plan for the town, with its sector and edition, on the sheet and on the paper.
test("each town names the evacuation plan it has, or says that none was found", async (t) => {
  const site = await serve(DIST);
  t.after(() => site.close());
  await open(site.url, "phone");
  const read = (file: string) => readFileSync(new URL(`../../../data/towns/${file}`, import.meta.url), "utf8");
  const known = plans(read("plans.csv"));
  const none = { es: "No encontramos un plano oficial para descargar; pídelo en tu municipalidad o a SENAPRED. Eso no significa que estés a salvo.", en: "We found no official plan to download; ask your town hall or SENAPRED. That does not mean you are safe." };
  const ask = { es: "No sabemos si sigue vigente ni si cubre tu calle: confírmalo en tu municipalidad.", en: "It may be out of date or miss your street. Check with your town hall." };
  const crossing = {
    es: "Ojo: la ruta de ese plano cruza la quebrada {}. En una emergencia no la cruces, aunque se vea seca. Tampoco para llegar al Punto de Encuentro. Quédate de tu lado y aléjate del cauce.",
    en: "Careful: the route on that plan crosses the {} ravine. In an emergency do not cross it, even if it looks dry. Not even to reach the meeting point. Stay on your side and move away from the channel.",
  };
  let named = 0;
  for (const lang of ["es", "en"] as const) {
    await browser.evaluate(`document.documentElement.lang.startsWith("${lang}") || document.getElementById("lang").click()`);
    for (const region of ["antofagasta", "atacama", "coquimbo"]) {
      const seen = await browser.evaluate<[string, string, string, string, string[]][]>(`(() => {
        const r = document.getElementById("region"); r.value = "${region}"; r.dispatchEvent(new Event("change"));
        const s = document.getElementById("town"), text = (id) => document.getElementById(id).textContent;
        return [...s.options].map((o) => o.value).filter(Boolean).map((v) => {
          s.value = v; s.dispatchEvent(new Event("change"));
          return [text("town-name"), text("town-plan"), text("poster-plan"), text("poster-plan-at"), [...document.querySelectorAll("#town-plans a")].map((a) => a.href)];
        });
      })()`);
      for (const [name, sheet, paper, at, links] of seen) {
        const [, place, comuna] = /^(.*) \((.*)\)$/.exec(name)!;
        const found = [...known].filter(([key]) => key.startsWith(`${comuna}/`) && key.endsWith(`/${place}`)).flatMap(([, list]) => list);
        assert.equal(sheet, paper, name);
        assert.deepEqual(links, [...new Set(found.map((p) => p.url))], name);
        if (!found.length) {
          assert.deepEqual([sheet, at], [none[lang], ""], name);
          continue;
        }
        named++;
        assert.ok(sheet.includes(ask[lang]), name);
        // A route over a ravine says so beside the link, before anything about the paper's date.
        const over = found.find((p) => p.crosses);
        const warned = over ? crossing[lang].replace("{}", over.crosses) : "";
        assert.equal(sheet.includes(crossing[lang].split("{}")[0]!), !!over, name);
        assert.ok(sheet.includes(warned) && sheet.indexOf(warned) < sheet.indexOf(ask[lang]), name);
        // A route that a later debris flow ran along says so in the same place.
        const hit = found.some((p) => p.hit);
        const since = lang === "es" ? "Ojo: el 19 de julio de 2026 un aluvión mortal bajó por calles de esa ruta" : "Careful: on 19 July 2026 a deadly debris flow ran along streets of that route";
        assert.equal(sheet.includes(lang === "es" ? "En una emergencia no uses ese tramo, aunque se vea seco. Sigue lo que digan los equipos de emergencia." : "In an emergency do not use that stretch, even if it looks dry. Follow what the emergency crews say."), hit, name);
        if (hit) assert.ok(sheet.includes("Cruz de Caña") && sheet.includes(since) && sheet.indexOf(since) < sheet.indexOf(ask[lang]), sheet);
        // A plan of one sector is not a plan of the town.
        const whole = found.some((p) => p.sector.toLocaleUpperCase("es") === place);
        assert.equal(sheet.includes(lang === "es" ? "cubre solo" : "covers only"), !whole, name);
        for (const p of found) {
          assert.ok(sheet.includes(`${p.sector}, ${when(p.edition, lang === "es" ? "es-CL" : "en-GB")[0]}`), name);
          assert.ok(at.includes(p.record.replace("https://", "")), name);
        }
      }
    }
  }
  assert.equal(named, 2 * known.size);
  const pick = `(() => { const r = document.getElementById("region"); r.value = "atacama"; r.dispatchEvent(new Event("change"));
    const s = document.getElementById("town"); s.value = "near:COPIAPÓ"; s.dispatchEvent(new Event("change")); return document.getElementById("town-plan").textContent; })()`;
  assert.ok((await browser.evaluate<string>(pick)).includes("That plan covers only Paipote, not the rest of COPIAPÓ."));
});

test("a town whose name another comuna has is remembered too", async (t) => {
  const site = await serve(DIST);
  t.after(() => site.close());
  await open(site.url, "phone");
  const picked = await browser.evaluate<string>(`(() => {
    const r = document.getElementById("region"); r.value = "coquimbo"; r.dispatchEvent(new Event("change"));
    const s = document.getElementById("town"); s.value = [...s.options].find((o) => o.value.includes("/")).value; s.dispatchEvent(new Event("change"));
    return s.value; })()`);
  await open(site.url, "phone");
  assert.equal(await browser.evaluate("document.getElementById('town').value"), picked);
  await browser.evaluate("document.getElementById('forget').click()");
});

test("the page answers its three questions in order, the technical part last", async (t) => {
  const site = await serve(DIST);
  t.after(() => site.close());
  await open(site.url, "desktop");
  assert.deepEqual(await browser.evaluate("[...document.querySelectorAll('.warning a[href^=\"#\"]')].map((a) => a.getAttribute('href'))"), ["#towns", "#do", "#before"]);
  assert.deepEqual(await browser.evaluate("[...document.querySelectorAll('#towns, #ravine, #before, #event, #dam')].map((e) => e.id)"), ["towns", "ravine", "before", "event", "dam"]);
});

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

test("the town picked is remembered on this device, until forgotten", async (t) => {
  const site = await serve(DIST);
  t.after(() => site.close());
  await open(site.url, "phone");
  const shown = () => browser.evaluate<[boolean, boolean, string]>(
    `[document.getElementById("sheet").checkVisibility(), document.getElementById("town-kept").checkVisibility(), document.getElementById("town").value]`);
  assert.deepEqual(await shown(), [false, false, ""]);
  await browser.evaluate(`(() => { const r = document.getElementById("region"); r.value = "coquimbo"; r.dispatchEvent(new Event("change")); const s = document.getElementById("town"); s.selectedIndex = 1; s.dispatchEvent(new Event("change")); })()`);
  const picked = await shown();
  await open(site.url, "phone");
  assert.deepEqual(await shown(), picked);
  // Opened another day: the sheet says which town it is and offers another.
  assert.match(await browser.evaluate<string>("document.getElementById('town-restored').checkVisibility() ? document.getElementById('town-restored-text').textContent : ''"), /que elegiste antes|which you picked before/);
  await browser.evaluate("document.getElementById('town-change').click()");
  assert.equal(await browser.evaluate("document.activeElement.id"), "town");
  assert.equal(await browser.evaluate("document.getElementById('region').value"), "coquimbo");
  await browser.evaluate("document.getElementById('forget').click()");
  assert.deepEqual(await shown(), [false, false, ""]);
  assert.equal(await browser.evaluate("localStorage.getItem('cauce-town')"), null);
  await open(site.url, "phone");
  assert.deepEqual(await shown(), [false, false, ""]);
});

test("with the browser's storage blocked the page works the same", async (t) => {
  const blocked = await launch({ blockStorage: true });
  const page = await withWater();
  const site = await serve(page.root);
  t.after(async () => {
    await blocked.close();
    site.close();
    page.remove();
  });
  const errors: string[] = [];
  blocked.on((method, params) => {
    if (method === "Runtime.exceptionThrown") errors.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text);
  });
  await open(site.url, "phone", blocked);
  // The block is real, or this test proves nothing.
  assert.equal(await blocked.evaluate("(() => { try { localStorage.length; return 'open'; } catch (e) { return e.name; } })()"), "SecurityError");
  for (const lang of ["es", "en"] as const) {
    await blocked.evaluate(`document.documentElement.lang.startsWith("${lang}") || document.getElementById("lang").click()`);
    assert.deepEqual(await inspect(lang, "water", blocked), [], lang);
  }
  await sleep(500);
  assert.deepEqual(errors, []);
});

test("the comparison shows each scenario's figures and who won", async (t) => {
  const page = await withWater();
  const site = await serve(page.root);
  t.after(() => {
    site.close();
    page.remove();
  });
  await open(site.url, "phone");
  await browser.evaluate(`document.documentElement.lang.startsWith("es") || document.getElementById("lang").click()`);
  const rows = await browser.evaluate<string[]>(`[...document.querySelectorAll("#scores li")].map((li) => li.textContent)`);
  const figures = (hit: number, wrong: number, csi: string) =>
    `marca ${hit} % del barro visto. No tenía barro el ${wrong} % de lo marcado. Puntaje ${csi}`;
  assert.deepEqual(rows, [
    `Cálculo con caudal × 0,5: ${figures(10, 90, "0,05")}`,
    `Cálculo con caudal × 1: ${figures(40, 70, "0,2")}`,
    `Cálculo con caudal × 1,5: ${figures(80, 20, "0,66")}`,
    `Solo altura, ajustada mirando esta misma huella: ${figures(61, 51, "0,41")}`,
    `Solo altura, marcando tanta superficie como el cálculo × 1: ${figures(52, 62, "0,31")}`,
    "Con caudal × 0,5: gana el método simple: mirar solo la altura",
    "Con caudal × 1: gana el método simple: mirar solo la altura",
    "Con caudal × 1,5: el cálculo le gana a mirar solo la altura",
  ]);
  assert.match(await browser.evaluate<string>(`document.getElementById("verdict").textContent`), /en 2 de 3 casos/);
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

test("the official watercourse is a solid line and ours a thinner dotted one", async (t) => {
  const site = await serve(DIST);
  t.after(() => site.close());
  await open(site.url, "phone");
  await pickTown("CHAÑARAL");
  const file = (name: string) => readFileSync(new URL(`../../../data/towns/maps/chanaral-chanaral/${name}`, import.meta.url));
  const { nx, ny } = JSON.parse(file("meta.json").toString()) as { nx: number; ny: number };
  const [official, lines, blocks] = ["official.u8", "lines.u8", "blocks.u8"].map(file) as [Buffer, Buffer, Buffer];
  const near = (grid: Buffer, x: number, y: number, r: number) =>
    [...Array((2 * r + 1) ** 2).keys()].some((k) => grid[(y + Math.floor(k / (2 * r + 1)) - r) * nx + x + (k % (2 * r + 1)) - r] === 1);
  const s = Math.max(4, Math.round(1200 / Math.max(nx, ny)));
  const thick = Math.max(10, s * 0.9);
  const clear = (x: number, y: number) => x > 2 && y > 2 && x < nx - 6 && y < ny - 6 && !near(official, x, y, 2) && !near(blocks, x, y, 1);
  let solid: [number, number] | undefined;
  for (let y = 3; y < ny - 6; y++) {
    for (let x = 3; x < nx - 6; x++) {
      if (official[y * nx + x] && !near(lines, x, y, 2) && !near(blocks, x, y, 1)) solid ??= [x, y];
    }
  }
  const dot = dots(lines, nx, (thick * 1.1) / s).find(([x, y]) => clear(x, y));
  assert.ok(solid && dot, "the map has a stretch of each kind alone");
  const alpha = (px: number, py: number) => browser.evaluate<number>(`document.getElementById("town-map").getContext("2d").getImageData(${Math.round(px)}, ${Math.round(py)}, 1, 1).data[3]`);
  const drawn = `document.getElementById("town-figure").checkVisibility()`;
  for (let i = 0; i < 50 && !(await browser.evaluate(drawn)); i++) await sleep(100);
  assert.ok((await alpha((solid[0] + 0.5) * s, (solid[1] + 0.5) * s)) > 200, "official: ink in the middle");
  const [cx, cy] = [(dot[0] + 0.5) * s, (dot[1] + 0.5) * s];
  assert.ok((await alpha(cx, cy)) > 200, "ours: a dot");
  // Thinner than the official line: round the dot, at that line's half width, there is paper.
  const around = await Promise.all([[0, 1], [0, -1], [1, 0], [-1, 0]].map(([dx, dy]) => alpha(cx + dx! * thick * 0.45, cy + dy! * thick * 0.45)));
  assert.ok(around.filter((a) => a < 200).length >= 2, `ours: thin and dotted, ${around}`);
});

test("no town is told there is no watercourse where the official map has one within 500 m", async (t) => {
  const site = await serve(DIST);
  t.after(() => site.close());
  await open(site.url, "phone");
  const sheets = await browser.evaluate<[string, string, string, string][]>(`(() => {
    const s = document.getElementById("town");
    return [...s.options].filter((o) => o.value).map((o) => {
      s.value = o.value;
      s.dispatchEvent(new Event("change"));
      return [o.text, o.value.split(":")[0], document.getElementById("town-nearest").textContent, document.getElementById("sheet").textContent];
    });
  })()`);
  const csv = readFileSync(new URL("../../../data/towns/channel-all.csv", import.meta.url), "utf8");
  const { towns } = channelCheck(csv);
  assert.equal(sheets.length, towns.size);
  for (const [name, group, nearest, sheet] of sheets) {
    const [, place, comuna] = /^(.*) \((.*)\)$/.exec(name)!;
    // One row per place in Atacama, whatever its locality is called.
    const [, counts] = [...towns].find(([key]) => key.startsWith(`${comuna}/`) && key.endsWith(`/${place}`))!;
    if (!counts.official) continue;
    assert.ok(group !== "none" && nearest, name);
    // Under 300 m is near, never far; and the distance is rounded.
    assert.doesNotMatch(sheet, /lejos|further|far from/i, name);
    assert.match(nearest, /(menos de 100|unos \d+00) metros|(under 100|about \d+00) metres/, name);
    assert.doesNotMatch(sheet, /No encontramos uno|no encontró|No hallamos un cauce|We found none|found no watercourse/, name);
  }
});

// The computation left ground dry in Chañaral where there was damage. Wherever the page
// says that it has nothing for a place, it also says that this is not being safe.
test("every place and every result that says there is nothing says that it is not safe there", async (t) => {
  const SAFE = { es: "Eso no significa que estés a salvo.", en: "That does not mean you are safe." };
  const CASES: Record<string, { es: string; en: string }> = {
    "no watercourse near: heading": { es: "no significa que estés a salvo", en: "does not mean you are safe" },
    "no watercourse near: distance": SAFE,
    "no watercourse near: paper": SAFE,
    "none on the official map": { es: "Eso no significa que no haya.", en: "That does not mean there is none." },
    "no record": { es: "Eso no significa que nunca haya pasado.", en: "That does not mean it never happened." },
    "no record names the place": { es: "Eso no significa que nunca haya pasado.", en: "That does not mean it never happened." },
    "no plan": SAFE,
    "plan of one sector": SAFE,
    "no map or report": SAFE,
    "not searched for maps": { es: "Puede que existan.", en: "Some may exist." },
    "map not loaded": SAFE,
    "map cut": SAFE,
    "place not listed": SAFE,
    "every map on screen": { es: "Que no salga una línea no significa estar a salvo.", en: "You may still be in danger where the map shows no line." },
    "every sheet on paper": { es: "Que no salga una línea no significa estar a salvo.", en: "You may still be in danger where the map shows no line." },
  };
  const site = await serve(DIST);
  t.after(() => site.close());
  await open(site.url, "phone");
  for (const lang of ["es", "en"] as const) {
    await browser.evaluate(`document.documentElement.lang.startsWith("${lang}") || document.getElementById("lang").click()`);
    const said = await browser.evaluate<[string, string, string][]>(`(() => {
      const out = [];
      const $ = (id) => document.getElementById(id);
      const add = (kind, where, id) => out.push([kind, where, $(id).textContent]);
      const set = (select, value) => { select.value = value; select.dispatchEvent(new Event("change")); };
      for (const region of ["antofagasta", "atacama", "coquimbo"]) {
        set($("region"), region);
        add("place not listed", region, "towns-absent");
        for (const o of [...$("town").options].filter((o) => o.value)) {
          set($("town"), o.value);
          const at = o.text;
          if (o.value.startsWith("none:")) {
            add("no watercourse near: heading", at, "town-how");
            add("no watercourse near: distance", at, "town-nearest");
            add("no watercourse near: paper", at, "poster-nearest");
          }
          if (/no dibuja cauces|draws no watercourse/.test($("town-channel").textContent)) add("none on the official map", at, "town-channel");
          if (!$("history-none").hidden) add($("town-history").children.length ? "no record names the place" : "no record", at, "history-none");
          const plans = $("town-plans").children.length;
          if (!plans) for (const id of ["town-plan", "poster-plan"]) add("no plan", at, id);
          else if (/cubre solo|covers only/.test($("town-plan").textContent)) for (const id of ["town-plan", "poster-plan"]) add("plan of one sector", at, id);
          for (const li of $("town-docs").children) {
            if (li.querySelector("a")) continue;
            out.push([/Aún no buscamos|have not searched/.test(li.textContent) ? "not searched for maps" : "no map or report", at, li.textContent]);
          }
          add("map not loaded", at, "town-unsaved");
          add("map cut", at, "town-cropped");
          add("every map on screen", at, "town-figure");
          out.push(["every sheet on paper", at, $("poster").textContent]);
        }
      }
      return out;
    })()`);
    assert.deepEqual(said.filter(([kind, , text]) => !text.includes(CASES[kind]![lang])), [], lang);
    // Each case was met, so none of them passed by not happening.
    assert.deepEqual([...new Set(said.map(([kind]) => kind))].sort(), Object.keys(CASES).sort(), lang);
    // What says that a part has not loaded is gone once it has.
    assert.equal(await browser.evaluate("document.querySelectorAll('.not-loaded').length"), 0, lang);
  }
  // The event, with no water computed, unfinished and finished: what is dry on it is not safe.
  const event = {
    es: ["no significa que sea seguro", "Si el cálculo no llega a un lugar, el agua pudo llegar igual."],
    en: ["is not thereby safe", "If the computation misses a place, water may still have reached it."],
  };
  for (const frames of [null, 100, undefined]) {
    const page = frames === null ? undefined : await withWater(frames);
    const other = await serve(page?.root ?? DIST);
    try {
      await open(other.url, "phone");
      for (const lang of ["es", "en"] as const) {
        await browser.evaluate(`document.documentElement.lang.startsWith("${lang}") || document.getElementById("lang").click()`);
        const shown = await browser.evaluate<string>(`document.getElementById("event").innerText`);
        for (const text of event[lang]) assert.ok(shown.includes(text), `${lang}, ${frames} frames: ${text}`);
      }
    } finally {
      other.close();
      page?.remove();
    }
  }
});

test("an event that does not download leaves it said that this is not being safe", async (t) => {
  for (const missing of [/events\/index\.json/, /events\/.+\/scene\.json/]) {
    const site = await serve(DIST, undefined, missing);
    t.after(site.close);
    await browser.send("Page.navigate", { url: site.url });
    let status = "";
    const failed: string[] = [strings.es.failed, strings.en.failed];
    for (let i = 0; i < 150 && !failed.includes(status); i++) {
      await sleep(100);
      status = await browser.evaluate<string>("document.getElementById('status')?.textContent ?? ''").catch(() => "");
    }
    assert.ok(failed.includes(status), `${missing}: ${status}`);
    const under = await browser.evaluate<string>("document.getElementById('before').nextElementSibling.innerText");
    for (const lang of ["es", "en"] as const) assert.ok(under.includes(strings[lang].notLoaded), `${missing} ${lang}`);
  }
});

test("an unusable depth in the channel reads as no data, in both languages", async () => {
  const site = await serve(DIST);
  const page = await launch();
  try {
    // The channel's worker answers as it does when the solver gives a depth that is none.
    await page.send("Page.enable");
    await page.send("Page.addScriptToEvaluateOnNewDocument", {
      source: `localStorage.setItem("cauce-lang", "es");
        const Real = Worker;
        window.Worker = class extends Real {
          constructor(url, options) {
            super(url, options);
            if (String(url).includes("dam-worker")) {
              this.postMessage = () => setTimeout(() => this.onmessage({ data: "noDepth" }), 50);
            }
          }
        };`,
    });
    await page.send("Page.navigate", { url: site.url });
    const said = () => page.evaluate<string>("document.getElementById('dam-error')?.textContent ?? ''").catch(() => "");
    for (let i = 0; i < 150 && !(await said()); i++) await sleep(100);
    for (const text of ["Sin dato. El cálculo dio un valor que no sirve. No significa que esté seco.", "No data. The calculation gave an unusable value. It does not mean dry."]) {
      assert.equal(await said(), text);
      assert.equal(await page.evaluate("document.getElementById('dam').getAttribute('aria-label')"), text);
      assert.equal(await page.evaluate("document.getElementById('dam-lift').disabled"), true);
      await page.evaluate("document.getElementById('lang').click()");
    }
  } finally {
    await page.close();
    await site.close();
  }
});

test("what happened before: every place says a record names it, only its comuna, or that none was found", async (t) => {
  const site = await serve(DIST);
  t.after(() => site.close());
  await open(site.url, "phone");
  const past = histories(readFileSync(new URL("../../../data/towns/history.csv", import.meta.url), "utf8"));
  const none = { es: "No encontramos registro. Eso no significa que nunca haya pasado.", en: "We found no record. That does not mean it never happened." };
  let places = 0;
  for (const lang of ["es", "en"] as const) {
    await browser.evaluate(`document.documentElement.lang.startsWith("${lang}") || document.getElementById("lang").click()`);
    for (const region of ["antofagasta", "atacama", "coquimbo"]) {
      const sheets = await browser.evaluate<{ name: string; said: string; named: number; comuna: number; wide: boolean }[]>(`(() => {
        const r = document.getElementById("region");
        r.value = "${region}";
        r.dispatchEvent(new Event("change"));
        const s = document.getElementById("town");
        return [...s.options].filter((o) => o.value).map((o) => {
          s.value = o.value;
          s.dispatchEvent(new Event("change"));
          const none = document.getElementById("history-none");
          return {
            name: o.text,
            said: none.checkVisibility() ? none.textContent : "",
            named: document.querySelectorAll("#town-history li.named").length,
            comuna: document.querySelectorAll("#town-history li.comuna").length,
            wide: document.documentElement.scrollWidth > innerWidth,
          };
        });
      })()`);
      for (const sheet of sheets) {
        const [, name, comuna] = /^(.*) \((.*)\)$/.exec(sheet.name)!;
        const records = past.get(`${comuna}/${name!.split(", ")[0]}`)!;
        const own = records.filter((r) => r.scope !== "comuna").length;
        assert.deepEqual([sheet.named, sheet.comuna, sheet.wide], [own, records.length - own, false], sheet.name);
        assert.equal(sheet.said === none[lang], !records.length, sheet.name);
        places++;
      }
    }
  }
  assert.equal(places, 2 * 151);
});
