import { gunzipped, unpackFrames, WHOLE } from "./frames.ts";
import { decodeTerrain, parseScene, type Scene } from "./scene.ts";
import { arrivals, classify } from "./water.ts";

export interface Load {
  id: string;
  base: string;
  rainFactor: number;
  /** False while no frames are published for this event. */
  computed: boolean;
}
export type Message =
  | { type: "scene"; scene: Scene; terrain: Float32Array; observed: Uint8Array | null; frames: number }
  | { type: "frame"; t: number; classes: Uint8Array; arrivals: (number | null)[] }
  | { type: "error"; message: string };

const post = (m: Message, transfer: Transferable[] = []) => postMessage(m, { transfer });

type Source = (i: number) => Uint8Array;

/** Real events play frames computed ahead of time (scripts/frames.ts). */
async function open({ id, base, rainFactor, computed }: Load) {
  if (import.meta.env.DEV && id === "synthetic") {
    const { scene, terrain, engine } = (await import("./dev-engine.ts")).synthetic(rainFactor);
    const frame: Source = (i) => {
      engine.advanceTo((scene.duration_s * i) / 144);
      return classify(engine.depth());
    };
    return { scene, terrain, observed: null, count: 145, frame };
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
  const file = `frames-${Math.round(rainFactor * 100)}.bin`;
  const frames = computed ? await unpackFrames(await bytes(file), terrain.length) : [];
  if (observed && observed.length !== terrain.length) throw new Error("observed: length");
  if (frames.length > WHOLE || (computed && !frames.length)) throw new Error("frames: count");
  const frame: Source = (i) => frames[i]!;
  return { scene, terrain, observed, count: frames.length, frame };
}

addEventListener("message", async (e: MessageEvent<Load>) => {
  try {
    const { scene, terrain, observed, count, frame } = await open(e.data);
    post({ type: "scene", scene, terrain, observed, frames: count });
    const seen: (number | null)[] = scene.places.map(() => null);
    for (let i = 0; i < count; i++) {
      const t = (scene.duration_s * i) / (WHOLE - 1);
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
