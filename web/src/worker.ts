import wasmUrl from "./cauce.wasm?url";
import type { Engine } from "./engine.ts";
import { unpackFrames } from "./frames.ts";
import { decodeTerrain, parseScene, type Scene } from "./scene.ts";
import { makeEngine } from "./wasm-engine.ts";
import { arrivals, classify } from "./water.ts";

export interface Load {
  id: string;
  base: string;
  rainFactor: number;
  /** Play the frames stored with the event instead of computing them here. */
  stored: boolean;
}
export type Message =
  | { type: "scene"; scene: Scene; terrain: Float32Array; observed: Uint8Array | null; frames: number }
  | { type: "frame"; t: number; classes: Uint8Array; arrivals: (number | null)[] }
  | { type: "error"; message: string };

const FRAMES = 144;
const post = (m: Message, transfer: Transferable[] = []) => postMessage(m, { transfer });

type Source = (i: number) => Uint8Array;

async function open({ id, base, rainFactor, stored }: Load) {
  const get = async (name: string) => {
    const r = await fetch(`${base}events/${id}/${name}`);
    if (!r.ok) throw new Error(`${name}: ${r.status}`);
    return r;
  };
  const bytes = async (name: string) => new Uint8Array(await (await get(name)).arrayBuffer());
  const computed = (scene: Scene, engine: Engine): Source => (i) => {
    engine.advanceTo((scene.duration_s * i) / FRAMES);
    return classify(engine.depth());
  };
  if (import.meta.env.DEV && id === "synthetic") {
    const { scene, terrain, engine } = (await import("./dev-engine.ts")).synthetic(rainFactor);
    return { scene, terrain, observed: null, count: FRAMES + 1, frame: computed(scene, engine) };
  }
  const scene = parseScene(await (await get("scene.json")).json());
  const terrain = decodeTerrain((await bytes(scene.terrain.file)).buffer, scene);
  const observed = scene.observed ? await bytes(scene.observed.file) : null;
  if (stored) {
    const packed = await bytes(`frames-${Math.round(rainFactor * 100)}.bin`);
    const frames = await unpackFrames(packed, terrain.length);
    return { scene, terrain, observed, count: frames.length, frame: ((i) => frames[i]!) as Source };
  }
  const module = await (await fetch(wasmUrl)).arrayBuffer();
  const engine = await makeEngine(module, scene, terrain, rainFactor);
  return { scene, terrain, observed, count: FRAMES + 1, frame: computed(scene, engine) };
}

addEventListener("message", async (e: MessageEvent<Load>) => {
  try {
    const { scene, terrain, observed, count, frame } = await open(e.data);
    post({ type: "scene", scene, terrain, observed, frames: count });
    const seen: (number | null)[] = scene.places.map(() => null);
    for (let i = 0; i < count; i++) {
      const t = (scene.duration_s * i) / (count - 1);
      const classes = frame(i).slice();
      // The sea is not a flood.
      terrain.forEach((z, k) => {
        if (z <= 0) classes[k] = 0;
      });
      arrivals(classes, scene.grid.nx, scene.places, t, seen);
      post({ type: "frame", t, classes, arrivals: [...seen] }, [classes.buffer]);
    }
  } catch (error) {
    post({ type: "error", message: String(error) });
  }
});
