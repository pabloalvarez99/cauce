import type { Engine } from "./engine.ts";
import { checkForcing, type Scene } from "./scene.ts";

interface Exports {
  memory: WebAssembly.Memory;
  cauce_buffer(len: number): number;
  cauce_new(nx: number, ny: number, dx: number, bed: number, open: number, manning: number, factor: number): number;
  cauce_fill(run: number, depth: number): number;
  cauce_rain(run: number, t: number, mm_h: number): void;
  cauce_inflow(run: number, cell: number): void;
  cauce_inflow_point(run: number, t: number, m3_s: number): void;
  cauce_advance(run: number, t: number): number;
}

/** The Rust solver, given the scene's terrain and forcing. */
export async function makeEngine(
  module: BufferSource,
  scene: Scene,
  terrain: Float32Array,
  rainFactor: number,
  still?: Float64Array,
): Promise<Engine & { bits(): bigint }> {
  checkForcing(scene);
  const wasm = (await WebAssembly.instantiate(module)).instance.exports as unknown as Exports;
  const { nx, ny, cell_m } = scene.grid;
  const n = nx * ny;
  const bed = wasm.cauce_buffer(n);
  new Float64Array(wasm.memory.buffer, bed, n).set(terrain);
  const { north, south, west, east } = scene.edges;
  const open = [north, south, west, east].reduce((bits, edge, i) => bits | (edge === "open" ? 1 << i : 0), 0);
  const run = wasm.cauce_new(nx, ny, cell_m, bed, open, scene.manning, rainFactor);
  if (!run) throw new Error("the solver rejected the grid");
  if (still) {
    const pointer = wasm.cauce_buffer(n);
    new Float64Array(wasm.memory.buffer, pointer, n).set(still);
    if (!wasm.cauce_fill(run, pointer)) throw new Error("the solver rejected the water");
  }
  for (const p of scene.rain) wasm.cauce_rain(run, p.t_s, p.mm_h);
  for (const inflow of scene.inflows) {
    wasm.cauce_inflow(run, inflow.row * nx + inflow.col);
    for (const p of inflow.series) wasm.cauce_inflow_point(run, p.t_s, p.m3_s);
  }
  let depth = new Float32Array(n);
  let exact = new Float64Array(0);
  return {
    advanceTo(t) {
      const pointer = wasm.cauce_advance(run, t);
      // The memory may have moved while the solver ran.
      exact = new Float64Array(wasm.memory.buffer, pointer, n).slice();
      depth = Float32Array.from(exact);
    },
    depth: () => depth,
    // FNV-1a over the f64 bit patterns, to compare with a native run.
    bits: () =>
      new BigUint64Array(exact.buffer).reduce(
        (h, d) => BigInt.asUintN(64, (h ^ d) * 0x100000001b3n),
        0xcbf29ce484222325n,
      ),
  };
}
