// Copies the published events next to the page and writes their index.
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { fingerprint } from "./inputs.ts";

const from = join(import.meta.dirname, "../../data/events");
const to = join(import.meta.dirname, "../public/events");

rmSync(to, { recursive: true, force: true });
mkdirSync(to, { recursive: true });

// Rain factors computed ahead of time (scripts/frames.ts).
const factorsOf = (id: string) =>
  readdirSync(join(from, id))
    .flatMap((f) => /^frames-(\d+)\.bin$/.exec(f)?.[1] ?? [])
    .map((percent) => Number(percent) / 100)
    .sort((a, b) => a - b);

// An event without frames still shows its terrain and footprint; the page never computes it.
const ids = existsSync(from)
  ? readdirSync(from)
      .filter((id) => existsSync(join(from, id, "scene.json")))
      .sort()
  : [];
// Frames from another terrain, forcing or engine must not be shown.
for (const id of ids) {
  const read = (name: string) => readFileSync(join(from, id, name));
  const now = fingerprint(join(from, id));
  for (const factor of factorsOf(id)) {
    const made = JSON.parse(read(`frames-${Math.round(factor * 100)}.json`).toString()) as { made_from?: string };
    if (made.made_from !== now) throw new Error(`${id}: frames of factor ${factor} are stale; recompute them`);
  }
}

const index = ids.map((id) => {
  const scene = JSON.parse(readFileSync(join(from, id, "scene.json"), "utf8")) as {
    title: unknown;
    terrain: { file: string };
    observed?: { file: string };
  };
  mkdirSync(join(to, id), { recursive: true });
  const frames = factorsOf(id).map((f) => `frames-${Math.round(f * 100)}.bin`);
  for (const file of ["scene.json", ...frames]) cpSync(join(from, id, file), join(to, id, file));
  // Hosts send binary files as they are, so the grids travel already compressed.
  for (const file of [scene.terrain.file, ...(scene.observed ? [scene.observed.file] : [])]) {
    writeFileSync(join(to, id, `${file}.gz`), gzipSync(readFileSync(join(from, id, file)), { level: 9 }));
  }
  return { id, title: scene.title, factors: factorsOf(id) };
});
writeFileSync(join(to, "index.json"), JSON.stringify(index));
