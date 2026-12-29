// The towns of data/towns, in the three groups of QUEBRADAS.md. Distance to a line
// computed from the terrain and nothing else: not a hazard level (CONTRATO.md).
export interface Towns {
  near: string[];
  close: string[];
  none: string[];
}

export function groupTowns(csv: string): Towns {
  const [head = "", ...rows] = csv.trim().split(/\r?\n/);
  const names = head.split(",");
  const column = (name: string) => {
    const i = names.indexOf(name);
    if (i < 0) throw new Error(`no column ${name}`);
    return i;
  };
  const [place, comuna, at200, at500] = ["place", "comuna", "people_within_200_m", "people_within_500_m"].map(column) as [number, number, number, number];
  const towns: Towns = { near: [], close: [], none: [] };
  for (const row of rows) {
    const cells = row.split(",");
    // The columns read here all come before the only one that could hold a comma.
    const group = Number(cells[at200]) > 0 ? towns.near : Number(cells[at500]) > 0 ? towns.close : towns.none;
    group.push(`${cells[place]} (${cells[comuna]})`);
  }
  return towns;
}
