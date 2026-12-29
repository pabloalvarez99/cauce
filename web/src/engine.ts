import type { Scene } from "./scene.ts";

/** What the page needs from a solver: run forward and read the depths. */
export interface Engine {
  advanceTo(t_s: number): void;
  depth(): Float32Array;
}
export type MakeEngine = (scene: Scene, terrain: Float32Array, rainFactor: number) => Promise<Engine>;
