import { setupDam } from "./dam-view.ts";
import { WHOLE } from "./frames.ts";
import { strings, type Lang } from "./i18n.ts";
import { Chart } from "./paint.ts";
import type { Scene, Text } from "./scene.ts";
import type { Load, Message } from "./worker.ts";
import "./style.css";

const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
const timeInput = $<HTMLInputElement>("time");
const rainInput = $<HTMLInputElement>("rain");
const canvas = $<HTMLCanvasElement>("chart");
const base = import.meta.env.BASE_URL;

let lang: Lang = navigator.language.startsWith("en") ? "en" : "es";
let status: keyof (typeof strings)[Lang] | null = "loading";
let worker: Worker | undefined;
let scene: Scene | undefined;
let chart: Chart | undefined;
let frames: Extract<Message, { type: "frame" }>[] = [];
let shown = 0;
let timer: number | undefined;

const rainFactor = () => factors[Number(rainInput.value)] ?? 1;

function render(): void {
  const s = strings[lang];
  document.documentElement.lang = lang === "es" ? "es-CL" : "en";
  for (const el of document.querySelectorAll<HTMLElement>("[data-t]")) {
    el.textContent = s[el.dataset.t as keyof typeof s];
  }
  $("lang").textContent = s.other;
  const progress = status === "loading" && frames.length ? ` ${Math.floor((100 * frames.length) / (Number(timeInput.max) + 1))} %` : "";
  $("status").textContent = status ? s[status] + progress : "";
  $("play").textContent = timer === undefined ? s.play : s.pause;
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
  $("title").textContent = pick(scene.title);
  $("hour").textContent = at(frame?.t ?? 0, hm);
  $("day").textContent = at(frame?.t ?? 0, long);
  timeInput.setAttribute("aria-valuetext", `${$("hour").textContent}, ${$("day").textContent}`);
  $("limits").textContent = pick(scene.limits);
  $("detail").hidden = !scene.limits_detail;
  $("limits-detail").textContent = scene.limits_detail ? pick(scene.limits_detail) : "";
  const last = Number(timeInput.max);
  // No water computed: no hour to read off it, only the date of the event.
  $("hour").hidden = last < 0;
  $("partial").hidden = last + 1 >= WHOLE;
  $("partial").textContent =
    last < 0 ? s.redoing : s.partial.replace("{}", at((scene.duration_s * last) / (WHOLE - 1), hm));
  canvas.setAttribute("aria-label", `${s.map}: ${pick(scene.title)}`);
  const factor = rainFactor();
  $("factor").textContent = factor === 1 ? s.asHappened : `× ${factor.toLocaleString(locale)}`;
  $("changed").hidden = factor === 1;

  $("places").replaceChildren(
    ...scene.places.map((place, i) => {
      const li = document.createElement("li");
      const when = frame?.arrivals[i];
      const name = document.createElement("span");
      name.textContent = place.name;
      const value = document.createElement("b");
      // Frames are 20 minutes apart and the inflow timing was tuned: the hour is enough.
      const hour = when == null ? "" : s.about.replace("{}", at(Math.round(when / 3600) * 3600, hm));
      value.textContent = when == null ? (last + 1 < WHOLE ? s.pending : s.dry) : `${hour} · ${at(when, { weekday: "short", day: "numeric" })}`;
      li.className = when == null ? "" : "wet";
      li.append(name, value);
      return li;
    }),
  );
  $("sources").replaceChildren(
    ...scene.sources.map((source) => {
      const li = document.createElement("li");
      const a = document.createElement("a");
      a.href = source.url;
      a.textContent = source.name;
      li.append(a, ` · ${source.license} · ${source.retrieved}`);
      return li;
    }),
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

function run(id: string): void {
  const first = !scene;
  worker?.terminate();
  worker = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
  frames = [];
  status = "loading";
  worker.onmessage = ({ data }: MessageEvent<Message>) => {
    if (data.type === "error") {
      console.error(data.message);
      status = "failed";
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
  worker.postMessage({ id, base: new URL(base, location.href).href, rainFactor: rainFactor(), computed: factors.length > 0 } satisfies Load);
  render();
}

async function start(): Promise<void> {
  let id = import.meta.env.DEV ? new URLSearchParams(location.search).get("event") : null;
  if (!id) {
    const response = await fetch(`${base}events/index.json`);
    const index = (await response.json()) as { id: string; factors: number[] }[];
    id = index[0]?.id ?? null;
    factors = index[0]?.factors ?? [];
  }
  if (!id) {
    status = "none";
    return render();
  }
  const event = id;
  // The slider walks over the computed scenarios only.
  if (import.meta.env.DEV && event === "synthetic") factors = [0.5, 1, 1.5, 2];
  rainInput.min = "0";
  rainInput.max = String(factors.length - 1);
  rainInput.step = "1";
  rainInput.value = String(Math.max(0, factors.indexOf(1)));
  $("rain-control").hidden = factors.length < 2;
  rainInput.addEventListener("change", () => {
    stop();
    run(event);
  });
  run(event);
}

const renderDam = setupDam(() => lang);
$("lang").addEventListener("click", () => {
  lang = lang === "es" ? "en" : "es";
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

if (import.meta.env.PROD && "serviceWorker" in navigator) void navigator.serviceWorker.register(`${base}sw.js`);
render();
start().catch((error) => {
  console.error(error);
  status = "failed";
  render();
});
