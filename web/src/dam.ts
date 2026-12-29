import { checkDepth } from "./water.ts";
import { exact, type DamBreak } from "./exact.ts";
import type { Scene } from "./scene.ts";
import { makeEngine } from "./wasm-engine.ts";

export const LENGTH_M = 100;
export const CELLS = 200;
export const FRAMES = 121;

export interface DamRun extends DamBreak {
  duration: number;
  /** FRAMES * CELLS computed depths. */
  depths: Float32Array;
  /** Relative L1 difference from the exact solution at each frame. */
  errors: number[];
}

/** Runs the real solver until just before the wave reaches the end of the channel. */
export async function damBreak(module: BufferSource, { hl, hr }: DamBreak): Promise<DamRun> {
  const dx = LENGTH_M / CELLS;
  const solution = exact({ hl, hr });
  const fastest = Math.max(solution.front, Math.sqrt(9.80665 * hl));
  const duration = (0.9 * LENGTH_M) / 2 / fastest;
  const scene = {
    grid: { nx: CELLS, ny: 1, cell_m: dx },
    manning: 0,
    edges: { north: "wall", south: "wall", west: "wall", east: "wall" },
    rain: [],
    inflows: [],
  } as unknown as Scene;
  const at = (i: number) => (i + 0.5) * dx - LENGTH_M / 2;
  const still = Float64Array.from({ length: CELLS }, (_, i) => (at(i) < 0 ? hl : hr));
  const engine = await makeEngine(module, scene, new Float32Array(CELLS), 1, still);

  const depths = new Float32Array(FRAMES * CELLS);
  const errors: number[] = [];
  for (let f = 0; f < FRAMES; f++) {
    const t = (duration * f) / (FRAMES - 1);
    if (f) engine.advanceTo(t);
    const h = f ? engine.depth() : Float32Array.from(still);
    checkDepth(h);
    depths.set(h, f * CELLS);
    let difference = 0;
    let total = 0;
    h.forEach((v, i) => {
      const truth = solution.depth(at(i), t);
      difference += Math.abs(v - truth);
      total += truth;
    });
    errors.push(difference / total);
  }
  return { hl, hr, duration, depths, errors };
}
