import wasmUrl from "./cauce.wasm?url";
import { damBreak } from "./dam.ts";
import type { DamBreak } from "./exact.ts";

const module = fetch(wasmUrl).then((r) => r.arrayBuffer());

addEventListener("message", async (e: MessageEvent<DamBreak>) => {
  try {
    postMessage(await damBreak(await module, e.data));
  } catch (error) {
    console.error(error);
    postMessage(null);
  }
});
