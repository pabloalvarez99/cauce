import wasmUrl from "./cauce.wasm?url";
import { damBreak } from "./dam.ts";
import type { DamBreak } from "./exact.ts";
import { InvalidDepth } from "./water.ts";

const module = fetch(wasmUrl).then((r) => r.arrayBuffer());

addEventListener("message", async (e: MessageEvent<DamBreak>) => {
  try {
    postMessage(await damBreak(await module, e.data));
  } catch (error) {
    console.error(error);
    postMessage(error instanceof InvalidDepth ? "noDepth" : null);
  }
});
