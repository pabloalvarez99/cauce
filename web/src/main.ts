import { setupDam } from "./dam-view.ts";
import { WHOLE } from "./frames.ts";
import { strings, type Lang } from "./i18n.ts";
import { Chart } from "./paint.ts";
import { onlyFitted, SCENARIOS, spread, type Comparison } from "./range.ts";
import type { Scene, Text } from "./scene.ts";
import { setText } from "./text.ts";
import { GROUPS, groupTowns } from "./towns.ts";
import { decodeTown, drawTown, type TownMeta } from "./town-map.ts";
import { gunzipped } from "./frames.ts";
import townsCsv from "../../data/towns/atacama-places.csv?raw";
import numbersCsv from "../../data/emergency.csv?raw";
import checkCsv from "../../data/towns/channel-all.csv?raw";
import { channelCheck, fill } from "./channel.ts";
import studiesCsv from "../../data/towns/studies.csv?raw";
import type { Load, Message } from "./worker.ts";
import "./style.css";

const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
const timeInput = $<HTMLInputElement>("time");
const canvas = $<HTMLCanvasElement>("chart");
const base = import.meta.env.BASE_URL;
const towns = groupTowns(townsCsv, studiesCsv);
// Names come from i18n in both languages (test/towns.test.ts holds them to the file).
const numbers = numbersCsv.trim().split(/\r?\n/).slice(1).map((row) => {
  const cells = row.split(",");
  return { number: cells[0]!, source: cells.at(-2)!, consulted: cells.at(-1)! };
});
const check = channelCheck(checkCsv);
const townInput = $<HTMLSelectElement>("town");
const maps = Object.entries(import.meta.glob<TownMeta>("../../data/towns/maps/*/meta.json", { eager: true, import: "default" }))
  .map(([path, meta]) => ({ slug: path.split("/").at(-2)!, meta }));

/** Draws the map of the town picked; without it the sheet still says everything else. */
async function mapTown(place: string, comuna: string): Promise<void> {
  const canvas = $<HTMLCanvasElement>("town-map");
  const map = maps.find((m) => m.meta.place === place && m.meta.comuna === comuna);
  const figure = $("town-figure");
  if (figure.dataset.slug === map?.slug) return;
  figure.dataset.slug = map?.slug ?? "";
  figure.hidden = true;
  $("poster-figure").hidden = true;
  if (!map) return;
  const response = await fetch(`${base}towns/${map.slug}.bin.gz`);
  if (!response.ok) throw new Error(`${map.slug}: ${response.status}`);
  const bytes = await gunzipped(new Uint8Array(await response.arrayBuffer()));
  // Another town may have been picked while this one was on its way.
  if (figure.dataset.slug !== map.slug) return;
  const grids = decodeTown(bytes, map.meta);
  drawTown(canvas, map.meta, grids);
  drawTown($<HTMLCanvasElement>("poster-map"), map.meta, grids);
  $("poster-figure").hidden = false;
  $("town-cropped").hidden = !map.meta.cropped;
  figure.hidden = false;
}

// The chosen language stays on this phone and goes nowhere. Storage can be refused.
const remembered = (): string | null => {
  try {
    return localStorage.getItem("cauce-lang");
  } catch {
    return null;
  }
};
let lang: Lang = (remembered() ?? navigator.language).startsWith("en") ? "en" : "es";
let status: keyof (typeof strings)[Lang] | null = "loading";
let worker: Worker | undefined;
let scene: Scene | undefined;
let chart: Chart | undefined;
let frames: Extract<Message, { type: "frame" }>[] = [];
let shown = 0;
let timer: number | undefined;

/** Replaces a list only when what it says has changed, so focus stays where it was. */
function rebuild(id: string, rows: string[][], item: (row: string[]) => HTMLElement): void {
  const list = $(id);
  const key = JSON.stringify(rows);
  if (list.dataset.key === key) return;
  list.dataset.key = key;
  list.replaceChildren(...rows.map(item));
}

/** The picker, and the sheet of the town picked. No address, no location: a list. */
function renderTown(): void {
  const s = strings[lang];
  const heading = { near: s.townsNear, close: s.townsClose, none: s.townsNone };
  const how = { near: s.townsNearHow, close: s.townsCloseHow, none: s.townsNoneHow };
  if (townInput.dataset.lang !== lang) {
    const picked = townInput.value;
    townInput.replaceChildren(
      new Option(s.townsChoose, ""),
      // A group with nobody in it is not offered.
      ...GROUPS.filter((group) => towns[group].length).map((group) => {
        const list = document.createElement("optgroup");
        list.label = heading[group];
        list.append(...towns[group].map((t) => new Option(`${t.place} (${t.comuna})`, `${group}:${t.place}`)));
        return list;
      }),
    );
    townInput.value = picked;
    townInput.dataset.lang = lang;
  }
  const group = GROUPS.find((g) => townInput.value.startsWith(`${g}:`));
  const town = group && towns[group].find((t) => `${group}:${t.place}` === townInput.value);
  $("sheet").hidden = !town;
  document.body.classList.toggle("town", !!town);
  if (!group || !town) return;
  setText($("town-name"), `${town.place} (${town.comuna})`);
  setText($("town-group"), heading[group]);
  setText($("town-how"), how[group]);
  const counts = check.towns.get(`${town.comuna}/${town.place}`)!;
  // A watercourse we do not find is the most dangerous thing on this page: it goes first.
  const said = fill(counts.official ? s.channelTown : s.channelNone, counts);
  setText($("town-channel"), counts.missing ? `${said} ${s.channelMissing}` : said);
  const { nearest } = town;
  const distance = nearest && (nearest.metres < 100 ? s.nearestUnder : fill(s.nearestAbout, { metres: Math.round(nearest.metres / 100) * 100 }));
  setText($("town-nearest"), nearest ? fill({ official: s.nearestOfficial, computed: s.nearestComputed, both: s.nearestBoth }[nearest.line], { distance }) : "");
  setText($("poster-name"), `${town.place} (${town.comuna})`);
  setText($("poster-nearest"), $("town-nearest").textContent!);
  $("town-map").setAttribute("aria-label", s.townsImage.replace("{}", town.place));
  mapTown(town.place, town.comuna).catch((e) => {
    console.error(e);
    delete $("town-figure").dataset.slug;
  });
  $("town-old").hidden = !town.studies.some((d) => d.kind === "map");
  const rows = town.studies.map((d) => [`${d.kind === "map" ? s.townsMap : s.townsReport} ${d.year} (${d.record})`, d.url]);
  rebuild("town-docs", rows.length ? rows : [[s.townsNoDocs]], ([text, url]) => {
    const li = document.createElement("li");
    if (!url) li.textContent = text!;
    else {
      const a = document.createElement("a");
      a.href = url;
      a.textContent = text!;
      li.append(a);
    }
    return li;
  });
}

function render(): void {
  const s = strings[lang];
  document.documentElement.lang = lang === "es" ? "es-CL" : "en";
  for (const el of document.querySelectorAll<HTMLElement>("[data-t]")) {
    setText(el, s[el.dataset.t as keyof typeof s]);
  }
  setText($("lang"), s.other);
  setText($("channel-all"), fill(s.channelAll, { places: check.places, ...check.total }));
  const day = numbers[0]!.consulted;
  const date = lang === "es" ? day.split("-").reverse().join("-") : day;
  rebuild("sos", [[fill(s.sos, { date })], ...numbers.map(({ number }) => [`${number} ${s[`s${number}` as keyof typeof s]}`, number])], ([text, number]) => {
    const el = document.createElement(number ? "a" : "span");
    if (number) (el as HTMLAnchorElement).href = `tel:${number}`;
    el.textContent = text!;
    return el;
  });
  // On the door only ambulance, firefighters and police.
  rebuild("poster-numbers", numbers.filter((n) => ["131", "132", "133"].includes(n.number)).map(({ number }) => [number, s[`s${number}` as keyof typeof s] as string]), ([number, name]) => {
    const li = document.createElement("li");
    li.append(Object.assign(document.createElement("b"), { textContent: number }), name!);
    return li;
  });
  setText($("poster-checked"), fill(s.sos, { date }));
  rebuild(
    "numbers",
    numbers.map(({ number, source }) => [number, s[`n${number}` as keyof typeof s], source, s.numberSource]),
    ([number, name, source, label]) => {
      const li = document.createElement("li");
      const call = document.createElement("a");
      call.href = `tel:${number}`;
      call.textContent = `${number} · ${name}`;
      const from = document.createElement("a");
      from.href = source!;
      from.className = "source";
      from.textContent = label!;
      li.append(call, " ", from);
      return li;
    },
  );
  renderTown();
  $("lang").lang = lang === "es" ? "en" : "es";
  const progress = status === "loading" && frames.length ? ` ${25 * Math.floor((4 * frames.length) / (Number(timeInput.max) + 1))} %` : "";
  setText($("status"), status ? s[status] + progress : "");
  $<HTMLAnchorElement>("ravine-source").href =
    lang === "es"
      ? "https://senapred.cl/aluviones/"
      : "https://bibliogrd.senapred.gob.cl/bitstream/handle/1671/8861/04_get_ready_with_senapred_mudslides_eng.pdf";
  setText($("play"), timer === undefined ? s.play : s.pause);
  if (!scene) return;

  const locale = lang === "es" ? "es-CL" : "en-GB";
  const at = (t: number, options: Intl.DateTimeFormatOptions) =>
    new Intl.DateTimeFormat(locale, { timeZone: "America/Santiago", ...options }).format(
      Date.parse(scene!.start_utc) + t * 1000,
    );
  const hm: Intl.DateTimeFormatOptions = { hour: "2-digit", minute: "2-digit", hourCycle: "h23" };
  const long: Intl.DateTimeFormatOptions = { weekday: "short", day: "numeric", month: "long", year: "numeric" };
  const frame = frames[Math.min(shown, frames.length - 1)];
  const pick = (text: Text) => text[lang];
  setText($("title"), pick(scene.title));
  setText($("hour"), at(frame?.t ?? 0, hm));
  setText($("day"), at(frame?.t ?? 0, long));
  timeInput.setAttribute("aria-valuetext", `${$("hour").textContent}, ${$("day").textContent}`);
  setText($("limits"), pick(scene.limits));
  $("detail").hidden = !scene.limits_detail;
  setText($("limits-detail"), scene.limits_detail ? pick(scene.limits_detail) : "");
  const last = Number(timeInput.max);
  // No water computed: no hour to read off it, only the date of the event.
  $("hour").hidden = last < 0;
  $("partial").hidden = last + 1 >= WHOLE;
  setText($("partial"), last < 0 ? s.redoing : s.partial.replace("{}", at((scene.duration_s * last) / (WHOLE - 1), hm)));
  canvas.setAttribute("aria-label", `${s.map}: ${pick(scene.title)}`);
  rebuild(
    "places",
    scene.places.map((place, i) => {
      // Frames are 20 minutes apart and the inflow timing was tuned: the hour is enough.
      const hour = (t: number) => {
        const round = Math.round(t / 3600) * 3600;
        return `${at(round, hm)} ${at(round, { weekday: "short", day: "numeric" })}`;
      };
      const { n, first, last: latest } = spread(frame?.arrivals.map((scenario) => scenario[i]!) ?? []);
      const when = n && hour(first) !== hour(latest) ? s.between.replace("{}", hour(first)).replace("{}", hour(latest)) : n ? s.about.replace("{}", hour(first)) : "";
      const value = n
        ? `${s.reached.replace("{}", String(n))}: ${when}`
        : last + 1 < WHOLE
          ? s.pending
          : s.dry;
      return [place.name, value, n ? "wet" : ""];
    }),
    ([name, value, wet]) => {
      const li = document.createElement("li");
      li.className = wet!;
      const label = document.createElement("span");
      label.textContent = name!;
      const when = document.createElement("b");
      when.textContent = value!;
      li.append(label, when);
      return li;
    },
  );
  rebuild(
    "sources",
    scene.sources.map((x) => [x.name, x.url, `${x.license} · ${x.retrieved}`]),
    ([name, url, about]) => {
      const li = document.createElement("li");
      const a = document.createElement("a");
      a.href = url!;
      a.textContent = name!;
      li.append(a, ` · ${about}`);
      return li;
    },
  );
  // Only events whose inflow nobody measured are published so far. With no water on
  // screen, the notice above says it instead: one message, not two.
  $("estimated").hidden = last < 0;
  setText($("estimated"), `${s.estimated} ${s.scenarios}`);
  $("compare").hidden = !scores.length;
  // The result of that comparison goes before the map, the figures after it.
  $("verdict").hidden = !scores.length;
  const fitted = onlyFitted(scores);
  setText($("verdict"), s.simpleBeats.replace("{}", String(scores.filter((c) => !c.won).length)) + (fitted ? ` ${s.onlyFitted.replace("{}", String(fitted))}` : ""));
  const share = (x: number) => Math.round(100 * x).toLocaleString(locale);
  const sentence = (name: string, x: Comparison["model"]) =>
    [name, s.scored.replace("{}", share(x.hit)).replace("{}", share(x.false)).replace("{}", x.csi.toLocaleString(locale, { maximumFractionDigits: 2 }))];
  const middle = scores[SCENARIOS.indexOf(1)];
  rebuild(
    "scores",
    middle
      ? [
          ...scores.map((c, i) => sentence(s.computation.replace("{}", SCENARIOS[i]!.toLocaleString(locale)), c.model)),
          sentence(s.byFitted, middle.fitted),
          sentence(s.byArea, middle.equal),
          ...scores.map((c, i) => [s.verdict.replace("{}", SCENARIOS[i]!.toLocaleString(locale)), c.won ? s.weWin : s.simpleWins]),
        ]
      : [],
    ([name, value]) => {
      const li = document.createElement("li");
      const label = document.createElement("b");
      label.textContent = `${name}: `;
      li.append(label, value!);
      return li;
    },
  );
  chart?.draw(frame?.classes, $<HTMLInputElement>("observed").checked, s.sea);
}

function show(index: number): void {
  shown = index;
  timeInput.value = String(index);
  render();
}

function stop(): void {
  clearInterval(timer);
  timer = undefined;
}

function play(): void {
  if (timer !== undefined) return stop();
  if (shown >= frames.length - 1) show(0);
  timer = window.setInterval(() => {
    if (shown >= Number(timeInput.max)) stop();
    show(Math.max(shown, Math.min(shown + 1, frames.length - 1)));
  }, 90);
}

let factors: number[] = [];
let scores: Comparison[] = [];

function run(id: string): void {
  const first = !scene;
  worker?.terminate();
  worker = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
  frames = [];
  status = "loading";
  worker.onmessage = ({ data }: MessageEvent<Message>) => {
    if (data.type === "error") {
      console.error(data.message);
      status = data.noDepth ? "noDepth" : "failed";
      $("event").hidden = true;
    } else if (data.type === "scene") {
      scene = data.scene;
      timeInput.max = String(data.frames - 1);
      // Nothing to play yet: the chart stands on its own.
      for (const el of document.querySelectorAll<HTMLElement>("#event .controls, #event figcaption")) el.hidden = !data.frames;
      if (!data.frames) status = null;
      $("event").hidden = false;
      chart = new Chart(canvas, data.scene, data.terrain, data.observed);
      $("seen").hidden = !data.observed;
      document.querySelector<HTMLElement>(".nodata")!.hidden = !data.observed?.includes(255);
    } else {
      frames.push(data);
      const done = frames.length === Number(timeInput.max) + 1;
      // Move on its own from the first frame, unless the reader asked for less motion.
      const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
      if (first && frames.length === 1 && !still) play();
      if (done) {
        status = null;
        if (first && still) shown = frames.length - 1;
        timeInput.value = String(shown);
      }
    }
    render();
  };
  worker.postMessage({ id, base: new URL(base, location.href).href, factors } satisfies Load);
  render();
}

async function start(): Promise<void> {
  let id = import.meta.env.DEV ? new URLSearchParams(location.search).get("event") : null;
  if (!id) {
    const response = await fetch(`${base}events/index.json`);
    const index = (await response.json()) as { id: string; factors: number[]; scores: Comparison[] }[];
    id = index[0]?.id ?? null;
    factors = index[0]?.factors ?? [];
    scores = index[0]?.scores ?? [];
  }
  if (!id) {
    status = "none";
    return render();
  }
  if (import.meta.env.DEV && id === "synthetic") factors = SCENARIOS;
  run(id);
}

const renderDam = setupDam(() => lang);
townInput.addEventListener("change", renderTown);
$("print").addEventListener("click", () => print());
$("lang").addEventListener("click", () => {
  lang = lang === "es" ? "en" : "es";
  try {
    localStorage.setItem("cauce-lang", lang);
  } catch {
    // Not remembered; the page works the same.
  }
  render();
  renderDam();
});
$("play").addEventListener("click", () => {
  play();
  render();
});
timeInput.addEventListener("input", () => {
  stop();
  show(Math.min(Number(timeInput.value), Math.max(0, frames.length - 1)));
});
$("observed").addEventListener("change", render);
const repaint = () => {
  chart?.resize();
  render();
};
addEventListener("resize", repaint);
matchMedia("(prefers-color-scheme: dark)").addEventListener("change", repaint);

// With storage blocked the browser refuses the worker: the page works, only not offline.
if (import.meta.env.PROD && "serviceWorker" in navigator) navigator.serviceWorker.register(`${base}sw.js`).catch(() => {});
render();
start().catch((error) => {
  console.error(error);
  status = "failed";
  render();
});
