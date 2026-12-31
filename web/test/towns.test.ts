import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { strings } from "../src/i18n.ts";
import { channelCheck, fill } from "../src/channel.ts";
import { channel, decodeTown } from "../src/town-map.ts";
import { groupTowns } from "../src/towns.ts";
import { histories, when } from "../src/history.ts";
import { plans } from "../src/plans.ts";
import { TIMES } from "./times.ts";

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
    group.map((t) => [`${t.place} (${t.comuna})`, ...(documents ? t.studies!.map((d) => d.record) : [])]);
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
    const c = check.towns.get(`${t.comuna}/${t.locality}/${t.place}`);
    assert.ok(c, t.place);
    const cell = c.official ? `encontramos ${c.found} de ${c.official}` : "el mapa oficial no dibuja ninguno a 500 m o menos";
    assert.ok(page.includes(`| ${t.place} (${t.comuna}) | ${cell} |`), `${t.place}: ${cell}`);
    assert.equal(c.found + c.missing, c.official, t.place);
  }
});

const REGIONS = [
  { places: "atacama", check: "channel-all", maps: "maps" },
  { places: "antofagasta", check: "antofagasta-channel-all", maps: "maps-antofagasta" },
  { places: "coquimbo", check: "coquimbo-channel-all", maps: "maps-coquimbo" },
];

test("in every region each place has its own name, map, counts and history", () => {
  const past = histories(read("data/towns/history.csv"));
  const seen = new Set<string>();
  for (const region of REGIONS) {
    const towns = groupTowns(read(`data/towns/${region.places}-places.csv`));
    const all = [...towns.near, ...towns.close, ...towns.none];
    const key = (t: { comuna: string; locality: string; place: string }) => `${t.comuna}/${t.locality}/${t.place}`;
    // The value of the list picks one place, and only that one.
    assert.equal(new Set(all.map((t) => t.id)).size, all.length, region.places);
    const check = channelCheck(read(`data/towns/${region.check}.csv`));
    assert.deepEqual([...check.towns.keys()].sort(), all.map(key).sort(), region.places);
    const dir = new URL(`../../data/towns/${region.maps}/`, import.meta.url);
    const maps = readdirSync(dir).map((slug) => key(JSON.parse(readFileSync(new URL(`${slug}/meta.json`, dir), "utf8"))));
    assert.deepEqual(maps.sort(), all.map(key).sort(), region.maps);
    for (const t of all) {
      seen.add(`${t.comuna}/${t.place}`);
      assert.ok(past.has(`${t.comuna}/${t.place}`), t.name);
    }
  }
  assert.deepEqual([...past.keys()].sort(), [...seen].sort());
});

test("every evacuation plan is of a listed place, with the sector and edition it has printed", () => {
  const listed = new Set(REGIONS.flatMap((r) => {
    const t = groupTowns(read(`data/towns/${r.places}-places.csv`));
    return [...t.near, ...t.close, ...t.none].map((x) => `${x.comuna}/${x.locality}/${x.place}`);
  }));
  const found = plans(read("data/towns/plans.csv"));
  const page = read("EVACUATION.md");
  assert.equal(found.size, 13);
  assert.ok(page.includes(`${found.size} of the 151 listed places`));
  assert.ok(read("README.md").replace(/\s+/g, " ").includes(`evacuation plans for ${found.size} of the places`));
  // The one route drawn on a plan that crosses a watercourse drawn on it.
  assert.deepEqual([...found].filter(([, list]) => list.some((p) => p.crosses)).map(([key, list]) => [key, list[0]!.crosses]), [["LA SERENA/ISLÓN/ISLÓN", "Santa Gracia"]]);
  // The one plan whose drawn route took a debris flow after its edition.
  assert.deepEqual([...found].filter(([, list]) => list.some((p) => p.hit)).map(([key, list]) => [key, list[0]!.hit, list[0]!.hit_streets]), [["COQUIMBO/CRUZ DE CAÑA/CRUZ DE CAÑA", "2026-07-19/2026-07-20", "avenida Cruz de Caña"]]);
  for (const [key, list] of found) {
    assert.ok(listed.has(key), key);
    for (const p of list) {
      assert.match(p.edition, /^20\d\d-(0[1-9]|1[0-2])$/, key);
      const id = /^https:\/\/bibliogrd\.senapred\.gob\.cl\/handle\/1671\/(\d+)$/.exec(p.record)?.[1];
      assert.ok(id && p.url.startsWith(`https://bibliogrd.senapred.gob.cl/bitstream/handle/1671/${id}/`), key);
      const row = page.split("\n").find((line) => line.startsWith(`| ${p.sector}`)) ?? "";
      assert.ok(row.endsWith(` | ${when(p.edition, "en-GB")[0]} | [${id}](${p.record}) |`), `EVACUATION.md: ${p.sector}`);
      // Whoever looks the sector up in the table reads, before the link, where its drawn route must not be taken.
      const warned = p.crosses ? `Do not cross the ${p.crosses} ravine` : p.hit ? `Do not use its stretch along ${p.hit_streets.replace("avenida ", "")} street in an emergency` : "";
      assert.ok(warned ? row.includes(`**${warned}`) && row.includes("even if it looks dry") : !row.includes("**"), `EVACUATION.md, warning in the row: ${p.sector}`);
    }
  }
});

test("a record is dated as written, and tells no travel time", () => {
  for (const r of [...histories(read("data/towns/history.csv")).values()].flat()) {
    assert.match(r.date, /^\d{4}-\d\d(-\d\d(\/\d{4}-\d\d-\d\d)?)?$/);
    assert.match(r.url, /^https:\/\//);
    assert.doesNotMatch(r.what, TIMES);
  }
  assert.deepEqual(when("2015-03", "es-CL"), ["marzo de 2015"]);
  assert.deepEqual(when("2015-03-24/2015-03-26", "en-GB"), ["24 March 2015", "26 March 2015"]);
});

test("beside the date of the numbers, both languages say what to do if one fails", () => {
  assert.equal(strings.es.sosFail, "Si un número no contesta o pudo cambiar, llama al 132 o al 133.");
  assert.equal(strings.en.sosFail, "If a number does not answer or may have changed, call 132 or 133.");
});

test("where a dip in the road is named, it is not a way out in an emergency, dry or not", () => {
  for (const town of ["LA-SERENA", "OVALLE", "VICUNA"]) {
    const said = readFileSync(new URL(`../../docs/pueblos/${town}.md`, import.meta.url), "utf8").replace(/\s+/g, " ");
    assert.ok(said.includes("**No cruces un badén con agua, tampoco cuando amaina. En una emergencia no lo cruces, aunque se vea seco, ni para llegar al Punto de Encuentro.**"), town);
  }
});
