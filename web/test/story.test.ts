// How long the water took in 2015 and 2023 belongs to the story of each event, never to
// a town or its sheet: a short ravine can bring water far sooner (CONTRATO.md).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { strings } from "../src/i18n.ts";
import { TIMES } from "./times.ts";

test("the travel times of past floods are in none of the page's own texts", () => {
  for (const lang of ["es", "en"] as const) {
    for (const [key, text] of Object.entries(strings[lang])) assert.doesNotMatch(text, TIMES, `${lang}.${key}`);
  }
  assert.doesNotMatch(readFileSync(new URL("../index.html", import.meta.url), "utf8"), TIMES);
});

test("the pattern catches the ways of writing them", () => {
  for (const text of ["entre 24 y 28 horas", "24–28 h", "24 to 28 hours", "unas 52 horas", "about 52 h", "demoró 50-52 h"]) {
    assert.match(text, TIMES);
  }
  for (const text of ["a 200 m o menos", "24 poblados", "2024", "de 23 tramos"]) assert.doesNotMatch(text, TIMES);
});
