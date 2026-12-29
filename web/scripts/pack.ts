// Packs computed frames for the page. The input is one byte per cell (water class),
// frame after frame, every 1/144 of the event; an unfinished run is accepted.
// node scripts/pack.ts <event id> <rain factor> <frames.raw>
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { packAsync } from "../src/frames.ts";
import { parseScene } from "../src/scene.ts";

const [id, factor, raw] = process.argv.slice(2);
const dir = join(import.meta.dirname, "../../data/events", id!);
const json = readFileSync(join(dir, "scene.json"));
const scene = parseScene(JSON.parse(json.toString()));
const cells = scene.grid.nx * scene.grid.ny;
const bytes = new Uint8Array(readFileSync(raw!));
const count = Math.floor(bytes.length / cells);
if (!count) throw new Error("no complete frame");
const frames = Array.from({ length: count }, (_, i) => bytes.subarray(i * cells, (i + 1) * cells));
const name = `frames-${Math.round(Number(factor) * 100)}`;
const inputs = createHash("sha256").update(json).update(readFileSync(join(dir, scene.terrain.file)));
writeFileSync(join(dir, `${name}.bin`), await packAsync(frames));
writeFileSync(
  join(dir, `${name}.json`),
  JSON.stringify({ factor: Number(factor), frames: count, inputs_sha256: inputs.digest("hex") }),
);
console.log(`${name}: ${count} frames`);
