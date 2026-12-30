// Every warning that was read on the way from the first link to what to do is in the block
// that the link now reaches.
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { strings } from "../src/i18n.ts";

const file = (name: string) => {
  const path = new URL(`../${name}`, import.meta.url);
  return existsSync(path) ? readFileSync(path, "utf8") : "";
};

test("the block reached by one tap holds every warning that was read before it", () => {
  const block = /<div id="do" tabindex="-1">([\s\S]*?)\n {8}<\/div>/.exec(file("index.html"))![1]!
    .replace("<!--todo-->", file("src/todo.html"))
    .replace("<!--known-->", file("src/known.html"));
  const keys = [...block.matchAll(/data-t="(\w+)"/g)].map((m) => m[1]);
  // In order, what stood between the top of #ravine and #do; «floodAgain» is notAgain, do5 and do6.
  const read = ["floodAny", "floodNight", "notAgain", "do5", "do6", "stayWeather", "stayAlerts", "signsTitle", "sign1", "sign2", "sign3", "sign4", "sign5"];
  assert.deepEqual(read.filter((key) => !keys.includes(key)), []);
  assert.ok(keys.indexOf("notAgain") < keys.indexOf("do6"), "not to go back because it dropped, before when to go back");
  for (const lang of ["es", "en"] as const) {
    const { notAgain, floodAgain } = strings[lang] as Record<string, string>;
    assert.ok(notAgain && floodAgain!.startsWith(`${notAgain} `), `${lang}: the same words`);
  }
});
