// The towns of data/towns, in the three groups of QUEBRADAS.md. Distance to a line
// computed from the terrain and nothing else: not a hazard level (CONTRATO.md).
export interface Study {
  record: string;
  year: string;
  kind: "map" | "report";
  url: string;
}
export interface Town {
  place: string;
  comuna: string;
  studies: Study[];
}
export interface Towns {
  near: Town[];
  close: Town[];
  none: Town[];
}
export const GROUPS = ["near", "close", "none"] as const;

const RECORD = "https://catalogobiblioteca.sernageomin.cl/cgi-bin/koha/opac-detail.pl?biblionumber=";

/** Rows as objects. Every column read here comes before the first one that can hold a comma. */
function table<K extends string>(csv: string, wanted: K[]): Record<K, string>[] {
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

export function groupTowns(places: string, studies: string): Towns {
  const documents = table(studies, ["place", "catalog_record", "year", "kind"]);
  const towns: Towns = { near: [], close: [], none: [] };
  for (const row of table(places, ["place", "comuna", "people_within_200_m", "people_within_500_m"])) {
    const group = Number(row.people_within_200_m) > 0 ? towns.near : Number(row.people_within_500_m) > 0 ? towns.close : towns.none;
    group.push({
      place: row.place,
      comuna: row.comuna,
      studies: documents
        .filter((d) => d.place === row.place)
        .map((d) => ({ record: d.catalog_record, year: d.year, kind: d.kind === "map" ? "map" : "report", url: RECORD + d.catalog_record })),
    });
  }
  return towns;
}
