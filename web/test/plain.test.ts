// Read aloud to an older person: our own sentences stay under 15 words and use no
// technical units. SENAPRED's words, licence notices and official names are quoted as
// they are, and the dam and method texts are the page's technical end.
import assert from "node:assert/strict";
import { test } from "node:test";
import { strings } from "../src/i18n.ts";

const AS_WRITTEN = /^(sign\d|do\d|signsTitle|doTitle|stay\w+|dem|credit|n\d+|dam\w+|method|floodAgain|unsure|noCross|floodAny|floodShort|licantenShort|fromEdge)$/;

test("our own sentences have fewer than 15 words and no technical units", () => {
  const long: string[] = [];
  for (const lang of ["es", "en"] as const) {
    for (const [key, text] of Object.entries(strings[lang])) {
      if (AS_WRITTEN.test(key)) continue;
      for (const sentence of text.split(/(?<=[.!?])\s+/)) {
        const words = sentence.split(/\s+/).filter((w) => /[\p{L}\p{N}{]/u.test(w));
        if (words.length >= 15) long.push(`${lang}.${key} (${words.length}): ${sentence}`);
        if (/km²|m²|m³|CSI/.test(sentence)) long.push(`${lang}.${key}: unit in ${sentence}`);
      }
    }
  }
  assert.deepEqual(long, []);
});
