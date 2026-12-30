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
import antofagastaCsv from "../../data/towns/antofagasta-places.csv?raw";
import atacamaCsv from "../../data/towns/atacama-places.csv?raw";
import coquimboCsv from "../../data/towns/coquimbo-places.csv?raw";
import historyCsv from "../../data/towns/history.csv?raw";
import numbersCsv from "../../data/emergency.csv?raw";
import antofagastaCheckCsv from "../../data/towns/antofagasta-channel-all.csv?raw";
import atacamaCheckCsv from "../../data/towns/channel-all.csv?raw";
import coquimboCheckCsv from "../../data/towns/coquimbo-channel-all.csv?raw";
import { histories, when, type Past } from "./history.ts";
import { channelCheck, fill } from "./channel.ts";
import plansCsv from "../../data/towns/plans.csv?raw";
import { plans, type Plan } from "./plans.ts";
import studiesCsv from "../../data/towns/studies.csv?raw";
import type { Load, Message } from "./worker.ts";
import "./style.css";

const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
const timeInput = $<HTMLInputElement>("time");
const canvas = $<HTMLCanvasElement>("chart");
const base = import.meta.env.BASE_URL;
// Names come from i18n in both languages (test/towns.test.ts holds them to the file).
const numbers = numbersCsv.trim().split(/\r?\n/).slice(1).map((row) => {
  const cells = row.split(",");
  return { number: cells[0]!, source: cells.at(-2)!, consulted: cells.at(-1)! };
});
// `computed` is false where our own lines are not published (TOWNS.md).
const REGIONS = {
  antofagasta: { name: "Antofagasta", towns: groupTowns(antofagastaCsv), check: channelCheck(antofagastaCheckCsv), computed: false },
  atacama: { name: "Atacama", towns: groupTowns(atacamaCsv, studiesCsv), check: channelCheck(atacamaCheckCsv), computed: true },
  coquimbo: { name: "Coquimbo", towns: groupTowns(coquimboCsv), check: channelCheck(coquimboCheckCsv), computed: true },
};
const past = histories(historyCsv);
const official = plans(plansCsv);
const regionInput = $<HTMLSelectElement>("region");
const townInput = $<HTMLSelectElement>("town");
const maps = Object.entries(import.meta.glob<TownMeta>("../../data/towns/maps*/*/meta.json", { eager: true, import: "default" }))
  .map(([path, meta]) => {
    const [dir, slug] = path.split("/").slice(-3);
    const region = dir === "maps" ? "atacama" : dir!.slice("maps-".length);
    return { region, slug: slug!, file: `${base}towns/${region}/${slug}.bin.gz`, meta };
  });

/** Asks the service worker to keep every map of a region, to have them with no signal. */
function keepMaps(region: string): void {
  if (!import.meta.env.PROD || !("serviceWorker" in navigator)) return;
  const save = maps.filter((m) => m.region === region).map((m) => m.file);
  navigator.serviceWorker.ready.then((r) => r.active?.postMessage({ save })).catch(() => {});
}

/** Draws the map of the town picked; without it the sheet still says everything else. */
async function mapTown(town: { place: string; locality: string; comuna: string }): Promise<void> {
  const canvas = $<HTMLCanvasElement>("town-map");
  const map = maps.find((m) => m.meta.place === town.place && m.meta.locality === town.locality && m.meta.comuna === town.comuna);
  const figure = $("town-figure");
  if (figure.dataset.slug === map?.slug) return;
  figure.dataset.slug = map?.slug ?? "";
  figure.hidden = true;
  $("poster-figure").hidden = true;
  $("town-unsaved").hidden = true;
  if (!map) return;
  const response = await fetch(map.file);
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

// The sheet shown is of a town picked another day: the reader may be somewhere else now.
let restored = false;

// The town picked stays on this phone, to have it at hand the next time. Storage can be refused.
const TOWN = "cauce-town";
function keepTown(value: string | null): void {
  let kept = false;
  try {
    if (value) localStorage.setItem(TOWN, value);
    else localStorage.removeItem(TOWN);
    kept = !!value;
  } catch {
    // Not remembered; the page works the same.
  }
  $("town-kept").hidden = !kept;
}

/** Picks again the town kept, by name: it may have moved to another group of the list since. */
function recallTown(): void {
  let kept: string | null = null;
  try {
    kept = localStorage.getItem(TOWN);
  } catch {
    return;
  }
  // Only the first bar: a place whose name another comuna has keeps its own ("EL TRAPICHE/OVALLE").
  const [, region, name] = kept?.match(/^([^/]+)\/(.+)$/) ?? [];
  if (!region || !Object.hasOwn(REGIONS, region)) return;
  regionInput.value = region;
  renderTown();
  const option = [...townInput.options].find((o) => o.value.slice(o.value.indexOf(":") + 1) === name);
  if (!option) return;
  townInput.value = option.value;
  $("town-kept").hidden = false;
  restored = true;
  keepMaps(region);
  renderTown();
}

/** Replaces a list only when what it says has changed, so focus stays where it was. */
function rebuild(id: string, rows: string[][], item: (row: string[]) => HTMLElement): void {
  const list = $(id);
  const key = JSON.stringify(rows);
  if (list.dataset.key === key) return;
  list.dataset.key = key;
  list.replaceChildren(...rows.map(item));
}

/** What published records say of a place, or that none was found. */
function renderHistory(records: Past[]): void {
  const s = strings[lang];
  const locale = lang === "es" ? "es-CL" : "en-GB";
  const named = records.filter((r) => r.scope !== "comuna").length;
  setText($("history-none"), records.length ? (named ? "" : s.historyNoneNamed) : s.historyNone);
  $("history-none").hidden = !!named;
  $("history-partial").hidden = !records.length;
  const badge = { place: s.historyPlace, sector: s.historySector, comuna: s.historyComuna };
  // Those that name the place go first.
  const rows = [...records]
    .sort((a, b) => Number(a.scope === "comuna") - Number(b.scope === "comuna"))
    .map((r) => [r.scope, badge[r.scope], when(r.date, locale).join(` ${s.historyTo} `), r.what, r.source, r.url]);
  rebuild("town-history", rows, ([scope, label, date, what, source, url]) => {
    const li = document.createElement("li");
    li.className = scope === "comuna" ? "comuna" : "named";
    const text = Object.assign(document.createElement("p"), { textContent: what!, lang: "es" });
    const from = Object.assign(document.createElement("a"), { textContent: source!, href: url!, className: "source" });
    li.append(Object.assign(document.createElement("b"), { textContent: label! }), ` ${date}`, text, from);
    return li;
  });
}

/** The evacuation plan that covers the place, if SENAPRED has one, on the sheet and on paper. */
function renderPlans(found: Plan[], place: string): void {
  const s = strings[lang];
  const has = found.map((p) => fill(s.planHas, { sector: p.sector, edition: when(p.edition, lang === "es" ? "es-CL" : "en-GB")[0]! }));
  // Copiapó's file holds the plan of Paipote alone: a plan of one sector is not one of the town.
  const whole = found.some((p) => p.sector.toLocaleUpperCase("es") === place);
  const only = whole ? [] : [fill(s.planOnly, { sector: found.map((p) => p.sector).join(` ${s.and} `), town: place })];
  // Beside the link, not further down: whoever opens the plan may follow its route at once.
  const over = found.filter((p) => p.crosses).map((p) => fill(s.planCrosses, { ravine: p.crosses }));
  const since = found.filter((p) => p.hit).map((p) => fill(s.planHit, { when: when(p.hit.split("/")[0]!, lang === "es" ? "es-CL" : "en-GB")[0]!, streets: p.hit_streets }));
  const said = found.length ? [...has, ...only, ...over, ...since, s.planAsk].join(" ") : s.planNone;
  setText($("town-plan"), said);
  setText($("poster-plan"), said);
  const records = [...new Set(found.map((p) => p.record.replace("https://", "")))];
  setText($("poster-plan-at"), found.length ? `${s.planAt} ${records.join(` ${s.and} `)}` : "");
  // One file can hold the plans of two sectors.
  const files = [...new Set(found.map((p) => p.url))];
  rebuild("town-plans", files.map((url) => [url, fill(s.planOpen, { sector: found.filter((p) => p.url === url).map((p) => p.sector).join(` ${s.and} `) })]), ([url, text]) => {
    const li = document.createElement("li");
    li.append(Object.assign(document.createElement("a"), { href: url!, textContent: text! }));
    return li;
  });
}

/** The picker, and the sheet of the town picked. No address, no location: a list. */
function renderTown(): void {
  document.querySelector("#towns .not-loaded")?.remove();
  const s = strings[lang];
  const region = REGIONS[regionInput.value as keyof typeof REGIONS];
  const { towns, check, computed } = region;
  const heading = computed
    ? { near: s.townsNear, close: s.townsClose, none: s.townsNone }
    : { near: s.townsNearOfficial, close: s.townsCloseOfficial, none: s.townsNone };
  const how = { near: s.townsNearHow, close: s.townsCloseHow, none: computed ? s.townsNoneHow : s.townsNoneHowOfficial };
  setText($("towns-absent"), fill(s.townsAbsent, { region: region.name }));
  setText($("channel-all"), `${fill(s.channelAll, { places: check.places, ...check.total })}${computed ? "" : ` ${s.channelHidden}`}`);
  const listed = `${lang} ${regionInput.value}`;
  if (townInput.dataset.listed !== listed) {
    // The pick survives a change of language, not a change of region.
    const picked = townInput.dataset.listed?.endsWith(` ${regionInput.value}`) ? townInput.value : "";
    townInput.replaceChildren(
      new Option(s.townsChoose, ""),
      // A group with nobody in it is not offered.
      ...GROUPS.filter((group) => towns[group].length).map((group) => {
        const list = document.createElement("optgroup");
        list.label = heading[group];
        list.append(...towns[group].map((t) => new Option(`${t.name} (${t.comuna})`, `${group}:${t.id}`)));
        return list;
      }),
    );
    townInput.value = picked;
    townInput.dataset.listed = listed;
  }
  const group = GROUPS.find((g) => townInput.value.startsWith(`${g}:`));
  const town = group && towns[group].find((t) => `${group}:${t.id}` === townInput.value);
  $("sheet").hidden = !town;
  document.body.classList.toggle("town", !!town);
  if (!group || !town) return;
  setText($("town-name"), `${town.name} (${town.comuna})`);
  $("town-restored").hidden = !restored;
  setText($("town-restored-text"), s.townRestored.replace("{town}", town.name));
  setText($("town-group"), heading[group]);
  setText($("town-how"), how[group]);
  const counts = check.towns.get(`${town.comuna}/${town.locality}/${town.place}`)!;
  // A watercourse we do not find is the most dangerous thing on this page: it goes first.
  const text = computed
    ? counts.official ? s.channelTown : s.channelNone
    : counts.official ? s.channelTownHidden : s.channelNoneHidden;
  const said = fill(text, counts);
  setText($("town-channel"), counts.missing ? `${said} ${s.channelMissing}` : said);
  const { nearest } = town;
  const distance = nearest && (nearest.metres < 100 ? s.nearestUnder : fill(s.nearestAbout, { metres: Math.round(nearest.metres / 100) * 100 }));
  // What we missed goes before the distance to what we found.
  const near = nearest ? fill({ official: s.nearestOfficial, computed: s.nearestComputed, both: s.nearestBoth }[nearest.line], { distance }) : s.nearestNone;
  setText($("town-nearest"), counts.missing ? `${fill(s.posterMissing, counts)} ${near}` : near);
  setText($("poster-name"), `${town.name} (${town.comuna})`);
  setText($("poster-nearest"), $("town-nearest").textContent!);
  renderPlans(official.get(`${town.comuna}/${town.locality}/${town.place}`) ?? [], town.place);
  $("town-map").setAttribute("aria-label", s.townsImage.replace("{}", town.name));
  setText($("town-legend"), computed ? s.townsLegend : s.townsLegendOfficial);
  setText($("poster-legend"), computed ? s.posterLegend : s.posterLegendOfficial);
  renderHistory(past.get(`${town.comuna}/${town.place}`)!);
  mapTown(town).catch((e) => {
    console.error(e);
    delete $("town-figure").dataset.slug;
    $("town-unsaved").hidden = false;
  });
  $("town-old").hidden = !town.studies?.some((d) => d.kind === "map");
  const rows = (town.studies ?? []).map((d) => [`${d.kind === "map" ? s.townsMap : s.townsReport} ${d.year} (${d.record})`, d.url]);
  rebuild("town-docs", rows.length ? rows : [[town.studies ? `${s.townsNoDocs}. ${s.notSafe}` : s.townsNotSearched]], ([text, url]) => {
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
  const day = numbers[0]!.consulted;
  const date = lang === "es" ? day.split("-").reverse().join("-") : day;
  rebuild("sos", [[fill(s.sos, { date })], ...numbers.map(({ number }) => [`${number} ${s[`s${number}` as keyof typeof s]}`, number]), [s.sosFail, ""]], ([text, number]) => {
    const el = document.createElement(number ? "a" : "span");
    if (number) (el as HTMLAnchorElement).href = `tel:${number}`;
    el.textContent = text!;
    return el;
  });
  setText($("poster-checked"), fill(s.posterChecked, { date }));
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

/**
 * Redraws over the English written in the page for before the script (vite.config.ts) without
 * losing whoever is reading it. In English the page says it again, so the reader is put on that
 * copy. In Spanish it stays if it is on screen, and otherwise folds away until its link is taken.
 */
function takeOver(draw: () => void): void {
  const written = [...document.querySelectorAll<HTMLElement>(".until-script")];
  const top = (e: Element) => e.getBoundingClientRect().top;
  const read = written.find((e) => {
    const box = e.getBoundingClientRect();
    return e.dataset.again && box.top < innerHeight && box.bottom > 0;
  });
  // The English signs end with a line that the page says above them: it is followed there.
  const night = lang === "en" && read?.id === "signs-en" && top(read) < 0 && top(read.lastElementChild!) < innerHeight / 2 ? read.lastElementChild! : undefined;
  const was = read ? top(night ?? read) : 0;
  draw();
  let now = read;
  if (lang === "en") {
    for (const e of written) {
      e.remove();
      // A link to the English as written still leads to the same part.
      if (location.hash === `#${e.id}`) location.replace(`#${e.dataset.again}`);
    }
    now &&= $(night ? "flood-night" : now.dataset.again!);
  } else if (!read) {
    // The first line stays: it is the way to the rest.
    for (const e of written) if (e.dataset.again) e.classList.add("folded");
  }
  if (now) scrollBy(0, top(now) - was);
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
      document.querySelector("#before + .not-loaded")?.remove();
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
townInput.addEventListener("change", () => {
  restored = false;
  const value = townInput.value;
  keepTown(value && `${regionInput.value}/${value.slice(value.indexOf(":") + 1)}`);
  renderTown();
});
$("forget").addEventListener("click", () => {
  keepTown(null);
  restored = false;
  townInput.value = "";
  renderTown();
  townInput.focus();
});
$("town-change").addEventListener("click", () => {
  townInput.scrollIntoView({ block: "center" });
  townInput.focus();
  try {
    townInput.showPicker();
  } catch {
    // The list is in view and focused.
  }
});
regionInput.addEventListener("change", () => {
  restored = false;
  keepMaps(regionInput.value);
  renderTown();
});
for (const id of ["print", "print-first"]) $(id).addEventListener("click", () => print());
$("lang").addEventListener("click", () => {
  lang = lang === "es" ? "en" : "es";
  try {
    localStorage.setItem("cauce-lang", lang);
  } catch {
    // Not remembered; the page works the same.
  }
  takeOver(render);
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
takeOver(() => {
  render();
  recallTown();
});
start().catch((error) => {
  console.error(error);
  status = "failed";
  render();
});
