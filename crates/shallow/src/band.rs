//! The grid cut into bands of blocks: what is computed, and by which thread.
//!
//! A cell changes only if it or one of its four neighbours is above `dry`, because
//! no water crosses between two cells below it. A step has two stages, so only
//! cells within two of a wet one can change: a block with no wet cell in itself or
//! its eight neighbours is left alone, and the result has the same bits as if it
//! had been computed. Each band is independent within a stage, so the thread count
//! cannot change a bit either.

use crate::flux::{G, LANES, Lane, Side, interface, larger, smaller};
use crate::math::cbrt;
use crate::solver::{GHOST, Grid};

/// A stage that would leave a depth below this, in metres, is not taken: clipping it
/// to zero would create water. Anything above it is round-off.
const NEGATIVE_M: f64 = 1e-12;

/// Cells along each side of a block; a band is one row of blocks.
pub(crate) const BLOCK: usize = 8;

/// Columns `from..to` of a band that have to be computed.
pub(crate) type Run = (usize, usize);

/// Which blocks may change in the next step.
pub(crate) struct Activity {
    across: usize,
    down: usize,
    wet: Vec<bool>,
    pub active: Vec<bool>,
    /// Active columns of each band, as maximal runs.
    pub runs: Vec<Vec<Run>>,
}

impl Activity {
    pub fn new(grid: Grid) -> Self {
        let (across, down) = (grid.nx.div_ceil(BLOCK), grid.ny.div_ceil(BLOCK));
        Self {
            across,
            down,
            wet: vec![false; across * down],
            active: vec![false; across * down],
            runs: vec![Vec::new(); down],
        }
    }

    /// Finds the active blocks from the padded depth; all of them unless `skip`.
    pub fn scan(&mut self, grid: Grid, h: &[f64], dry: f64, skip: bool) {
        let s = grid.nx + 2 * GHOST;
        self.wet.fill(false);
        for j in 0..grid.ny {
            let row = &h[(j + GHOST) * s + GHOST..][..grid.nx];
            let wet = &mut self.wet[j / BLOCK * self.across..][..self.across];
            for (cells, wet) in row.chunks(BLOCK).zip(wet) {
                *wet |= cells.iter().any(|&h| h > dry);
            }
        }
        for by in 0..self.down {
            self.runs[by].clear();
            for bx in 0..self.across {
                let near = (by.saturating_sub(1)..(by + 2).min(self.down)).any(|y| {
                    (bx.saturating_sub(1)..(bx + 2).min(self.across))
                        .any(|x| self.wet[y * self.across + x])
                });
                let active = near || !skip;
                self.active[by * self.across + bx] = active;
                if active {
                    let (from, to) = (bx * BLOCK, ((bx + 1) * BLOCK).min(grid.nx));
                    match self.runs[by].last_mut() {
                        Some(run) if run.1 == from => run.1 = to,
                        _ => self.runs[by].push((from, to)),
                    }
                }
            }
        }
    }

    /// Inactive blocks next to active ones, whose cells the second stage reads.
    pub fn rim(&self, grid: Grid) -> impl Iterator<Item = (usize, usize, Run)> + '_ {
        (0..self.down * self.across).filter_map(move |b| {
            let (by, bx) = (b / self.across, b % self.across);
            let near = (by.saturating_sub(1)..(by + 2).min(self.down)).any(|y| {
                (bx.saturating_sub(1)..(bx + 2).min(self.across))
                    .any(|x| self.active[y * self.across + x])
            });
            (near && !self.active[b]).then(|| {
                (
                    by * BLOCK,
                    ((by + 1) * BLOCK).min(grid.ny),
                    (bx * BLOCK, ((bx + 1) * BLOCK).min(grid.nx)),
                )
            })
        })
    }

    pub fn share(&self) -> f64 {
        self.active.iter().filter(|&&a| a).count() as f64 / self.active.len() as f64
    }
}

/// Scratch for one band. Index `i` stands for padded index `base + i`, where `base`
/// is the start of the padded row two above the band.
pub(crate) struct Work {
    u: Vec<f64>,
    v: Vec<f64>,
    w: Vec<f64>,
    /// Limited half differences of depth, surface and both velocities.
    sh: Vec<f64>,
    sw: Vec<f64>,
    su: Vec<f64>,
    sv: Vec<f64>,
    mass: Vec<f64>,
    low: Vec<f64>,
    high: Vec<f64>,
    tang: Vec<f64>,
}

impl Work {
    pub fn new(stride: usize) -> Self {
        let z = || vec![0.0; (BLOCK + 2 * GHOST) * stride];
        Self {
            u: z(),
            v: z(),
            w: z(),
            sh: z(),
            sw: z(),
            su: z(),
            sv: z(),
            mass: z(),
            low: z(),
            high: z(),
            tang: z(),
        }
    }
}

/// The state read by a stage, ghosts filled.
#[derive(Clone, Copy)]
pub(crate) struct View<'a> {
    pub h: &'a [f64],
    pub hu: &'a [f64],
    pub hv: &'a [f64],
    pub z: &'a [f64],
}

/// One band of a padded field, `BLOCK` rows or fewer, ghost columns included.
pub(crate) struct Rows<'a> {
    pub h: &'a mut [f64],
    pub hu: &'a mut [f64],
    pub hv: &'a mut [f64],
}

/// Time derivative of `q` over the runs of band `band`, into `rate`. Returns the
/// volume per second leaving through the edges.
pub(crate) fn tendency(
    grid: Grid,
    dry: f64,
    band: usize,
    runs: &[Run],
    q: View,
    work: &mut Work,
    rate: Rows,
) -> f64 {
    let s = grid.nx + 2 * GHOST;
    let j0 = band * BLOCK;
    let rows = BLOCK.min(grid.ny - j0);
    let base = j0 * s;
    let end = (rows + 2 * GHOST) * s;
    let q = View {
        h: &q.h[base..base + end],
        hu: &q.hu[base..base + end],
        hv: &q.hv[base..base + end],
        z: &q.z[base..base + end],
    };
    // Local index of the first interior cell of the band.
    let first = GHOST * s + GHOST;
    let inv_dx = 1.0 / grid.dx;
    let mut out = [0.0; 4];

    for &(c0, c1) in runs {
        let cols = c1 - c0;
        for j in 0..rows + 2 * GHOST {
            for k in j * s + c0..j * s + c1 + 2 * GHOST {
                let h = q.h[k];
                let inv = if h > dry { 1.0 / h } else { 0.0 };
                work.u[k] = q.hu[k] * inv;
                work.v[k] = q.hv[k] * inv;
                work.w[k] = h + q.z[k];
            }
        }
        // Local rows of the rate slice start at the band, not two above it.
        for j in 0..rows {
            let at = j * s + GHOST + c0;
            rate.h[at..at + cols].fill(0.0);
            rate.hu[at..at + cols].fill(0.0);
            rate.hv[at..at + cols].fill(0.0);
        }

        // Both directions share the code; only the neighbour offset differs.
        for (step, along_x) in [(1, true), (s, false)] {
            let (extra_x, extra_y) = (usize::from(along_x), usize::from(!along_x));
            // Slopes for the cells and one beyond each end.
            for j in 0..rows + 2 * extra_y {
                let row = first + j * s + c0 - extra_y * s - extra_x;
                let len = cols + 2 * extra_x;
                slopes(q.h, &work.w, q.h, &mut work.sh, row, len, step, dry);
                slopes(q.h, &work.w, &work.w, &mut work.sw, row, len, step, dry);
                slopes(q.h, &work.w, &work.u, &mut work.su, row, len, step, dry);
                slopes(q.h, &work.w, &work.v, &mut work.sv, row, len, step, dry);
            }
            let (un, ut, sun, sut) = if along_x {
                (&work.u, &work.v, &work.su, &work.sv)
            } else {
                (&work.v, &work.u, &work.sv, &work.su)
            };
            // Reconstructed states on the `sign` face of cells `k..k + n`, `n <= LANES`.
            // Lanes past `n` stay dry and their results are thrown away.
            let side = |k: usize, sign: f64, n: usize| {
                let h = load(q.h, k, n);
                let sh = load(&work.sh, k, n);
                let (w, sw) = (load(&work.w, k, n), load(&work.sw, k, n));
                let (un, sun) = (load(un, k, n), load(sun, k, n));
                let (ut, sut) = (load(ut, k, n), load(sut, k, n));
                let h: Lane = std::array::from_fn(|i| larger(h[i] + sign * sh[i], 0.0));
                Side {
                    h,
                    z: std::array::from_fn(|i| w[i] + sign * sw[i] - h[i]),
                    un: std::array::from_fn(|i| un[i] + sign * sun[i]),
                    ut: std::array::from_fn(|i| ut[i] + sign * sut[i]),
                }
            };
            // Face `k` lies between cell `k` and cell `k + step`.
            for j in 0..rows + extra_y {
                let row = first + j * s + c0 - step;
                let len = cols + extra_x;
                for k in (row..row + len).step_by(LANES) {
                    let n = LANES.min(row + len - k);
                    let f = interface(&side(k, 1.0, n), &side(k + step, -1.0, n), dry);
                    work.mass[k..k + n].copy_from_slice(&f.mass[..n]);
                    work.low[k..k + n].copy_from_slice(&f.low[..n]);
                    work.high[k..k + n].copy_from_slice(&f.high[..n]);
                    work.tang[k..k + n].copy_from_slice(&f.tangential[..n]);
                }
            }
            let (rn, rt) = if along_x {
                (&mut *rate.hu, &mut *rate.hv)
            } else {
                (&mut *rate.hv, &mut *rate.hu)
            };
            for j in 0..rows {
                let row = first + j * s + c0;
                for k in (row..row + cols).step_by(LANES) {
                    let n = LANES.min(row + cols - k);
                    let (lo, hi) = (side(k, -1.0, n), side(k, 1.0, n));
                    let a = k - step;
                    for i in 0..n {
                        let bed = 0.5 * G * (lo.h[i] + hi.h[i]) * (lo.z[i] - hi.z[i]);
                        let r = k + i - GHOST * s;
                        rate.h[r] -= (work.mass[k + i] - work.mass[a + i]) * inv_dx;
                        rn[r] -= (work.low[k + i] - work.high[a + i] - bed) * inv_dx;
                        rt[r] -= (work.tang[k + i] - work.tang[a + i]) * inv_dx;
                    }
                }
            }
            // One sum per edge, so that leaving out dry runs cannot reorder the terms.
            if along_x {
                for j in 0..rows {
                    let row = first + j * s;
                    if c0 == 0 {
                        out[0] -= work.mass[row - 1] * grid.dx;
                    }
                    if c1 == grid.nx {
                        out[1] += work.mass[row + grid.nx - 1] * grid.dx;
                    }
                }
            } else {
                for i in c0..c1 {
                    if j0 == 0 {
                        out[2] -= work.mass[first + i - s] * grid.dx;
                    }
                    if j0 + rows == grid.ny {
                        out[3] += work.mass[first + i + (rows - 1) * s] * grid.dx;
                    }
                }
            }
        }
    }
    out[0] + out[1] + out[2] + out[3]
}

/// What a stage does to each computed cell after adding the rates.
#[derive(Clone, Copy)]
pub(crate) struct Stage<'a> {
    pub grid: Grid,
    pub dry: f64,
    pub dt: f64,
    pub manning: &'a [f64],
}

impl Stage<'_> {
    /// Cells too shallow to move lose their momentum but keep their water; the rest
    /// feel Manning friction, fully implicit: the new discharge `q'` solves
    /// `q' (1 + dt g n^2 |q'| / h^(7/3)) = q`. It only slows the water, and a flow
    /// where friction balances gravity stays so for any step.
    #[inline(always)]
    fn finish(&self, cell: usize, h: f64, qu: f64, qv: f64) -> (f64, f64) {
        if h <= self.dry {
            return (0.0, 0.0);
        }
        let n = self.manning[cell];
        if n <= 0.0 {
            return (qu, qv);
        }
        let drag = self.dt * G * n * n * (qu * qu + qv * qv).sqrt() / (h * h * cbrt(h));
        let slow = 2.0 / (1.0 + (1.0 + 4.0 * drag).sqrt());
        (qu * slow, qv * slow)
    }

    /// Calls `f(cell, i)` for every cell of the runs, `i` being its index in the band.
    #[inline(always)]
    fn cells(&self, band: usize, runs: &[Run], len: usize, mut f: impl FnMut(usize, usize)) {
        let s = self.grid.nx + 2 * GHOST;
        for j in 0..len / s {
            for &(c0, c1) in runs {
                for col in c0..c1 {
                    f((band * BLOCK + j) * self.grid.nx + col, j * s + GHOST + col);
                }
            }
        }
    }

    /// Whether this stage, started from `from`, takes more water out of some cell
    /// of the band than it holds.
    pub fn overdraws(&self, band: usize, runs: &[Run], from: &[f64], rate: &[f64]) -> bool {
        let base = (GHOST + band * BLOCK) * (self.grid.nx + 2 * GHOST);
        let mut short = false;
        self.cells(band, runs, rate.len(), |_, i| {
            short |= from[base + i] + self.dt * rate[i] < -NEGATIVE_M;
        });
        short
    }

    /// Heun's predictor: `stage = now + dt rate`.
    pub fn predict(&self, band: usize, runs: &[Run], now: View, rate: &Rows, stage: Rows) {
        let base = (GHOST + band * BLOCK) * (self.grid.nx + 2 * GHOST);
        self.cells(band, runs, stage.h.len(), |cell, i| {
            let h = (now.h[base + i] + self.dt * rate.h[i]).max(0.0);
            let qu = now.hu[base + i] + self.dt * rate.hu[i];
            let qv = now.hv[base + i] + self.dt * rate.hv[i];
            stage.h[i] = h;
            (stage.hu[i], stage.hv[i]) = self.finish(cell, h, qu, qv);
        });
    }

    /// Heun's corrector: a second step from `stage`, averaged with `now`.
    pub fn correct(&self, band: usize, runs: &[Run], rate: &Rows, stage: Rows, now: Rows) {
        self.cells(band, runs, now.h.len(), |cell, i| {
            let h = (stage.h[i] + self.dt * rate.h[i]).max(0.0);
            let qu = stage.hu[i] + self.dt * rate.hu[i];
            let qv = stage.hv[i] + self.dt * rate.hv[i];
            let (qu, qv) = self.finish(cell, h, qu, qv);
            let h = 0.5 * (now.h[i] + h);
            now.h[i] = h;
            (now.hu[i], now.hv[i]) = if h <= self.dry {
                (0.0, 0.0)
            } else {
                (0.5 * (now.hu[i] + qu), 0.5 * (now.hv[i] + qv))
            };
        });
    }
}

#[inline(always)]
fn load(field: &[f64], k: usize, n: usize) -> Lane {
    let mut lane = [0.0; LANES];
    if n == LANES {
        lane.copy_from_slice(&field[k..k + LANES]);
    } else {
        lane[..n].copy_from_slice(&field[k..k + n]);
    }
    lane
}

/// Limited half differences of `field` along `step` for cells `row..row + len`.
///
/// They are zero unless the water is connected to both neighbours: each surface above
/// the other's bed. Where the ground steps by more than the depth, `surface - depth`
/// no longer describes the bed and a second-order reconstruction would build walls
/// that hold thin sheets on the hillside. First order handles those exactly.
#[allow(clippy::too_many_arguments)]
fn slopes(
    h: &[f64],
    w: &[f64],
    field: &[f64],
    out: &mut [f64],
    row: usize,
    len: usize,
    step: usize,
    dry: f64,
) {
    let out = &mut out[row..row + len];
    let n = out.len();
    let (ha, hk, hb) = (&h[row - step..][..n], &h[row..][..n], &h[row + step..][..n]);
    let (wa, wk, wb) = (&w[row - step..][..n], &w[row..][..n], &w[row + step..][..n]);
    let (a, k, b) = (
        &field[row - step..][..n],
        &field[row..][..n],
        &field[row + step..][..n],
    );
    for i in 0..n {
        let wet = smaller(smaller(ha[i], hk[i]), hb[i]) > dry;
        let rise_a = wa[i] - wk[i];
        let rise_b = wb[i] - wk[i];
        let connected = (rise_a < ha[i]) & (-rise_a < hk[i]) & (rise_b < hb[i]) & (-rise_b < hk[i]);
        out[i] = if wet & connected {
            0.5 * limit(k[i] - a[i], b[i] - k[i])
        } else {
            0.0
        };
    }
}

/// Monotonized central limiter.
#[inline(always)]
fn limit(a: f64, b: f64) -> f64 {
    let m = smaller(smaller(2.0 * a.abs(), 2.0 * b.abs()), 0.5 * (a + b).abs());
    if a * b <= 0.0 {
        0.0
    } else if a > 0.0 {
        m
    } else {
        -m
    }
}
