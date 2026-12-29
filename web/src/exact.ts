// Dam break on a flat, frictionless channel: the two solutions known on paper.

export const G = 9.80665;

export interface DamBreak {
  /** Depth of still water behind the gate and ahead of it, metres; `hr` may be zero. */
  hl: number;
  hr: number;
}

/** Ritter (1892) onto dry ground, Stoker (1957) onto still water. */
export function exact({ hl, hr }: DamBreak): {
  /** Depth at `x` metres from the gate, `t` seconds after lifting it. */
  depth(x: number, t: number): number;
  /** Speed of the leading edge, m/s. */
  front: number;
} {
  const cl = Math.sqrt(G * hl);
  let hm = 0;
  let um = 2 * cl;
  let shock = 2 * cl;
  if (hr > 0) {
    // Depth of the middle state, by bisection on the velocity jump across the bore.
    let lo = hr;
    let hi = hl;
    for (let i = 0; i < 100; i++) {
      const h = (lo + hi) / 2;
      const fan = 2 * (cl - Math.sqrt(G * h));
      const bore = (h - hr) * Math.sqrt((0.5 * G * (h + hr)) / (h * hr));
      if (fan > bore) lo = h;
      else hi = h;
    }
    hm = lo;
    um = 2 * (cl - Math.sqrt(G * hm));
    shock = (hm * um) / (hm - hr);
  }
  const tail = um - Math.sqrt(G * hm);
  return {
    front: shock,
    depth(x, t) {
      if (t <= 0) return x < 0 ? hl : hr;
      const s = x / t;
      if (s <= -cl) return hl;
      if (s <= tail) return (2 * cl - s) ** 2 / (9 * G);
      return s <= shock ? hm : hr;
    },
  };
}
