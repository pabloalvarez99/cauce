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
  for (const heading of [s.townsNear, s.townsClose, s.townsNone]) assert.ok(page.includes(`## ${heading}\n`), heading);
  for (const line of [s.townsWhat, s.townsNearHow, s.townsCloseHow, s.townsNoneHow, s.townsNoDocs, s.townsOld]) assert.ok(flat.includes(line), line);
});

test("the towns, their groups and their documents are the ones of QUEBRADAS.md", () => {
  const towns = groupTowns(read("data/towns/atacama-places.csv"), read("data/towns/studies.csv"));
  const [, near = "", close = "", none = ""] = page.split(/^## /m);
  const rows = (section: string) =>
    section.split("\n").flatMap((l) => {
      const m = /^(?:\| |- )([^|]+?\))(?: \||$)/.exec(l);
      return m && !m[1]!.startsWith("Poblado") ? [[m[1]!, ...[...l.matchAll(/biblionumber=(\d+)/g)].map((x) => x[1]!)]] : [];
    });
  const of = (group: typeof towns.near, documents: boolean) =>
    group.map((t) => [`${t.place} (${t.comuna})`, ...(documents ? t.studies.map((d) => d.record) : [])]);
  assert.deepEqual(of(towns.near, true), rows(near));
  assert.deepEqual(of(towns.close, true), rows(close));
  assert.deepEqual(of(towns.none, false), rows(none));
});
