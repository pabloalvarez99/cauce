// data/towns/history.csv: what published records say of each listed place. A record
// either names the place, or its sector or ravine, or only its comuna. No record is not
// "never happened" (HISTORY.md).
import { parseCsv } from "./csv.ts";

export interface Past {
  /** A day, a month, or two days with a slash between. */
  date: string;
  scope: "place" | "sector" | "comuna";
  what: string;
  source: string;
  url: string;
}

const SCOPES: Record<string, Past["scope"]> = {
  "nombra este lugar": "place",
  "nombra el sector o la quebrada": "sector",
  "habla de la comuna, no de este lugar en particular": "comuna",
};

/** Records by `comuna/place`; a listed place with none has an empty list. */
export function histories(csv: string): Map<string, Past[]> {
  const [head = [], ...rows] = parseCsv(csv);
  const at = ["comuna", "place", "date", "scope", "what", "source", "url"].map((name) => {
    const i = head.indexOf(name);
    if (i < 0) throw new Error(`history.csv lacks ${name}`);
    return i;
  });
  const out = new Map<string, Past[]>();
  for (const cells of rows) {
    const [comuna, place, date, scope, what, source, url] = at.map((i) => cells[i]!) as [string, string, string, string, string, string, string];
    const key = `${comuna}/${place}`;
    const list = out.get(key) ?? [];
    out.set(key, list);
    // The line that says nothing was found has no scope.
    if (!scope) continue;
    const kind = SCOPES[scope];
    if (!kind) throw new Error(`history.csv: scope ${scope}`);
    list.push({ date, scope: kind, what, source, url });
  }
  return out;
}

/** "2015-03-24/2015-03-26" as the reader writes dates; a month stays a month. */
export function when(date: string, locale: string): string[] {
  return date.split("/").map((part) =>
    new Intl.DateTimeFormat(locale, { timeZone: "UTC", year: "numeric", month: "long", day: part.length > 7 ? "numeric" : undefined }).format(
      Date.parse(part),
    ),
  );
}
