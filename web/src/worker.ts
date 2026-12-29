import type { Engine, MakeEngine } from "./engine.ts";
import { decodeTerrain, parseScene, type Scene } from "./scene.ts";
import { arrivals, classify } from "./water.ts";

export interface Load {
  id: string;
  base: string;
  rainFactor: number;
}
export type Message =
  | { type: "scene"; scene: Scene; terrain: Float32Array; frames: number }
  | { type: "frame"; t: number; classes: Uint8Array; arrivals: (number | null)[] }
  | { type: "error"; message: string };

const FRAMES = 144;
const post = (m: Message, transfer: Transferable[] = []) => postMessage(m, { transfer });

// Set when the solver bindings land; until then only the development scene can run.
const makeEngine: MakeEngine | null = null;

async function open({ id, base, rainFactor }: Load): Promise<{ scene: Scene; terrain: Float32Array; engine: Engine }> {
  if (import.meta.env.DEV && id === "synthetic") {
    return (await import("./dev-engine.ts")).synthetic(rainFactor);
  }
  const get = async (name: string) => {
    const r = await fetch(`${base}events/${id}/${name}`);
    if (!r.ok) throw new Error(`${name}: ${r.status}`);
    return r;
  };
  const scene = parseScene(await (await get("scene.json")).json());
  const terrain = decodeTerrain(await (await get(scene.terrain.file)).arrayBuffer(), scene);
  if (!makeEngine) throw new Error("no solver");
  const make: MakeEngine = makeEngine;
  return { scene, terrain, engine: await make(scene, terrain, rainFactor) };
}

addEventListener("message", async (e: MessageEvent<Load>) => {
  try {
    const { scene, terrain, engine } = await open(e.data);
    post({ type: "scene", scene, terrain, frames: FRAMES + 1 });
    const seen: (number | null)[] = scene.places.map(() => null);
    for (let i = 0; i <= FRAMES; i++) {
      const t = (scene.duration_s * i) / FRAMES;
      engine.advanceTo(t);
      const classes = classify(engine.depth());
      arrivals(classes, scene.grid.nx, scene.places, t, seen);
      post({ type: "frame", t, classes, arrivals: [...seen] }, [classes.buffer]);
    }
  } catch (error) {
    post({ type: "error", message: String(error) });
  }
});
