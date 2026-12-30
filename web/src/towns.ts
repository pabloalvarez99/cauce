// The towns of one region of data/towns, in the three groups of QUEBRADAS.md. Distance to the nearer
// of two lines, the official network or ours: not a hazard level (CONTRATO.md).
export interface Study {
  record: string;
  year: string;
  kind: "map" | "report";
  url: string;
}
export interface Town {
  place: string;
  locality: string;
  comuna: string;
  /** The place, with its locality when the comuna has two places of one name. */
  name: string;
  /** Tells it apart in the list of its region: with the comuna when another has the name. */
  id: string;
  /** Which layer the nearest watercourse to the blocks is on, and how far it is. */
  nearest: { line: "official" | "computed" | "both"; metres: number } | undefined;
  /** Undefined where nobody has searched for documents yet. */
  studies: Study[] | undefined;
}
export interface Towns {
  near: Town[];
  close: Town[];
  none: Town[];
}
export const GROUPS = ["near", "close", "none"] as const;

const RECORD = "https://catalogobiblioteca.sernageomin.cl/cgi-bin/koha/opac-detail.pl?biblionumber=";

/** Rows as objects. Every column read here comes before the first one that can hold a comma. */
export function table<K extends string>(csv: string, wanted: K[]): Record<K, string>[] {
  const [head = "", ...rows] = csv.trim().split(/\r?\n/);
  const names = head.split(",");
  const at = wanted.map((name) => {
    const i = names.indexOf(name);
    if (i < 0) throw new Error(`no column ${name}`);
    return i;
  });
  return rows.map((row) => {
    const cells = row.split(",");
    return Object.fromEntries(wanted.map((name, i) => [name, cells[at[i]!]!])) as Record<K, string>;
  });
}

function nearest(line: string, metres: string): Town["nearest"] {
  if (!line) return undefined;
  if (line !== "official" && line !== "computed" && line !== "both") throw new Error(`nearest_line: ${line}`);
  return { line, metres: Number(metres) };
}

export function groupTowns(places: string, studies?: string): Towns {
  const documents = studies === undefined ? undefined : table(studies, ["place", "catalog_record", "year", "kind"]);
  const towns: Towns = { near: [], close: [], none: [] };
  const rows = table(places, ["place", "locality", "comuna", "people_within_200_m", "people_within_500_m", "nearest_line", "nearest_m"]);
  // The page says the list goes by how many people live near.
  rows.sort((a, b) => Number(b.people_within_500_m) - Number(a.people_within_500_m));
  for (const row of rows) {
    const twice = rows.filter((r) => r.comuna === row.comuna && r.place === row.place).length > 1;
    const group = Number(row.people_within_200_m) > 0 ? towns.near : Number(row.people_within_500_m) > 0 ? towns.close : towns.none;
    group.push({
      place: row.place,
      locality: row.locality,
      comuna: row.comuna,
      name: twice ? `${row.place}, ${row.locality}` : row.place,
      id: rows.some((r) => r.place === row.place && r.comuna !== row.comuna) ? `${row.place}/${row.comuna}` : twice ? `${row.place}, ${row.locality}` : row.place,
      nearest: nearest(row.nearest_line, row.nearest_m),
      studies: documents
        ?.filter((d) => d.place === row.place)
        .map((d) => ({ record: d.catalog_record, year: d.year, kind: d.kind === "map" ? "map" : "report", url: RECORD + d.catalog_record })),
    });
  }
  return towns;
}
