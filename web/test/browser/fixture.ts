// Copies of the built page with made-up data, to test what the published one cannot show.
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { packAsync, WHOLE } from "../../src/frames.ts";

export const DIST = join(import.meta.dirname, "../../dist");

function copy() {
  const root = mkdtempSync(join(tmpdir(), "cauce-page-"));
  cpSync(DIST, root, { recursive: true });
  const index = JSON.parse(readFileSync(join(root, "events/index.json"), "utf8")) as { id: string; factors: number[]; scores: object[] }[];
  const dir = join(root, "events", index[0]!.id);
  const { grid } = JSON.parse(readFileSync(join(dir, "scene.json"), "utf8")) as { grid: { nx: number; ny: number } };
  return { root, dir, index, grid, remove: () => rmSync(root, { recursive: true, force: true }) };
}

/** The first event with water in it: the three scenarios of an estimated inflow. */
export async function withWater(frames = WHOLE) {
  const page = copy();
  const water = new Uint8Array(page.grid.nx * page.grid.ny);
  water.fill(2, water.length / 2, water.length / 2 + 20 * page.grid.nx);
  const bytes = await packAsync(Array.from({ length: frames }, () => water));
  // Different figures per scenario, so that a mixed-up row shows.
  const of = (hit: number, wrong: number, csi: number) => ({ hit, false: wrong, csi });
  const scores = [
    { model: of(0.1, 0.9, 0.05), won: false },
    { model: of(0.4, 0.7, 0.2), won: false },
    { model: of(0.8, 0.2, 0.66), won: true },
  ].map((s) => ({ ...s, fitted: of(0.61, 0.51, 0.41), equal: of(0.52, 0.62, 0.31) }));
  for (const percent of [50, 100, 150]) writeFileSync(join(page.dir, `frames-${percent}.bin`), bytes);
  Object.assign(page.index[0]!, { factors: [0.5, 1, 1.5], scores });
  writeFileSync(join(page.root, "events/index.json"), JSON.stringify(page.index));
  return page;
}

/** Flat ground, no water; the satellite judged the right half and could not judge the left. */
export function halfUnseen() {
  const page = copy();
  const { nx, ny } = page.grid;
  const terrain = Buffer.alloc(2 * nx * ny);
  for (let i = 0; i < nx * ny; i++) terrain.writeUInt16LE(1000, 2 * i);
  const observed = Uint8Array.from({ length: nx * ny }, (_, i) => (i % nx < nx / 2 ? 255 : 0));
  writeFileSync(join(page.dir, "terrain.u16.gz"), gzipSync(terrain));
  writeFileSync(join(page.dir, "observed.u8.gz"), gzipSync(observed));
  return page;
}
