import assert from "node:assert/strict";
import { test } from "node:test";
import { decodeTerrain, parseScene } from "../src/scene.ts";
import { arrivals, classify } from "../src/water.ts";

const good = {
  schema: 1,
  id: "t",
  title: { es: "a", en: "a" },
  start_utc: "2015-03-24T00:00:00Z",
  duration_s: 60,
  grid: { nx: 3, ny: 2, cell_m: 30, epsg: 32719, west_m: 0, north_m: 0 },
  terrain: { file: "terrain.u16", offset_m: 100, scale_m: 0.5 },
  manning: 0.04,
  edges: { north: "open", south: "open", west: "open", east: "open" },
  rain: [],
  inflows: [],
  places: [{ name: "p", col: 2, row: 1 }],
  sources: [{ name: "s", url: "https://example.org", license: "MIT", retrieved: "2026-12-28" }],
  limits: { es: "l", en: "l" },
};

test("a scene without limits, source or with a place outside is rejected", () => {
  assert.doesNotThrow(() => parseScene(good));
  assert.throws(() => parseScene({ ...good, limits: { es: "", en: "" } }), /limits/);
  assert.throws(() => parseScene({ ...good, sources: [] }), /sources/);
  assert.throws(() => parseScene({ ...good, places: [{ name: "p", col: 3, row: 0 }] }), /places/);
});

test("rain or inflow that is missing or negative is rejected, not drawn dry", () => {
  const rain = (mm_h: unknown) => ({ ...good, rain: [{ t_s: 0, mm_h: 1 }, { t_s: 60, mm_h }] });
  const river = (m3_s: unknown) => ({ ...good, inflows: [{ col: 0, row: 0, series: [{ t_s: 0, m3_s }] }] });
  for (const value of [0, -0, 36]) {
    assert.doesNotThrow(() => parseScene(rain(value)));
    assert.doesNotThrow(() => parseScene(river(value)));
  }
  for (const value of [-9999, -0.1, null, undefined, "3", NaN, Infinity]) {
    assert.throws(() => parseScene(rain(value)), /rain point 2: mm_h/, `${value}`);
    assert.throws(() => parseScene(river(value)), /inflow 1 point 1: m3_s/, `${value}`);
  }
  assert.throws(() => parseScene({ ...good, rain: null }), /invalid scene: rain/);
  assert.throws(() => parseScene({ ...good, inflows: undefined }), /invalid scene: inflows/);
  assert.throws(() => parseScene({ ...good, rain: [{ mm_h: 1 }] }), /rain point 1: time/);
});

test("terrain is little-endian with offset and scale", () => {
  const bytes = new Uint8Array(12);
  bytes.set([2, 0, 0, 1]);
  const z = decodeTerrain(bytes.buffer, parseScene(good));
  assert.deepEqual([...z.slice(0, 3)], [101, 228, 100]);
  assert.throws(() => decodeTerrain(new ArrayBuffer(10), parseScene(good)), /length/);
});

test("depth classes and first arrival", () => {
  const classes = classify(Float32Array.from([0.05, 0.11, 0.6, 2, 0, 0]));
  assert.deepEqual([...classes], [0, 1, 2, 3, 0, 0]);
  const seen: (number | null)[] = [null, null];
  const places = [{ col: 0, row: 1 }, { col: 2, row: 1 }];
  arrivals(new Uint8Array(6), 3, places, 5, seen);
  assert.deepEqual(seen, [null, null]);
  arrivals(classes, 3, places, 10, seen);
  arrivals(classes, 3, places, 20, seen);
  assert.deepEqual(seen, [10, 10]);
});
