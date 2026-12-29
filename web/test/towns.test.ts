import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { strings } from "../src/i18n.ts";
import { channelCheck, fill } from "../src/channel.ts";
import { channel, decodeTown } from "../src/town-map.ts";
import { groupTowns } from "../src/towns.ts";

const read = (path: string) => readFileSync(new URL(`../../${path}`, import.meta.url), "utf8");
const page = read("QUEBRADAS.md");

test("the page names the towns with the words of QUEBRADAS.md", () => {
  const flat = page.replaceAll("**", "").replace(/\s+/g, " ");
  const s = strings.es;
  for (const heading of [s.townsNear, s.townsClose, s.townsNone]) assert.ok(page.includes(`## ${heading}\n`), heading);
  // The longer lines of QUEBRADAS.md are said here in shorter sentences (test/plain.test.ts).
  for (const line of [s.townsNearHow, s.townsCloseHow, s.townsNoDocs]) assert.ok(flat.includes(line), line);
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

test("every town on the list has its map, of the size it says", () => {
  const towns = groupTowns(read("data/towns/atacama-places.csv"), read("data/towns/studies.csv"));
  const dir = new URL("../../data/towns/maps/", import.meta.url);
  const maps = readdirSync(dir).map((slug) => {
    const file = (name: string) => readFileSync(new URL(`${slug}/${name}`, dir));
    const meta = JSON.parse(file("meta.json").toString());
    const grids = decodeTown(Buffer.concat([file("terrain.u16"), file("lines.u8"), file("blocks.u8"), file("official.u8")]), meta);
    assert.ok(grids.blocks.includes(1), slug);
    return `${meta.place} (${meta.comuna})`;
  });
  const listed = [...towns.near, ...towns.close, ...towns.none].map((t) => `${t.place} (${t.comuna})`);
  assert.deepEqual(maps.sort(), listed.sort());
});

test("the drawn line joins neighbouring cells, without doubling corners", () => {
  assert.deepEqual(channel(Uint8Array.from([1, 1, 0, 1]), 2, 2), [0, 0, 1, 0, 1, 0, 1, 1]);
  assert.deepEqual(channel(Uint8Array.from([0, 1, 1, 0]), 2, 2), [1, 0, 0, 1]);
});

test("the emergency numbers and their names are the ones of data/emergency.csv", () => {
  const rows = read("data/emergency.csv").trim().split("\n").slice(1).map((l) => l.split(","));
  const named = Object.entries(strings.es).filter(([k]) => /^n\d+$/.test(k)).map(([k, v]) => [k.slice(1), v]);
  assert.deepEqual(rows.map((r) => [r[0], r[1]]).sort(), named.sort());
  assert.deepEqual(Object.keys(strings.en).sort(), Object.keys(strings.es).sort());
});

test("the header's numbers and the comparison with the official map say what QUEBRADAS.md says", () => {
  const flat = page.replaceAll("**", "").replace(/\s+/g, " ");
  const s = strings.es;
  const day = read("data/emergency.csv").trim().split("\n")[1]!.split(",").at(-1)!.split("-").reverse().join("-");
  for (const n of ["131", "132", "133", "130", "134", "137"]) assert.ok(flat.includes(`${n} ${s[`s${n}` as keyof typeof s]}`), n);
  assert.ok(flat.includes(`consultados el ${day}`));
  const check = channelCheck(read("data/towns/channel-all.csv"));
  const { total } = check;
  assert.ok(flat.includes(`encontramos ${total.found} de ${total.official} cauces oficiales: se nos escapan ${total.missing}, y ${total.extra} tramos calculados no están`));
  const said = fill(s.channelAll, { places: check.places, ...total });
  for (const part of [`Comparamos ${check.places} poblados`, `tiene ${total.official} cauces`, `escaparon: ${total.missing}.`, `${total.extra} tramos que no`, "Nadie lo revisó en terreno"]) {
    assert.ok(said.includes(part), part);
  }
});

test("every town says what QUEBRADAS.md says about its official watercourses", () => {
  const check = channelCheck(read("data/towns/channel-all.csv"));
  const towns = groupTowns(read("data/towns/atacama-places.csv"), read("data/towns/studies.csv"));
  for (const t of [...towns.near, ...towns.close, ...towns.none]) {
    const c = check.towns.get(`${t.comuna}/${t.place}`);
    assert.ok(c, t.place);
    const cell = c.official ? `encontramos ${c.found} de ${c.official}` : "el mapa oficial no dibuja ninguno a 500 m o menos";
    assert.ok(page.includes(`| ${t.place} (${t.comuna}) | ${cell} |`), `${t.place}: ${cell}`);
    assert.equal(c.found + c.missing, c.official, t.place);
  }
});
