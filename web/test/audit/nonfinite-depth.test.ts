import assert from "node:assert/strict";
import { test } from "node:test";
import { classify } from "../../src/water.ts";

// Run explicitly while this audit finding is open.
test("the browser does not classify NaN depth as dry", () => {
  assert.throws(() => classify(Float32Array.from([0, 0.25, NaN])));
});
