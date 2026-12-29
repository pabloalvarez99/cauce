//! Depression filling, D8 flow directions, accumulation and catchments.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::Grid;

/// Where each cell drains, after filling depressions.
#[derive(Clone, Debug)]
pub struct Drainage {
    /// Elevation with every depression raised to its spill level.
    pub filled: Grid<f64>,
    /// Downstream cell; `None` for cells that leave the grid.
    pub down: Vec<Option<u32>>,
    /// Every cell, each one before the cell it drains to.
    pub order: Vec<u32>,
}

#[derive(PartialEq)]
struct Level(f64, u64);

impl Eq for Level {}
impl PartialOrd for Level {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Level {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0).then(self.1.cmp(&other.1))
    }
}

/// Priority-flood from the grid edges (Barnes, Lehman & Mulla 2014), followed by
/// steepest descent. Cells on flats and in filled depressions drain towards the
/// cell the flood reached them from, so every path ends on the edge.
///
/// Cells with `outlet[k] == true` also leave the grid (the sea).
///
/// # Panics
/// If the grid has more than `u32::MAX` cells or `outlet` has the wrong length.
pub fn drain(elevation: &Grid<f64>, outlet: &[bool]) -> Drainage {
    let n = elevation.data.len();
    assert!(u32::try_from(n).is_ok(), "grid too large");
    assert_eq!(outlet.len(), n);
    let mut filled = elevation.clone();
    let mut parent: Vec<Option<u32>> = vec![None; n];
    let mut seen = vec![false; n];
    let mut heap = BinaryHeap::new();
    let mut stamp = 0u64;
    for k in 0..n {
        if outlet[k] || elevation.on_edge(k) {
            seen[k] = true;
            heap.push((Reverse(Level(elevation.data[k], stamp)), k));
            stamp += 1;
        }
    }
    let mut popped = Vec::with_capacity(n);
    while let Some((Reverse(Level(z, _)), k)) = heap.pop() {
        popped.push(k as u32);
        for (m, _) in elevation.neighbours(k) {
            if !seen[m] {
                seen[m] = true;
                filled.data[m] = elevation.data[m].max(z);
                parent[m] = Some(k as u32);
                heap.push((Reverse(Level(filled.data[m], stamp)), m));
                stamp += 1;
            }
        }
    }
    let mut down = vec![None; n];
    for k in 0..n {
        let Some(from) = parent[k] else { continue };
        let z = filled.data[k];
        let mut best = (0.0, from);
        for (m, dist) in filled.neighbours(k) {
            let slope = (z - filled.data[m]) / dist;
            if slope > best.0 {
                best = (slope, m as u32);
            }
        }
        down[k] = Some(best.1);
    }
    // Upstream-first order (Kahn).
    let mut waiting = vec![0u32; n];
    for d in down.iter().flatten() {
        waiting[*d as usize] += 1;
    }
    let mut order: Vec<u32> = popped
        .iter()
        .rev()
        .copied()
        .filter(|&k| waiting[k as usize] == 0)
        .collect();
    let mut head = 0;
    while head < order.len() {
        if let Some(d) = down[order[head] as usize] {
            waiting[d as usize] -= 1;
            if waiting[d as usize] == 0 {
                order.push(d);
            }
        }
        head += 1;
    }
    Drainage {
        filled,
        down,
        order,
    }
}

/// Lowest cell of every depression deeper than `min_depth` and larger than
/// `min_cells`: closed basins, such as salt flats, that keep their water. Pass
/// them to [`drain`] as outlets so they do not spill into the next catchment.
pub fn closed_basins(
    elevation: &Grid<f64>,
    drainage: &Drainage,
    min_depth: f64,
    min_cells: usize,
) -> Vec<usize> {
    let depth = |k: usize| drainage.filled.data[k] - elevation.data[k];
    let mut seen = vec![false; elevation.data.len()];
    let mut sinks = Vec::new();
    let mut stack = Vec::new();
    for start in 0..elevation.data.len() {
        if seen[start] || depth(start) <= 0.0 {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let (mut cells, mut deepest, mut bottom) = (0, 0.0f64, start);
        while let Some(k) = stack.pop() {
            cells += 1;
            deepest = deepest.max(depth(k));
            if elevation.data[k] < elevation.data[bottom] {
                bottom = k;
            }
            for (m, _) in elevation.neighbours(k) {
                if !seen[m] && depth(m) > 0.0 {
                    seen[m] = true;
                    stack.push(m);
                }
            }
        }
        if deepest >= min_depth && cells >= min_cells {
            sinks.push(bottom);
        }
    }
    sinks
}

impl Drainage {
    /// Sum of `weight` over each cell and everything upstream of it.
    pub fn accumulate(&self, weight: &[f64]) -> Vec<f64> {
        let mut total = weight.to_vec();
        for &k in &self.order {
            if let Some(d) = self.down[k as usize] {
                total[d as usize] += total[k as usize];
            }
        }
        total
    }

    /// Length in cells of the path from every cell to `outlet`, with each step
    /// scaled by `cost(cell)`; `None` for cells that do not drain through it.
    pub fn distance_to(&self, outlet: usize, cost: impl Fn(usize) -> f64) -> Vec<Option<f64>> {
        let nx = self.filled.nx;
        let mut out = vec![None; self.down.len()];
        out[outlet] = Some(0.0);
        for &k in self.order.iter().rev() {
            let k = k as usize;
            if k == outlet {
                continue;
            }
            let Some(d) = self.down[k] else { continue };
            let d = d as usize;
            if let Some(below) = out[d] {
                let diagonal = k % nx != d % nx && k / nx != d / nx;
                let step = if diagonal {
                    core::f64::consts::SQRT_2
                } else {
                    1.0
                };
                out[k] = Some(below + step * cost(k));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rough(nx: usize, ny: usize) -> Grid<f64> {
        let mut s = 0x9e37_79b9_7f4a_7c15u64;
        let data = (0..nx * ny)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                (s % 50) as f64
            })
            .collect();
        Grid::new(nx, ny, data)
    }

    #[test]
    fn tilted_plane_accumulates_along_columns() {
        // Falls only towards the south, with walls too far to matter.
        let g = Grid::new(5, 6, (0..30).map(|k| 100.0 - (k / 5) as f64).collect());
        let d = drain(&g, &[false; 30]);
        let a = d.accumulate(&[1.0; 30]);
        // Interior column 2: row j holds itself plus the j - 1 interior cells above.
        for j in 1..6 {
            assert!(a[j * 5 + 2] >= j as f64, "row {j}: {}", a[j * 5 + 2]);
        }
    }

    #[test]
    fn every_cell_reaches_the_edge_and_nothing_is_lost() {
        let g = rough(60, 40);
        let d = drain(&g, &vec![false; 2400]);
        assert_eq!(d.order.len(), 2400);
        for start in 0..2400 {
            let (mut k, mut steps) = (start, 0);
            while let Some(m) = d.down[k] {
                assert!(d.filled.data[m as usize] <= d.filled.data[k]);
                k = m as usize;
                steps += 1;
                assert!(steps <= 2400, "cycle from {start}");
            }
            assert!(g.on_edge(k));
        }
        let a = d.accumulate(&vec![1.0; 2400]);
        let leaving: f64 = (0..2400)
            .filter(|&k| d.down[k].is_none())
            .map(|k| a[k])
            .sum();
        assert_eq!(leaving, 2400.0);
    }

    #[test]
    fn a_deep_depression_keeps_its_water() {
        #[rustfmt::skip]
        let g = Grid::new(5, 5, vec![
            90.0, 90.0, 90.0, 90.0, 90.0,
            90.0, 50.0, 50.0, 50.0, 90.0,
            90.0, 50.0, 10.0, 50.0, 90.0,
            90.0, 50.0, 50.0, 50.0, 90.0,
            90.0, 90.0, 70.0, 90.0, 90.0,
        ]);
        let first = drain(&g, &[false; 25]);
        let sinks = closed_basins(&g, &first, 30.0, 4);
        assert_eq!(sinks, vec![12]);
        let mut outlet = vec![false; 25];
        outlet[12] = true;
        let second = drain(&g, &outlet);
        assert_eq!(second.accumulate(&[1.0; 25])[22], 1.0);
        assert!(closed_basins(&g, &first, 100.0, 4).is_empty());
    }

    #[test]
    fn a_pit_is_filled_to_its_spill_level() {
        #[rustfmt::skip]
        let g = Grid::new(5, 5, vec![
            9.0, 9.0, 9.0, 9.0, 9.0,
            9.0, 5.0, 5.0, 5.0, 9.0,
            9.0, 5.0, 1.0, 5.0, 9.0,
            9.0, 5.0, 5.0, 5.0, 9.0,
            9.0, 9.0, 7.0, 9.0, 9.0,
        ]);
        let d = drain(&g, &[false; 25]);
        assert_eq!(d.filled.data[12], 7.0);
        assert_eq!(d.filled.data[6], 7.0);
        let a = d.accumulate(&[1.0; 25]);
        // All nine interior cells spill through the gap at (2, 4).
        assert!(a[22] >= 10.0, "{}", a[22]);
        let dist = d.distance_to(22, |_| 1.0);
        assert!((0..25).filter(|&k| dist[k].is_some()).count() >= 10);
    }
}
