// Time of the WASM solver as the page runs it, on a V-shaped valley with rain.
// node scripts/bench.ts [simulated hours]
import { readFileSync } from "node:fs";
import type { Scene } from "../src/scene.ts";
import { makeEngine } from "../src/wasm-engine.ts";

const hours = Number(process.argv[2] ?? 1);
const module = readFileSync(new URL("../src/cauce.wasm", import.meta.url));
console.log("cells\tseconds\tseconds_per_simulated_hour\tmax_depth_m");
for (const side of [64, 128, 256, 384]) {
  const scene = {
    grid: { nx: side, ny: side, cell_m: 30 },
    manning: 0.04,
    edges: { north: "wall", south: "open", west: "wall", east: "wall" },
    rain: [{ t_s: 0, mm_h: 10 }],
    inflows: [],
  } as unknown as Scene;
  // 10 % down the valley, 30 % up its sides, with bumps a cell cannot smooth out.
  const terrain = Float32Array.from({ length: side * side }, (_, i) => {
    const x = i % side;
    const y = (i / side) | 0;
    return (side - y) * 3 + Math.abs(x - side / 2) * 9 + 2 * Math.sin(x * 1.7) * Math.sin(y * 2.3);
  });
  const engine = await makeEngine(module, scene, terrain, 1);
  const start = performance.now();
  engine.advanceTo(hours * 3600);
  const s = (performance.now() - start) / 1000;
  const deepest = engine.depth().reduce((a, b) => Math.max(a, b), 0);
  console.log(`${side * side}\t${s.toFixed(1)}\t${(s / hours).toFixed(1)}\t${deepest.toFixed(2)}`);
}
