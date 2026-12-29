import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { CELLS, damBreak, FRAMES } from "../src/dam.ts";
import { exact, G } from "../src/exact.ts";

test("Ritter's depth at the gate is four ninths of the reservoir", () => {
  const s = exact({ hl: 2, hr: 0 });
  assert.ok(Math.abs(s.depth(0, 3) - 8 / 9) < 1e-12);
  assert.equal(s.depth(2 * Math.sqrt(G * 2) * 3 + 0.01, 3), 0);
});

test("Stoker's bore satisfies mass conservation across the jump", () => {
  const s = exact({ hl: 2, hr: 0.5 });
  const hm = s.depth((s.front - 0.01) * 1, 1);
  const um = 2 * (Math.sqrt(G * 2) - Math.sqrt(G * hm));
  assert.ok(Math.abs(s.front * (hm - 0.5) - hm * um) < 1e-9);
});

test("the solver in the page stays close to both exact solutions", async () => {
  const module = readFileSync(new URL("../src/cauce.wasm", import.meta.url));
  for (const hr of [0, 0.5]) {
    const run = await damBreak(module, { hl: 2, hr });
    assert.equal(run.depths.length, FRAMES * CELLS);
    assert.ok(run.errors.at(-1)! < 0.015, `hr ${hr}: ${run.errors.at(-1)}`);
  }
});
