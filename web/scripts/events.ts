// Copies the published events next to the page and writes their index.
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const from = join(import.meta.dirname, "../../data/events");
const to = join(import.meta.dirname, "../public/events");

rmSync(to, { recursive: true, force: true });
mkdirSync(to, { recursive: true });

const ids = existsSync(from)
  ? readdirSync(from).filter((id) => existsSync(join(from, id, "scene.json"))).sort()
  : [];
const index = ids.map((id) => {
  cpSync(join(from, id), join(to, id), { recursive: true });
  const scene = JSON.parse(readFileSync(join(from, id, "scene.json"), "utf8")) as { title: unknown };
  // Rain factors computed ahead of time (scripts/frames.ts); none means the page computes.
  const factors = readdirSync(join(from, id))
    .flatMap((f) => /^frames-(\d+)\.bin$/.exec(f)?.[1] ?? [])
    .map((percent) => Number(percent) / 100)
    .sort((a, b) => a - b);
  return { id, title: scene.title, factors };
});
writeFileSync(join(to, "index.json"), JSON.stringify(index));
