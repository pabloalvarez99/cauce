import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fingerprint, scoreSha } from "../scripts/inputs.ts";

test("the fingerprint follows the physics and the engine, and ignores the words", () => {
  const root = mkdtempSync(join(tmpdir(), "cauce-inputs-"));
  const scene = { terrain: { file: "t", offset_m: 0, scale_m: 1 }, manning: 0.03, limits: "a" };
  const write = (path: string, text: string) => writeFileSync(join(root, path), text);
  mkdirSync(join(root, "crates/shallow/src"), { recursive: true });
  write("crates/shallow/src/solver.rs", "one");
  write("scene.json", JSON.stringify(scene));
  write("t", "ab");
  const before = fingerprint(root, root);
  const changes = (path: string, text: string) => {
    write(path, text);
    return fingerprint(root, root) !== before;
  };

  assert.ok(!changes("scene.json", JSON.stringify({ ...scene, limits: "b" })));
  assert.ok(changes("scene.json", JSON.stringify({ ...scene, manning: 0.05 })));
  write("scene.json", JSON.stringify(scene));
  assert.ok(changes("t", "ac"));
  write("t", "ab");
  assert.ok(changes("crates/shallow/src/solver.rs", "two"));
  write("crates/shallow/src/solver.rs", "one");
  mkdirSync(join(root, "crates/mesh/src"), { recursive: true });
  assert.ok(changes("crates/mesh/src/lib.rs", ""));
  // A stored score also goes stale with the footprint, the height grid or the scorer.
  mkdirSync(join(root, "crates/scene/src"), { recursive: true });
  for (const path of ["observed.u8", "height.u16", "crates/scene/src/score.rs"]) {
    const scored = scoreSha(root, root);
    write(path, "new");
    assert.notEqual(scoreSha(root, root), scored, path);
  }
  rmSync(root, { recursive: true });
});
