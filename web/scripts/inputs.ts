// Fingerprint of what a computation depends on. Names, texts and sources are left out,
// so that rewording a scene does not throw its frames away.
// node scripts/inputs.ts <event id> > <frames.raw>.sha256   (before computing)
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../src/scene.ts";

export function inputsSha(scene: Scene, terrain: Uint8Array): string {
  const { grid, manning, edges, rain, inflows, duration_s } = scene;
  const { offset_m, scale_m } = scene.terrain;
  return createHash("sha256")
    .update(JSON.stringify({ grid, manning, edges, rain, inflows, duration_s, offset_m, scale_m }))
    .update(terrain)
    .digest("hex");
}

export function eventSha(dir: string): string {
  const scene = JSON.parse(readFileSync(join(dir, "scene.json"), "utf8")) as Scene;
  return inputsSha(scene, readFileSync(join(dir, scene.terrain.file)));
}

if (process.argv[1] === import.meta.filename) {
  console.log(eventSha(join(import.meta.dirname, "../../data/events", process.argv[2]!)));
}
