// Development only: a made-up valley and made-up water to build the page against.
// Nothing here is physics and none of it reaches a production build.
import type { Engine } from "./engine.ts";
import type { Scene } from "./scene.ts";

const nx = 220;
const ny = 300;
const valley = (row: number) => 110 + 35 * Math.sin(row / 45);

export function synthetic(rainFactor: number): { scene: Scene; terrain: Float32Array; engine: Engine } {
  const note = "Datos inventados para desarrollo.";
  const scene: Scene = {
    schema: 1,
    id: "synthetic",
    title: { es: "Quebrada inventada", en: "Made-up ravine" },
    start_utc: "2015-03-24T06:00:00Z",
    duration_s: 36 * 3600,
    grid: { nx, ny, cell_m: 30, epsg: 32719, west_m: 0, north_m: 0 },
    terrain: { file: "", offset_m: 0, scale_m: 1 },
    manning: 0.04,
    edges: { north: "open", south: "open", west: "open", east: "open" },
    rain: [],
    inflows: [],
    places: [
      { name: "Alto", col: Math.round(valley(60)), row: 60 },
      { name: "Pueblo", col: Math.round(valley(230)), row: 230 },
    ],
    sources: [{ name: note, url: "https://example.org", license: "MIT", retrieved: "2026-12-28" }],
    limits: { es: note, en: "Made-up data for development." },
  };
  const terrain = new Float32Array(nx * ny);
  for (let y = 0; y < ny; y++) {
    for (let x = 0; x < nx; x++) {
      const d = Math.abs(x - valley(y));
      terrain[y * nx + x] =
        1400 - 3.2 * y + 9 * d ** 0.9 + 60 * Math.sin(x / 17 + y / 29) * Math.min(1, d / 40);
    }
  }
  const depth = new Float32Array(nx * ny);
  const engine: Engine = {
    depth: () => depth,
    advanceTo(t) {
      const front = ((t - 6 * 3600) / 3600) * 14 * rainFactor;
      for (let y = 0; y < ny; y++) {
        for (let x = 0; x < nx; x++) {
          const w = 2 + (y / ny) * 9 * rainFactor;
          const d = Math.abs(x - valley(y));
          depth[y * nx + x] = y < front && d < w ? (1.9 * rainFactor * (w - d)) / w : 0;
        }
      }
    },
  };
  return { scene, terrain, engine };
}
