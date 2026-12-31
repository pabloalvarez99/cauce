// The scene format agreed in CONTRATO.md, checked before anything is drawn.

export interface Text {
  es: string;
  en: string;
}
export interface Series {
  t_s: number;
}
export interface Scene {
  schema: 1;
  id: string;
  title: Text;
  start_utc: string;
  duration_s: number;
  grid: { nx: number; ny: number; cell_m: number; epsg: number; west_m: number; north_m: number };
  terrain: { file: string; offset_m: number; scale_m: number };
  manning: number;
  edges: Record<"north" | "south" | "west" | "east", "open" | "wall">;
  rain: (Series & { mm_h: number })[];
  inflows: { col: number; row: number; series: (Series & { m3_s: number })[] }[];
  places: { name: string; col: number; row: number }[];
  observed?: { file: string; source: number };
  sources: { name: string; url: string; license: string; retrieved: string }[];
  limits: Text;
  /** The same, for whoever wants the detail. */
  limits_detail?: Text;
}

function check(ok: unknown, what: string): asserts ok {
  if (!ok) throw new Error(`invalid scene: ${what}`);
}

/**
 * Rejects rain or inflow that is missing or negative. It must run before the values reach the
 * solver: WebAssembly reads `null` as 0, which would pass for no water.
 */
export function checkForcing({ rain, inflows }: Pick<Scene, "rain" | "inflows">): void {
  const series = <K extends string>(points: Record<K | "t_s", number>[], key: K, name: string) => {
    check(Array.isArray(points), name);
    points.forEach((p, i) => {
      check(Number.isFinite(p.t_s), `${name} point ${i + 1}: time`);
      check(Number.isFinite(p[key]) && p[key] >= 0, `${name} point ${i + 1}: ${key}`);
    });
  };
  series(rain, "mm_h", "rain");
  check(Array.isArray(inflows), "inflows");
  inflows.forEach((inflow, i) => series(inflow.series, "m3_s", `inflow ${i + 1}`));
}

/** Rejects a scene that would be drawn wrong or shown without its source and limits. */
export function parseScene(value: unknown): Scene {
  const s = value as Scene;
  check(s && s.schema === 1, "schema");
  const { nx, ny, cell_m } = s.grid ?? {};
  check(Number.isInteger(nx) && Number.isInteger(ny) && nx > 1 && ny > 1, "grid size");
  check(cell_m > 0, "cell size");
  check(s.duration_s > 0, "duration");
  check(!Number.isNaN(Date.parse(s.start_utc)), "start time");
  check(s.title?.es && s.title.en, "title");
  check(s.limits?.es && s.limits.en, "limits");
  check(s.sources?.length > 0, "sources");
  check(s.sources.every((x) => x.name && x.url.startsWith("https://") && x.license), "source fields");
  check(!s.observed || s.sources[s.observed.source], "observed source");
  const inside = (p: { col: number; row: number }) =>
    p.col >= 0 && p.col < nx && p.row >= 0 && p.row < ny;
  check(s.places?.every(inside), "places");
  checkForcing(s);
  check(s.inflows.every(inside), "inflows");
  return s;
}

/** Heights in metres from the little-endian u16 raster. */
export function decodeTerrain(buffer: ArrayBuffer, scene: Scene): Float32Array {
  const n = scene.grid.nx * scene.grid.ny;
  check(buffer.byteLength === 2 * n, "terrain length");
  const view = new DataView(buffer);
  const z = new Float32Array(n);
  for (let i = 0; i < n; i++) {
    z[i] = scene.terrain.offset_m + view.getUint16(2 * i, true) * scene.terrain.scale_m;
  }
  return z;
}
