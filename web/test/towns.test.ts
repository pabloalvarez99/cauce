import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { strings } from "../src/i18n.ts";
import { groupTowns } from "../src/towns.ts";

const read = (path: string) => readFileSync(new URL(`../../${path}`, import.meta.url), "utf8");
const page = read("QUEBRADAS.md");

test("the page names the towns with the words of QUEBRADAS.md", () => {
  const flat = page.replaceAll("**", "").replace(/\s+/g, " ");
  const s = strings.es;
  for (const heading of [s.townsTitle]) assert.ok(page.includes(`# ${heading}\n`), heading);
  for (const heading of [s.townsNear, s.townsClose, s.townsNone]) assert.ok(page.includes(`## ${heading}\n`), heading);
  for (const line of [s.townsWhat, s.townsNearHow, s.townsCloseHow, s.townsNoneHow]) assert.ok(flat.includes(line), line);
});

test("the three groups are the ones of QUEBRADAS.md", () => {
  const towns = groupTowns(read("data/towns/atacama-places.csv"));
  const [, near = "", close = "", none = ""] = page.split(/^## /m);
  const listed = (section: string) =>
    section.split("\n").flatMap((l) => /^(?:\| |- )([^|]+?\))(?: \||$)/.exec(l)?.[1] ?? []).filter((n) => !n.startsWith("Poblado"));
  assert.deepEqual(towns.near, listed(near));
  assert.deepEqual(towns.close, listed(close));
  assert.deepEqual(towns.none, listed(none));
});
