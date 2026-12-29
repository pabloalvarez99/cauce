// Fingerprint of what frames depend on: the physical inputs of the scene and the code
// that computed them. Names, texts and sources are left out, so that rewording a scene
// does not throw its frames away; changing the solver does.
// node scripts/inputs.ts <event id> > <frames.raw>.sha256
// Run it in the checkout the computing program was built from, before computing.
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../src/scene.ts";

const ROOT = join(import.meta.dirname, "../..");
// Whatever of these exists: the solver, the quadtree, both ways of running a scene and
// the depth classes a frame stores.
const ENGINE = ["crates/shallow/src", "crates/mesh/src", "crates/run/src", "crates/bindings/src", "web/src/water.ts"];

export function inputsSha(scene: Scene, terrain: Uint8Array): string {
  const { grid, manning, edges, rain, inflows, duration_s } = scene;
  const { offset_m, scale_m } = scene.terrain;
  return createHash("sha256")
    .update(JSON.stringify({ grid, manning, edges, rain, inflows, duration_s, offset_m, scale_m }))
    .update(terrain)
    .digest("hex");
}

/** Hashes source folders (their .rs files) and single files, skipping what is absent. */
function treeSha(paths: string[], root: string): string {
  const hash = createHash("sha256");
  for (const path of paths) {
    const at = join(root, path);
    if (!existsSync(at)) continue;
    const files = !statSync(at).isDirectory()
      ? [""]
      : (readdirSync(at, { recursive: true }) as string[]).filter((f) => f.endsWith(".rs")).sort();
    for (const file of files) {
      const text = readFileSync(join(at, file));
      hash.update(`${path}/${file}\0${text.length}\0`).update(text);
    }
  }
  return hash.digest("hex");
}

export const engineSha = (root = ROOT): string => treeSha(ENGINE, root);

/** What a stored score depends on besides the frames: the footprint, the height grid and the scorer. */
export const scoreSha = (dir: string, root = ROOT): string =>
  `${treeSha(["observed.u8", "height.u16"], dir)} ${treeSha(["crates/scene/src"], root)}`;

/** "<inputs> <engine>", as stored next to every set of frames. */
export function fingerprint(dir: string, root = ROOT): string {
  const scene = JSON.parse(readFileSync(join(dir, "scene.json"), "utf8")) as Scene;
  return `${inputsSha(scene, readFileSync(join(dir, scene.terrain.file)))} ${engineSha(root)}`;
}

if (process.argv[1] === import.meta.filename) {
  console.log(fingerprint(join(ROOT, "data/events", process.argv[2]!)));
}
