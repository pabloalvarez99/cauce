// Runs an event on the WASM solver ahead of time, so that a phone only has to play it.
// node scripts/frames.ts <event id> <rain factor> [work dir]
// Frames are written as they are computed (raw, one byte per cell) and, at the end,
// packed next to the scene: XOR with the previous frame, then gzip.
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { packAsync } from "../src/frames.ts";
import { decodeTerrain, parseScene } from "../src/scene.ts";
import { classify } from "../src/water.ts";
import { makeEngine } from "../src/wasm-engine.ts";
import { inputsSha } from "./inputs.ts";

const FRAMES = 144;
const [id, factorArg = "1", work = join(import.meta.dirname, "../../target/frames")] = process.argv.slice(2);
const factor = Number(factorArg);
const dir = join(import.meta.dirname, "../../data/events", id!);
const json = readFileSync(join(dir, "scene.json"));
const scene = parseScene(JSON.parse(json.toString()));
const terrainBytes = readFileSync(join(dir, scene.terrain.file));
const terrain = decodeTerrain(new Uint8Array(terrainBytes).buffer, scene);
const module = readFileSync(new URL("../src/cauce.wasm", import.meta.url));
const engine = await makeEngine(module, scene, terrain, factor);

mkdirSync(work, { recursive: true });
const name = `frames-${Math.round(factor * 100)}`;
const raw = join(work, `${id}-${name}.raw`);
writeFileSync(raw, "");
const inputs = inputsSha(scene, terrainBytes);
writeFileSync(`${raw}.sha256`, inputs);
const frames: Uint8Array[] = [];
const start = Date.now();
for (let i = 0; i <= FRAMES; i++) {
  engine.advanceTo((scene.duration_s * i) / FRAMES);
  const depth = engine.depth();
  const classes = classify(depth);
  frames.push(classes);
  appendFileSync(raw, classes);
  const deepest = depth.reduce((a, b) => Math.max(a, b), 0);
  const wet = classes.reduce((n, c) => n + (c ? 1 : 0), 0);
  console.log(`${i}/${FRAMES} wall ${((Date.now() - start) / 1000).toFixed(0)}s deepest ${deepest.toFixed(1)} m wet ${wet}`);
}
writeFileSync(join(dir, `${name}.bin`), await packAsync(frames));
writeFileSync(
  join(dir, `${name}.json`),
  JSON.stringify({
    factor,
    frames: frames.length,
    inputs_sha256: inputs,
  }),
);
