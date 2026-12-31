import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import type { Scene } from "../src/scene.ts";
import { makeEngine } from "../src/wasm-engine.ts";

test("the compiled solver keeps the rain that falls in a closed box", async () => {
  const module = readFileSync(new URL("../src/cauce.wasm", import.meta.url));
  const scene = {
    grid: { nx: 4, ny: 3, cell_m: 10 },
    manning: 0.03,
    edges: { north: "wall", south: "wall", west: "wall", east: "wall" },
    rain: [{ t_s: 0, mm_h: 36 }],
    inflows: [],
  } as unknown as Scene;
  const engine = await makeEngine(module, scene, new Float32Array(12).fill(50), 1);
  engine.advanceTo(100);
  for (const h of engine.depth()) assert.ok(Math.abs(h - 0.001) < 1e-9, `${h}`);
});

test("the engine refuses a rain that WebAssembly would read as none", async () => {
  const module = readFileSync(new URL("../src/cauce.wasm", import.meta.url));
  const scene = {
    grid: { nx: 2, ny: 1, cell_m: 10 },
    manning: 0.03,
    edges: { north: "wall", south: "wall", west: "wall", east: "wall" },
    rain: [{ t_s: 0, mm_h: null }],
    inflows: [],
  } as unknown as Scene;
  await assert.rejects(makeEngine(module, scene, new Float32Array(2), 1), /rain point 1: mm_h/);
});

// The same case and constant as `native_bits_match_the_wasm_build` in Rust.
test("the WASM solver gives the same bits as the native one", async () => {
  const module = readFileSync(new URL("../src/cauce.wasm", import.meta.url));
  const [nx, ny] = [24, 16];
  const scene = {
    grid: { nx, ny, cell_m: 10 },
    manning: 0.04,
    edges: { north: "wall", south: "open", west: "wall", east: "wall" },
    rain: [{ t_s: 0, mm_h: 50 }],
    inflows: [],
  } as unknown as Scene;
  const bed = Float32Array.from(
    { length: nx * ny },
    (_, k) => 2 * (ny - Math.floor(k / nx)) + Math.abs((k % nx) - 11) + (k % 7) / 8,
  );
  const engine = await makeEngine(module, scene, bed, 1);
  engine.advanceTo(900);
  assert.equal(engine.bits(), 0x47162df1e184d3aen);
});
