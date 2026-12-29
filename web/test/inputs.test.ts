import assert from "node:assert/strict";
import { test } from "node:test";
import { inputsSha } from "../scripts/inputs.ts";
import type { Scene } from "../src/scene.ts";

const scene = {
  grid: { nx: 2, ny: 1, cell_m: 30 },
  terrain: { file: "t", offset_m: 0, scale_m: 1 },
  manning: 0.03,
  limits: { es: "a", en: "a" },
} as unknown as Scene;

test("the fingerprint follows the physics and ignores the words", () => {
  const terrain = new Uint8Array([1, 0, 2, 0]);
  const sha = inputsSha(scene, terrain);
  assert.equal(inputsSha({ ...scene, limits: { es: "b", en: "b" } }, terrain), sha);
  assert.notEqual(inputsSha({ ...scene, manning: 0.05 }, terrain), sha);
  assert.notEqual(inputsSha(scene, new Uint8Array([1, 0, 3, 0])), sha);
});
