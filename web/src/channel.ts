// data/towns/channel-check.csv: the computed lines beside the official river network,
// at the 200 m rule of CHANNEL_CHECK.md.

export interface Counts {
  match: number;
  extra: number;
  computed: number;
  official: number;
  missing: number;
}

export function channelCheck(csv: string) {
  const [head = "", ...rows] = csv.trim().split(/\r?\n/);
  const columns = head.split(",");
  // Only the last column is quoted, and it is not used.
  const column = (cells: string[], name: string) => {
    const i = columns.indexOf(name);
    if (i < 0) throw new Error(`channel-check.csv lacks ${name}`);
    return cells[i]!;
  };
  const total: Counts = { match: 0, extra: 0, computed: 0, official: 0, missing: 0 };
  const towns = new Map<string, Counts>();
  let places = 0;
  for (const row of rows) {
    const cells = row.split(",");
    if (column(cells, "tolerance_m") !== "200") continue;
    const n = (name: string) => Number(column(cells, name));
    const [match, extra, missing] = [n("computed_match"), n("computed_extra"), n("official_missing")];
    const counts = { match, extra, missing, computed: match + extra, official: n("official_covered") + missing };
    for (const key of Object.keys(total) as (keyof Counts)[]) total[key] += counts[key];
    places++;
    // A place with no line in either map tests nothing: it stays "not checked".
    if (counts.computed || counts.official) towns.set(`${column(cells, "comuna")}/${column(cells, "place")}`, counts);
  }
  return { places, total, towns };
}

export const fill = (text: string, values: object) =>
  text.replace(/\{(\w+)\}/g, (_, key: string) => String((values as Record<string, unknown>)[key]));
