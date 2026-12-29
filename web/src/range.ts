// An event whose inflow was estimated, never measured, is shown as a range: the same
// computation with less, the same and more water, and how each fares against the
// satellite (rule in CONTRATO.md).

export const SCENARIOS = [0.5, 1, 1.5];

/** For each cell, in how many of the scenarios there is water. */
export function combine(scenarios: Uint8Array[]): Uint8Array<ArrayBuffer> {
  const out = new Uint8Array(scenarios[0]!.length);
  for (const classes of scenarios) {
    classes.forEach((c, i) => {
      if (c) out[i]!++;
    });
  }
  return out;
}

/** How many scenarios reach a place, and between which times. */
export function spread(times: (number | null)[]): { n: number; first: number; last: number } {
  const reached = times.filter((t) => t !== null);
  return { n: reached.length, first: Math.min(...reached), last: Math.max(...reached) };
}

export interface Score {
  /** Share of the cells the satellite marked that the method floods. */
  hit: number;
  /** Share of the flooded cells that the satellite saw unmarked. */
  false: number;
  csi: number;
}
export interface Comparison {
  model: Score;
  /** Only the height above the river, fitted on this same event. */
  fitted: Score;
  /** Only the height above the river, flooding as many cells as the model. */
  equal: Score;
  won: boolean;
}

/** Reads what `cauce-scene score` prints for the maximum footprint. */
export function parseScore(text: string): Comparison {
  const view = text.split("== ").find((v) => v.startsWith("maximum footprint"));
  const row = (start: string, end: string): Score => {
    const line = view?.split("\n").find((l) => l.startsWith(start) && l.includes(end));
    const m = line?.match(/hit rate ([\d.]+) false alarm ratio ([\d.]+) CSI ([\d.]+)/);
    if (!m) throw new Error(`score: no line for ${start} ${end}`);
    return { hit: Number(m[1]), false: Number(m[2]), csi: Number(m[3]) };
  };
  const verdict = view?.match(/verdict: (the model beats both simple methods|the simple method wins)/)?.[1];
  if (!verdict) throw new Error("score: no verdict");
  return {
    model: row("model", ""),
    fitted: row("height", "(fitted)"),
    equal: row("height", "(equal area)"),
    won: verdict.startsWith("the model"),
  };
}

/** Lost scenarios where the only winner is the height fitted on the same footprint. */
export const onlyFitted = (scores: Comparison[]) => scores.filter((c) => !c.won && c.equal.csi < c.model.csi).length;

export interface Packed {
  factor: number;
  frames: number;
  score?: string;
}

/** Frames are published for all scenarios, complete and scored, or not at all. */
export function publishable(packed: Packed[]): Comparison[] {
  if (!packed.length) return [];
  const factors = packed.map((p) => p.factor).join(", ");
  if (factors !== SCENARIOS.join(", ")) throw new Error(`needs the scenarios ${SCENARIOS.join(", ")}, has ${factors}`);
  return packed.map((p) => {
    if (p.frames !== 145) throw new Error(`factor ${p.factor}: unfinished run`);
    if (!p.score) throw new Error(`factor ${p.factor}: not compared with the satellite footprint`);
    return parseScore(p.score);
  });
}
