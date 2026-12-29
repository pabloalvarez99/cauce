// Copies the published events next to the page and writes their index.
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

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

// An event without frames would keep a phone computing for hours: it is not published.
const ids = existsSync(from)
  ? readdirSync(from)
      .filter((id) => existsSync(join(from, id, "scene.json")) && factorsOf(id).length)
      .sort()
  : [];
// Frames computed from another scene or terrain must not be shown under these words.
for (const id of ids) {
  const read = (name: string) => readFileSync(join(from, id, name));
  const scene = JSON.parse(read("scene.json").toString()) as { terrain: { file: string } };
  const now = createHash("sha256").update(read("scene.json")).update(read(scene.terrain.file)).digest("hex");
  for (const factor of factorsOf(id)) {
    const made = JSON.parse(read(`frames-${Math.round(factor * 100)}.json`).toString()) as { inputs_sha256: string };
    if (made.inputs_sha256 !== now) throw new Error(`${id}: frames of factor ${factor} are stale; recompute them`);
  }
}

const index = ids.map((id) => {
  cpSync(join(from, id), join(to, id), { recursive: true });
  const scene = JSON.parse(readFileSync(join(from, id, "scene.json"), "utf8")) as { title: unknown };
  return { id, title: scene.title, factors: factorsOf(id) };
});
writeFileSync(join(to, "index.json"), JSON.stringify(index));
