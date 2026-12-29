// Copies the published events next to the page and writes their index.
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { publishable, type Packed } from "../src/range.ts";
import { fingerprint, scoreSha } from "./inputs.ts";

const from = join(import.meta.dirname, "../../data/events");
const to = join(import.meta.dirname, "../public/events");

rmSync(to, { recursive: true, force: true });
mkdirSync(to, { recursive: true });

// Rain factors computed ahead of time (scripts/pack.ts).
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
      // The page shows one event and has no way to choose: ship only that one, so a
      // phone does not download the others (Licantén waits for that choice).
      .slice(0, 1)
  : [];
// Frames from another terrain, forcing or engine must not be shown.
const packed = (id: string): Packed[] => {
  const now = fingerprint(join(from, id));
  return factorsOf(id).map((factor) => {
    const file = join(from, id, `frames-${Math.round(factor * 100)}.json`);
    const json = JSON.parse(readFileSync(file, "utf8")) as Packed & { made_from?: string; scored_with?: string };
    if (json.made_from !== now) throw new Error(`${id}: frames of factor ${factor} are stale; recompute them`);
    if (json.score && json.scored_with !== scoreSha(join(from, id))) {
      throw new Error(`${id}: the score of factor ${factor} is stale; pack the frames again`);
    }
    return json;
  });
};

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
  // CAUCE_PREVIEW=1 lets an unfinished run be looked at on this machine; CI never sets it.
  const computed = packed(id);
  const scores = process.env.CAUCE_PREVIEW ? [] : publishable(computed);
  return { id, title: scene.title, factors: factorsOf(id), scores };
});
writeFileSync(join(to, "index.json"), JSON.stringify(index));
