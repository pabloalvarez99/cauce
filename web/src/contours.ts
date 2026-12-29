// Marching squares: the relief is drawn as fine lines, never as colour.

/** Segments [x0, y0, x1, y1, ...] in cell-centre coordinates where the field crosses `level`. */
export function contour(z: Float32Array, nx: number, ny: number, level: number): number[] {
  const out: number[] = [];
  const at = (x: number, y: number) => z[y * nx + x]!;
  for (let y = 0; y + 1 < ny; y++) {
    for (let x = 0; x + 1 < nx; x++) {
      const a = at(x, y);
      const b = at(x + 1, y);
      const c = at(x + 1, y + 1);
      const d = at(x, y + 1);
      const p: number[] = [];
      const cross = (u: number, v: number, x0: number, y0: number, dx: number, dy: number) => {
        if (u >= level !== v >= level) {
          const t = (level - u) / (v - u);
          p.push(x0 + t * dx, y0 + t * dy);
        }
      };
      cross(a, b, x, y, 1, 0);
      cross(b, c, x + 1, y, 0, 1);
      cross(d, c, x, y + 1, 1, 0);
      cross(a, d, x, y, 0, 1);
      if (p.length === 4) out.push(...p);
      else if (p.length === 8) {
        // Saddle: the cell mean decides which corners stay connected.
        const joined = (a + b + c + d) / 4 >= level === a >= level;
        const [tx, ty, rx, ry, bx, by, lx, ly] = p as [number, number, number, number, number, number, number, number];
        if (joined) out.push(tx, ty, rx, ry, bx, by, lx, ly);
        else out.push(tx, ty, lx, ly, rx, ry, bx, by);
      }
    }
  }
  return out;
}

/** A round contour interval giving at most `most` lines over the range. */
export function interval(range: number, most = 24): number {
  const steps = [5, 10, 20, 25, 50, 100, 200, 250, 500, 1000];
  return steps.find((s) => range / s <= most) ?? 2000;
}
