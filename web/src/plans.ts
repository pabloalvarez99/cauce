// SENAPRED's evacuation plans for mudflows (data/towns/plans.csv): the sector and the edition
// printed on each. Whether it is still in force is not known, and the page says so.
import { table } from "./towns.ts";

export interface Plan {
  sector: string;
  /** Year and month, as printed on the plan. */
  edition: string;
  record: string;
  url: string;
  /** The ravine that the route drawn on the plan crosses, or nothing. */
  crosses: string;
  /** When a debris flow came down after the edition, and the streets of the drawn route it ran along, or nothing. */
  hit: string;
  hit_streets: string;
}

/** The plans of each place, by comuna, locality and place. */
export function plans(csv: string): Map<string, Plan[]> {
  const out = new Map<string, Plan[]>();
  for (const { comuna, locality, place, ...plan } of table(csv, ["comuna", "locality", "place", "sector", "edition", "record", "url", "crosses", "hit", "hit_streets"])) {
    const key = `${comuna}/${locality}/${place}`;
    out.set(key, [...(out.get(key) ?? []), plan]);
  }
  return out;
}
