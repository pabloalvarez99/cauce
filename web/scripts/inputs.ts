// Fingerprint of what frames depend on: the physical inputs of the scene and the code
// that computed them. Names, texts and sources are left out, so that rewording a scene
// does not throw its frames away; changing the solver does.
// node scripts/inputs.ts <event id> > <frames.raw>.sha256
// Run it in the checkout the computing program was built from, before computing.
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../src/scene.ts";

const ROOT = join(import.meta.dirname, "../..");
// Whatever of these exists: the solver, the quadtree and the native frame program.
const ENGINE = ["crates/shallow", "crates/mesh", "crates/run"];

export function inputsSha(scene: Scene, terrain: Uint8Array): string {
  const { grid, manning, edges, rain, inflows, duration_s } = scene;
  const { offset_m, scale_m } = scene.terrain;
  return createHash("sha256")
    .update(JSON.stringify({ grid, manning, edges, rain, inflows, duration_s, offset_m, scale_m }))
    .update(terrain)
    .digest("hex");
}

export function engineSha(root = ROOT): string {
  const hash = createHash("sha256");
  for (const crate of ENGINE) {
    const src = join(root, crate, "src");
    if (!existsSync(src)) continue;
    const files = (readdirSync(src, { recursive: true }) as string[]).filter((f) => f.endsWith(".rs")).sort();
    for (const file of files) {
      const text = readFileSync(join(src, file));
      hash.update(`${crate}/${file}\0${text.length}\0`).update(text);
    }
  }
  return hash.digest("hex");
}

/** "<inputs> <engine>", as stored next to every set of frames. */
export function fingerprint(dir: string, root = ROOT): string {
  const scene = JSON.parse(readFileSync(join(dir, "scene.json"), "utf8")) as Scene;
  return `${inputsSha(scene, readFileSync(join(dir, scene.terrain.file)))} ${engineSha(root)}`;
}

if (process.argv[1] === import.meta.filename) {
  console.log(fingerprint(join(ROOT, "data/events", process.argv[2]!)));
}
