// Packs computed frames for the page. The input is one byte per cell (water class),
// frame after frame, every 1/144 of the event; an unfinished run is accepted.
// node scripts/pack.ts <event id> <rain factor> <frames.raw>
// <frames.raw>.sha256 must hold the fingerprint taken when computing (scripts/inputs.ts).
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { packAsync, WHOLE } from "../src/frames.ts";
import { parseScene } from "../src/scene.ts";
import { fingerprint, scoreSha } from "./inputs.ts";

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
const made = readFileSync(`${raw}.sha256`, "utf8").trim();
if (made !== fingerprint(dir)) throw new Error("these frames were computed from other inputs or by another engine");
// The native program notes its settings: an approximate run is never published.
if (existsSync(`${raw}.engine`)) {
  const note = JSON.parse(readFileSync(`${raw}.engine`, "utf8")) as { factor: number; film_m: number | null };
  if (note.film_m !== null) throw new Error("computed with --film-mm: not exact, not published");
  if (note.factor !== Number(factor)) throw new Error(`computed with factor ${note.factor}, not ${factor}`);
}
writeFileSync(join(dir, `${name}.bin`), await packAsync(frames));
// A finished run is compared with the satellite footprint, by the same raw file.
let score: string | undefined;
if (count === WHOLE && existsSync(join(dir, "height.u16"))) {
  score = execFileSync("cargo", ["run", "--release", "--locked", "-q", "-p", "cauce-scene", "--", "score", dir, resolve(raw!)], {
    cwd: join(import.meta.dirname, "../.."),
  }).toString();
  console.log(score);
}
writeFileSync(
  join(dir, `${name}.json`),
  JSON.stringify({ factor: Number(factor), frames: count, made_from: made, score, scored_with: score && scoreSha(dir) }),
);
console.log(`${name}: ${count} frames`);
