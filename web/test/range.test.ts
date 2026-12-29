import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { combine, parseScore, publishable, spread, onlyFitted } from "../src/range.ts";

// The format of crates/scene/src/score.rs.
const line = (name: string, hit: string, wrong: string, csi: string) =>
  `${name.padEnd(28)} H      1 M      1 F      1 | hit rate ${hit} false alarm ratio ${wrong} CSI ${csi} | flooded unseen 0`;
const text = [
  "== maximum footprint",
  line("model", "0.400", "0.700", "0.200"),
  line("height <= 3.5 m (fitted)", "0.600", "0.500", "0.375"),
  line("height <= 2.0 m (equal area)", "0.450", "0.650", "0.245"),
  line("empty map", "0.000", "0.000", "0.000"),
  "verdict: the simple method wins",
].join("\n");

test("three scenarios become a count per cell and a span of arrival times", () => {
  const cells = (...v: number[]) => Uint8Array.from(v);
  assert.deepEqual([...combine([cells(0, 0, 0, 1), cells(0, 0, 2, 3), cells(0, 1, 3, 3)])], [0, 1, 2, 3]);
  assert.deepEqual(spread([null, 7200, 3600]), { n: 2, first: 3600, last: 7200 });
  assert.equal(spread([null, null, null]).n, 0);
});

test("the comparison is read from the scorer and says who won", () => {
  assert.deepEqual(parseScore(text), {
    model: { hit: 0.4, false: 0.7, csi: 0.2 },
    fitted: { hit: 0.6, false: 0.5, csi: 0.375 },
    equal: { hit: 0.45, false: 0.65, csi: 0.245 },
    won: false,
  });
  assert.throws(() => parseScore(text.replace("verdict:", "")));
});

test("an estimated event is published with all three scenarios, finished and scored, or not at all", () => {
  const all = [0.5, 1, 1.5].map((factor) => ({ factor, frames: 145, score: text }));
  assert.equal(publishable(all).length, 3);
  assert.deepEqual(publishable([]), []);
  assert.throws(() => publishable(all.slice(1)), /scenarios/);
  assert.throws(() => publishable(all.map((p) => ({ ...p, frames: 100 }))), /unfinished/);
  assert.throws(() => publishable(all.map(({ score, ...p }) => p)), /footprint/);
});

test("what the real scorer prints can be read", (t) => {
  const dir = mkdtempSync(join(tmpdir(), "cauce-score-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  // A run that never floods anything, on the published Chañaral grids.
  const raw = join(dir, "dry.raw");
  writeFileSync(raw, new Uint8Array(500 * 300 * 145));
  const root = join(import.meta.dirname, "../..");
  const event = join(root, "data/events/atacama-2015-chanaral");
  const out = execFileSync("cargo", ["run", "--release", "--locked", "-q", "-p", "cauce-scene", "--", "score", event, raw], { cwd: root });
  const got = parseScore(out.toString());
  assert.deepEqual(got.model, { hit: 0, false: 0, csi: 0 });
  assert.ok(got.fitted.hit > 0 && got.fitted.csi > 0, "the fitted height method finds some of the mud");
  assert.equal(got.won, false);
});

test("a loss only against the height fitted on the footprint is told apart", () => {
  const score = (csi: number) => ({ hit: 0, false: 0, csi });
  const of = (model: number, fitted: number, equal: number) => ({ model: score(model), fitted: score(fitted), equal: score(equal), won: model > fitted && model > equal });
  assert.equal(onlyFitted([of(0.3, 0.4, 0.2), of(0.3, 0.4, 0.35), of(0.5, 0.4, 0.3)]), 1);
});
