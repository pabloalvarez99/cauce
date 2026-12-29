// Depth becomes three classes. The data cannot support centimetres, so none are shown.

/** Lower limit of each class in metres: shallow, deep, very deep. */
export const CLASSES_M = [0.1, 0.5, 1.5] as const;

export function classify(depth: Float32Array, out = new Uint8Array(depth.length)): Uint8Array {
  for (let i = 0; i < depth.length; i++) {
    const h = depth[i]!;
    out[i] = h >= CLASSES_M[2] ? 3 : h >= CLASSES_M[1] ? 2 : h >= CLASSES_M[0] ? 1 : 0;
  }
  return out;
}

/** Records the first time water reaches each place or its eight neighbours. */
export function arrivals(
  classes: Uint8Array,
  nx: number,
  places: { col: number; row: number }[],
  t: number,
  seen: (number | null)[],
): void {
  const ny = classes.length / nx;
  places.forEach(({ col, row }, i) => {
    if (seen[i] != null) return;
    for (let y = Math.max(0, row - 1); y <= Math.min(ny - 1, row + 1); y++) {
      for (let x = Math.max(0, col - 1); x <= Math.min(nx - 1, col + 1); x++) {
        if (classes[y * nx + x]) seen[i] = t;
      }
    }
  });
}
