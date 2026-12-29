import assert from "node:assert/strict";
import { test } from "node:test";
import { packAsync, unpackFrames } from "../src/frames.ts";

test("frames survive packing, and a truncated set is refused", async () => {
  const frames = [0, 1, 2].map((i) => Uint8Array.from({ length: 50 }, (_, k) => (k + i * 7) % 4));
  const packed = await packAsync(frames);
  assert.deepEqual(await unpackFrames(packed, 50), frames);
  await assert.rejects(unpackFrames(packed, 49), /length/);
});
