import assert from "node:assert/strict";
import { test } from "node:test";
import { classify } from "../../src/water.ts";

// Found by an audit: an unusable depth was drawn as dry ground.
test("the browser does not classify NaN depth as dry", () => {
  assert.throws(() => classify(Float32Array.from([0, 0.25, NaN])));
});
