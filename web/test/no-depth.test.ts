import assert from "node:assert/strict";
import { test } from "node:test";
import { strings } from "../src/i18n.ts";
import { classify, InvalidDepth } from "../src/water.ts";

test("an unusable depth is missing data, never dry", () => {
  for (const bad of [NaN, Infinity, -Infinity, -1]) assert.throws(() => classify(Float32Array.from([0, bad])), InvalidDepth);
  assert.deepEqual([...classify(Float32Array.from([0, -0, 0.25]))], [0, 0, 1]);
  assert.match(strings.es.noDepth, /^Sin dato\..*No significa que esté seco\.$/);
  assert.match(strings.en.noDepth, /^No data\..*does not mean dry\.$/);
});
