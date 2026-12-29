import { gunzipped, unpackFrames, WHOLE } from "./frames.ts";
import { combine } from "./range.ts";
import { decodeTerrain, parseScene, type Scene } from "./scene.ts";
import { arrivals, classify, InvalidDepth } from "./water.ts";

export interface Load {
  id: string;
  base: string;
  /** Rain factors with published frames, one per scenario; none while nothing is computed. */
  factors: number[];
}
export type Message =
  | { type: "scene"; scene: Scene; terrain: Float32Array; observed: Uint8Array | null; frames: number }
  /** `classes` counts the scenarios with water; `arrivals` is by scenario, then by place. */
  | { type: "frame"; t: number; classes: Uint8Array; arrivals: (number | null)[][] }
  | { type: "error"; message: string; noDepth: boolean };

const post = (m: Message, transfer: Transferable[] = []) => postMessage(m, { transfer });

type Source = (i: number) => Uint8Array;

/** Real events play frames computed ahead of time (cauce-run, scripts/pack.ts). */
async function open({ id, base, factors }: Load) {
  if (import.meta.env.DEV && id === "synthetic") {
    const { synthetic } = await import("./dev-engine.ts");
    const runs = factors.map((f) => synthetic(f));
    const sources: Source[] = runs.map(({ engine, scene }) => (i) => {
      engine.advanceTo((scene.duration_s * i) / 144);
      return classify(engine.depth());
    });
    return { scene: runs[0]!.scene, terrain: runs[0]!.terrain, observed: null, count: 145, sources };
  }
  const get = async (name: string) => {
    const r = await fetch(`${base}events/${id}/${name}`);
    if (!r.ok) throw new Error(`${name}: ${r.status}`);
    return r;
  };
  const bytes = async (name: string) => new Uint8Array(await (await get(name)).arrayBuffer());
  const grid = async (name: string) => gunzipped(await bytes(`${name}.gz`));
  const scene = parseScene(await (await get("scene.json")).json());
  const terrain = decodeTerrain((await grid(scene.terrain.file)).buffer, scene);
  const observed = scene.observed ? await grid(scene.observed.file) : null;
  if (observed && observed.length !== terrain.length) throw new Error("observed: length");
  const all = await Promise.all(
    factors.map(async (f) => unpackFrames(await bytes(`frames-${Math.round(f * 100)}.bin`), terrain.length)),
  );
  if (all.some((frames) => !frames.length || frames.length > WHOLE)) throw new Error("frames: count");
  const count = all.length ? Math.min(...all.map((frames) => frames.length)) : 0;
  const sources: Source[] = all.map((frames) => (i) => frames[i]!);
  return { scene, terrain, observed, count, sources };
}

addEventListener("message", async (e: MessageEvent<Load>) => {
  try {
    const { scene, terrain, observed, count, sources } = await open(e.data);
    post({ type: "scene", scene, terrain, observed, frames: count });
    const seen: (number | null)[][] = sources.map(() => scene.places.map(() => null));
    for (let i = 0; i < count; i++) {
      const t = (scene.duration_s * i) / (WHOLE - 1);
      const scenarios = sources.map((source, s) => {
        const classes = source(i).slice();
        // The sea is not a flood.
        terrain.forEach((z, k) => {
          if (z <= 0) classes[k] = 0;
        });
        arrivals(classes, scene.grid.nx, scene.places, t, seen[s]!);
        return classes;
      });
      const classes = combine(scenarios);
      post({ type: "frame", t, classes, arrivals: seen.map((s) => [...s]) }, [classes.buffer]);
    }
  } catch (error) {
    post({ type: "error", message: String(error), noDepth: error instanceof InvalidDepth });
  }
});
