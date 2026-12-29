// The map of one town: relief in fine lines, the official river network as a solid
// thick line, our computed drainage line as a thinner dotted one, the census blocks as small squares. Always black on nothing: CSS inverts it
// on a dark screen, and paper gets it as it is.
import { contour, interval } from "./contours.ts";

export interface TownMeta {
  place: string;
  locality: string;
  comuna: string;
  nx: number;
  ny: number;
  cell_m: number;
  terrain: { offset_m: number; scale_m: number };
  cropped: boolean;
}
export interface TownGrids {
  terrain: Float32Array;
  lines: Uint8Array;
  blocks: Uint8Array;
  official: Uint8Array;
}

/** `bytes` is terrain.u16, lines.u8, blocks.u8 and official.u8 one after another. */
export function decodeTown(bytes: Uint8Array, meta: TownMeta): TownGrids {
  const n = meta.nx * meta.ny;
  if (bytes.length !== 5 * n) throw new Error(`town map: ${bytes.length} bytes for ${n} cells`);
  const view = new DataView(bytes.buffer, bytes.byteOffset, 2 * n);
  const terrain = Float32Array.from({ length: n }, (_, i) => meta.terrain.offset_m + view.getUint16(2 * i, true) * meta.terrain.scale_m);
  return { terrain, lines: bytes.subarray(2 * n, 3 * n), blocks: bytes.subarray(3 * n, 4 * n), official: bytes.subarray(4 * n) };
}

/** Segments joining neighbouring line cells; a diagonal only where no corner does it. */
export function channel(lines: Uint8Array, nx: number, ny: number): number[] {
  const out: number[] = [];
  const on = (x: number, y: number) => x >= 0 && x < nx && y >= 0 && y < ny && lines[y * nx + x] === 1;
  for (let y = 0; y < ny; y++) {
    for (let x = 0; x < nx; x++) {
      if (!on(x, y)) continue;
      if (on(x + 1, y)) out.push(x, y, x + 1, y);
      if (on(x, y + 1)) out.push(x, y, x, y + 1);
      for (const dx of [1, -1]) {
        if (on(x + dx, y + 1) && !on(x + dx, y) && !on(x, y + 1)) out.push(x, y, x + dx, y + 1);
      }
    }
  }
  return out;
}

/** Cells of the line, at least `gap` cells apart: where the dots go. */
export function dots(lines: Uint8Array, nx: number, gap: number): [number, number][] {
  const out: [number, number][] = [];
  lines.forEach((v, i) => {
    const [x, y] = [i % nx, Math.floor(i / nx)];
    if (v === 1 && out.every(([a, b]) => Math.hypot(a - x, b - y) >= gap)) out.push([x, y]);
  });
  return out;
}

export function drawTown(canvas: HTMLCanvasElement, meta: TownMeta, grids: TownGrids): void {
  const { nx, ny } = meta;
  const s = Math.max(4, Math.round(1200 / Math.max(nx, ny)));
  canvas.width = nx * s;
  canvas.height = ny * s;
  const g = canvas.getContext("2d")!;
  g.clearRect(0, 0, canvas.width, canvas.height);
  g.strokeStyle = g.fillStyle = "#000";
  g.lineCap = "round";
  const stroke = (segments: number[], width: number) => {
    g.lineWidth = width;
    g.beginPath();
    for (let i = 0; i < segments.length; i += 4) {
      g.moveTo((segments[i]! + 0.5) * s, (segments[i + 1]! + 0.5) * s);
      g.lineTo((segments[i + 2]! + 0.5) * s, (segments[i + 3]! + 0.5) * s);
    }
    g.stroke();
  };
  let lo = Infinity;
  let hi = -Infinity;
  for (const z of grids.terrain) {
    lo = Math.min(lo, z);
    hi = Math.max(hi, z);
  }
  const step = interval(hi - lo, 20);
  g.globalAlpha = 0.6;
  for (let level = Math.ceil(lo / step) * step; level < hi; level += step) stroke(contour(grids.terrain, nx, ny, level), 1.2);
  g.globalAlpha = 1;
  // The coast, where the terrain reaches the sea.
  stroke(contour(grids.terrain, nx, ny, 0.05), 3);
  const thick = Math.max(10, s * 0.9);
  // Ours is only a complement: thinner and dotted, drawn first so the official line covers it.
  const radius = thick * 0.28;
  for (const [x, y] of dots(grids.lines, nx, (thick * 1.1) / s)) {
    g.beginPath();
    g.arc((x + 0.5) * s, (y + 0.5) * s, radius, 0, 2 * Math.PI);
    g.fill();
  }
  stroke(channel(grids.official, nx, ny), thick);
  // A cell with no neighbour has no segment to draw it.
  grids.official.forEach((v, i) => {
    if (v !== 1) return;
    g.beginPath();
    g.arc(((i % nx) + 0.5) * s, (Math.floor(i / nx) + 0.5) * s, thick / 2, 0, 2 * Math.PI);
    g.fill();
  });
  g.lineWidth = 2;
  grids.blocks.forEach((b, i) => {
    if (b) g.strokeRect((i % nx) * s + 1, Math.floor(i / nx) * s + 1, s - 2, s - 2);
  });
  // A 500 m scale bar; north is up.
  const bar = (500 / meta.cell_m) * s;
  g.clearRect(8, canvas.height - 62, bar + 24, 54);
  g.fillRect(20, canvas.height - 24, bar, 6);
  g.font = "600 28px system-ui, sans-serif";
  g.fillText("500 m", 20, canvas.height - 34);
}
