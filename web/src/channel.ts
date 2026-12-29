// data/towns/channel-all.csv: every town's computed lines beside the official river
// network, as CHANNEL_CHECK.md measures it.

export interface Counts {
  official: number;
  found: number;
  missing: number;
  extra: number;
}

export function channelCheck(csv: string) {
  const [head = "", ...rows] = csv.trim().split(/\r?\n/);
  const columns = head.split(",");
  // Only the last column is quoted, and it is not used.
  const column = (cells: string[], name: string) => {
    const i = columns.indexOf(name);
    if (i < 0) throw new Error(`channel-all.csv lacks ${name}`);
    return cells[i]!;
  };
  const total: Counts = { official: 0, found: 0, missing: 0, extra: 0 };
  const towns = new Map<string, Counts>();
  for (const row of rows) {
    const cells = row.split(",");
    const n = (name: string) => Number(column(cells, name));
    const counts = { official: n("official"), found: n("found"), missing: n("missing"), extra: n("computed_extra") };
    for (const key of Object.keys(total) as (keyof Counts)[]) total[key] += counts[key];
    towns.set(`${column(cells, "comuna")}/${column(cells, "locality")}/${column(cells, "place")}`, counts);
  }
  return { places: towns.size, total, towns };
}

export const fill = (text: string, values: object) =>
  text.replace(/\{(\w+)\}/g, (_, key: string) => String((values as Record<string, unknown>)[key]));
