// The channel seen from the side: water, the exact line over it, soundings below.
import { CELLS, FRAMES, LENGTH_M, type DamRun } from "./dam.ts";
import { exact, type DamBreak } from "./exact.ts";
import { strings, type Lang } from "./i18n.ts";
import { setText } from "./text.ts";

const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;

export function setupDam(language: () => Lang): () => void {
  const canvas = $<HTMLCanvasElement>("dam");
  const time = $<HTMLInputElement>("dam-time");
  const behind = $<HTMLInputElement>("dam-behind");
  const ahead = $<HTMLInputElement>("dam-ahead");
  const worker = new Worker(new URL("./dam-worker.ts", import.meta.url), { type: "module" });
  let run: DamRun | undefined;
  let frame = 0;
  let lifted = false;
  // The calculation gave a depth that is not one: nothing of it is drawn.
  let noDepth = false;
  let animation = 0;
  // Once, when the channel first comes into sight, the gate lifts by itself.
  let seen = false;
  let introduced = false;
  time.max = String(FRAMES - 1);

  const chosen = (): DamBreak => ({ hl: Number(behind.value), hr: Number(ahead.value) });

  function render(): void {
    const s = strings[language()];
    const locale = language() === "es" ? "es-CL" : "en-GB";
    const n = (v: number, digits: number) =>
      v.toLocaleString(locale, { minimumFractionDigits: digits, maximumFractionDigits: digits });
    const { hl, hr } = chosen();
    const t = run ? (run.duration * frame) / (FRAMES - 1) : 0;
    setText($("dam-clock"), `${n(t, 1)} s`);
    setText($("dam-behind-value"), `${n(hl, 1)} m`);
    setText($("dam-ahead-value"), hr ? `${n(hr, 2)} m` : s.dryBed);
    setText($("dam-lift"), lifted ? s.again : s.lift);
    setText($("dam-error"), noDepth ? s.noDepth : run && frame ? s.differs.replace("{}", `${n(100 * run.errors[frame]!, 1)} %`) : "");
    behind.setAttribute("aria-valuetext", $("dam-behind-value").textContent!);
    ahead.setAttribute("aria-valuetext", $("dam-ahead-value").textContent!);
    time.setAttribute("aria-valuetext", `${n(t, 1)} s`);
    canvas.setAttribute("aria-label", noDepth ? s.noDepth : s.damImage);
    draw(t, n);
  }

  function draw(t: number, n: (v: number, digits: number) => string): void {
    const ratio = Math.min(devicePixelRatio || 1, 2);
    const width = Math.round(canvas.clientWidth * ratio);
    if (!width) return;
    const height = Math.round(Math.max(width * 0.45, 190 * ratio));
    canvas.width = width;
    canvas.height = height;
    const g = canvas.getContext("2d")!;
    const style = getComputedStyle(canvas);
    const colour = (name: string) => style.getPropertyValue(name);
    // Crossed out and named, so that it cannot pass for a dry channel.
    if (noDepth) {
      g.strokeStyle = colour("--ink");
      g.lineWidth = ratio;
      g.beginPath();
      for (let x = -height; x < width; x += 12 * ratio) {
        g.moveTo(x, height);
        g.lineTo(x + height, 0);
      }
      g.stroke();
      g.font = `600 ${18 * ratio}px ${colour("--sans")}`;
      g.textAlign = "center";
      g.textBaseline = "middle";
      const label = strings[language()].noDepthShort;
      const w = g.measureText(label).width + 16 * ratio;
      g.clearRect((width - w) / 2, height / 2 - 16 * ratio, w, 32 * ratio);
      g.fillStyle = colour("--ink");
      g.fillText(label, width / 2, height / 2);
      return;
    }
    const { hl, hr } = chosen();
    const floor = height - 34 * ratio;
    const x = (metres: number) => (metres / LENGTH_M) * width;
    const y = (depth: number) => floor - (depth / 4.6) * (floor - 6 * ratio);
    const solution = exact({ hl, hr });
    const dx = LENGTH_M / CELLS;
    const computed = (i: number) =>
      run ? run.depths[frame * CELLS + i]! : (i + 0.5) * dx < LENGTH_M / 2 ? hl : hr;

    g.fillStyle = colour("--water-2");
    g.beginPath();
    g.moveTo(0, floor);
    for (let i = 0; i < CELLS; i++) {
      g.lineTo(x(i * dx), y(computed(i)));
      g.lineTo(x((i + 1) * dx), y(computed(i)));
    }
    g.lineTo(width, floor);
    g.fill();

    g.strokeStyle = colour("--ink");
    g.lineWidth = ratio;
    g.beginPath();
    g.moveTo(0, floor);
    g.lineTo(width, floor);
    for (let m = 0; m <= LENGTH_M; m += 5) {
      g.moveTo(x(m), floor);
      g.lineTo(x(m), floor + (m % 25 ? 3 : 6) * ratio);
    }
    g.stroke();

    if (t > 0) {
      g.setLineDash([5 * ratio, 4 * ratio]);
      g.lineWidth = 1.5 * ratio;
      g.beginPath();
      for (let px = 0; px <= width; px += 2) {
        const h = solution.depth((px / width) * LENGTH_M - LENGTH_M / 2, t);
        if (px) g.lineTo(px, y(h));
        else g.moveTo(px, y(h));
      }
      g.stroke();
      g.setLineDash([]);
    }

    // The gate, drawn closed or raised clear of the water.
    const top = lifted ? y(4.55) : y(hl + 0.3);
    const bottom = lifted ? y(hl + 0.3) : floor;
    g.fillStyle = colour("--ink");
    g.fillRect(x(LENGTH_M / 2) - 2 * ratio, top, 4 * ratio, bottom - top);

    // Soundings: the computed depth every ten metres, as on a chart.
    g.font = `italic ${11 * ratio}px ${colour("--sans")}`;
    g.textAlign = "center";
    for (let m = 5; m < LENGTH_M; m += 10) {
      g.fillText(n(computed(Math.floor(m / dx)), 1), x(m), floor + 20 * ratio);
    }
    g.textAlign = "right";
    g.fillStyle = colour("--soft");
    g.fillText("m", width - 2 * ratio, floor + 32 * ratio);
  }

  function halt(): void {
    cancelAnimationFrame(animation);
    animation = 0;
  }

  /** Plays in real time: a second on screen is a second of water. */
  function lift(): void {
    if (!run) return;
    halt();
    lifted = true;
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) {
      frame = Math.round(0.5 * (FRAMES - 1));
      time.value = String(frame);
      return render();
    }
    const start = performance.now();
    const tick = (now: number) => {
      const elapsed = (now - start) / 1000;
      frame = Math.min(FRAMES - 1, Math.max(0, Math.round((elapsed / run!.duration) * (FRAMES - 1))));
      time.value = String(frame);
      render();
      animation = frame < FRAMES - 1 ? requestAnimationFrame(tick) : 0;
    };
    animation = requestAnimationFrame(tick);
  }

  function introduce(): void {
    if (introduced || !seen || !run) return;
    introduced = true;
    // Long enough to see the closed gate first.
    setTimeout(() => {
      if (!lifted) lift();
    }, 700);
  }

  function refill(): void {
    halt();
    run = undefined;
    noDepth = false;
    frame = 0;
    lifted = false;
    time.value = "0";
    worker.postMessage(chosen());
    render();
  }

  const failed = () => {
    $("dam-error").textContent = strings[language()].damFailed;
  };
  worker.onmessage = ({ data }: MessageEvent<DamRun | "noDepth" | null>) => {
    if (data === "noDepth") {
      halt();
      run = undefined;
      noDepth = true;
      $<HTMLButtonElement>("dam-lift").disabled = true;
      return render();
    }
    if (!data) return failed();
    // A slower answer to an earlier choice must not replace the current one.
    if (data.hl !== Number(behind.value) || data.hr !== Number(ahead.value)) return;
    run = data;
    $<HTMLButtonElement>("dam-lift").disabled = false;
    render();
    introduce();
  };
  worker.onerror = failed;
  $("dam-lift").addEventListener("click", lift);
  behind.addEventListener("input", refill);
  ahead.addEventListener("input", refill);
  time.addEventListener("input", () => {
    halt();
    frame = Number(time.value);
    lifted = frame > 0;
    render();
  });
  const watcher = new IntersectionObserver(
    ([entry]) => {
      if (!entry?.isIntersecting) return;
      seen = true;
      watcher.disconnect();
      introduce();
    },
    { threshold: 0.6 },
  );
  watcher.observe(canvas);
  addEventListener("resize", render);
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", render);
  refill();
  return render;
}
