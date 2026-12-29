import assert from "node:assert/strict";
import { test } from "node:test";
import { contour, interval } from "../src/contours.ts";

test("a tilted plane gives a straight line at the exact height", () => {
  const z = Float32Array.from({ length: 20 }, (_, i) => i % 5); // height = x
  const s = contour(z, 5, 4, 2.5);
  assert.equal(s.length, 3 * 4);
  for (let i = 0; i < s.length; i += 2) assert.equal(s[i], 2.5);
});

test("a saddle gives two segments and no level outside the field gives none", () => {
  const z = Float32Array.from([1, 0, 0, 1]);
  assert.equal(contour(z, 2, 2, 0.5).length, 8);
  assert.equal(contour(z, 2, 2, 2).length, 0);
});

test("the interval keeps the line count bounded", () => {
  for (const range of [3, 180, 900, 4200]) assert.ok(range / interval(range) <= 24);
});
