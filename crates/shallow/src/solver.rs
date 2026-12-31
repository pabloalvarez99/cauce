//! The uniform-grid solver.

use crate::band::{Activity, BLOCK, Rows, Stage, View, Work, tendency};
use crate::flux::G;

/// Ghost cells on each side; MUSCL needs two.
pub(crate) const GHOST: usize = 2;

/// A step this short is taken even if it overdraws; the budget then shows it.
const SHORTEST_S: f64 = 1e-9;

/// Size and spacing of the grid. Cell `(col, row)` has index `row * nx + col`;
/// row 0 is the north edge and column 0 the west edge.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub nx: usize,
    pub ny: usize,
    pub dx: f64,
}

/// What happens at an edge of the grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edge {
    /// Nothing crosses.
    #[default]
    Wall,
    /// Water falls out into a dry outside and never comes back.
    Open,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Edges {
    pub north: Edge,
    pub south: Edge,
    pub west: Edge,
    pub east: Edge,
}

#[derive(Clone, Copy, Debug)]
pub struct Params {
    /// Courant number on the sum of both directions; positivity needs at most 0.5.
    pub cfl: f64,
    /// Depth below which a cell holds water but no momentum, in metres.
    pub dry: f64,
    /// Longest internal step, which bounds the lumping of rain on dry ground, in seconds.
    pub max_step: f64,
    /// Depth at which water counts as having arrived, in metres.
    pub arrival_depth: f64,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            cfl: 0.45,
            dry: 1e-6,
            max_step: 10.0,
            arrival_depth: 0.05,
        }
    }
}

/// Where the water is and where it came from, in cubic metres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Budget {
    pub initial: f64,
    pub rain: f64,
    pub inflow: f64,
    pub infiltrated: f64,
    /// Net volume that left through the edges.
    pub outflow: f64,
    pub stored: f64,
}

impl Budget {
    /// Water that appeared or vanished without a reason. Round-off only.
    pub fn error(&self) -> f64 {
        self.stored - (self.initial + self.rain + self.inflow - self.infiltrated - self.outflow)
    }

    /// Whether the water adds up to one part in a million of all that was put in.
    pub fn closes(&self) -> bool {
        self.error().abs() <= 1e-6 * (self.initial + self.rain + self.inflow) + 1e-6
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The grid has no cells or a spacing that is not positive.
    Grid,
    /// A field has the wrong length or a value that is not finite.
    Field,
    /// The threads could not be started.
    Threads,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Error::Grid => "grid needs cells and a positive spacing",
            Error::Field => {
                "a field must have nx * ny finite values, and water added cannot be negative"
            }
            Error::Threads => "could not start the threads",
        })
    }
}

impl std::error::Error for Error {}

/// Depth and momentum on the padded grid.
#[derive(Clone)]
struct State {
    h: Vec<f64>,
    hu: Vec<f64>,
    hv: Vec<f64>,
}

impl State {
    fn zeros(n: usize) -> Self {
        Self {
            h: vec![0.0; n],
            hu: vec![0.0; n],
            hv: vec![0.0; n],
        }
    }
}

pub struct Solver {
    grid: Grid,
    params: Params,
    edges: Edges,
    /// Width of the padded grid.
    stride: usize,
    z: Vec<f64>,
    now: State,
    stage: State,
    rate: State,
    /// One scratch per band when threaded, else one for all.
    work: Vec<Work>,
    activity: Activity,
    skip_dry: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pool: Option<rayon::ThreadPool>,
    manning: Vec<f64>,
    /// Unpadded copy of the depth, kept for readers.
    depth: Vec<f64>,
    max_depth: Vec<f64>,
    arrival: Vec<f64>,
    budget: Budget,
    time: f64,
    steps: u64,
    rejected: u64,
}

impl Solver {
    /// A dry solver over `bed`, in metres, with square cells of side `dx`.
    pub fn new(nx: usize, ny: usize, dx: f64, bed: &[f64], edges: Edges) -> Result<Self, Error> {
        if nx == 0 || ny == 0 || !(dx.is_finite() && dx > 0.0) {
            return Err(Error::Grid);
        }
        let cells = nx * ny;
        check(bed, cells)?;
        let stride = nx + 2 * GHOST;
        let n = stride * (ny + 2 * GHOST);
        let mut z = vec![0.0; n];
        for row in 0..ny {
            let at = (row + GHOST) * stride + GHOST;
            z[at..at + nx].copy_from_slice(&bed[row * nx..(row + 1) * nx]);
        }
        Ok(Self {
            grid: Grid { nx, ny, dx },
            params: Params::default(),
            edges,
            stride,
            z,
            now: State::zeros(n),
            stage: State::zeros(n),
            rate: State::zeros(n),
            work: vec![Work::new(stride)],
            activity: Activity::new(Grid { nx, ny, dx }),
            skip_dry: true,
            #[cfg(not(target_arch = "wasm32"))]
            pool: None,
            manning: vec![0.0; cells],
            depth: vec![0.0; cells],
            max_depth: vec![0.0; cells],
            arrival: vec![f64::NAN; cells],
            budget: Budget::default(),
            time: 0.0,
            steps: 0,
            rejected: 0,
        })
    }

    pub fn set_params(&mut self, params: Params) {
        self.params = params;
        // A raised `dry` must not leave momentum in cells that now hold still water.
        for (h, (hu, hv)) in (self.now.h.iter()).zip(self.now.hu.iter_mut().zip(&mut self.now.hv)) {
            if *h <= params.dry {
                (*hu, *hv) = (0.0, 0.0);
            }
        }
    }

    /// Whether to leave alone the blocks far from any water above `dry`. On by
    /// default; the results have the same bits either way.
    pub fn set_skip_dry(&mut self, skip: bool) {
        self.skip_dry = skip;
    }

    /// Share of the blocks computed in the last step.
    pub fn active_share(&self) -> f64 {
        self.activity.share()
    }

    /// Computes each step on `threads` threads; the results have the same bits for
    /// any number.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_threads(&mut self, threads: usize) -> Result<(), Error> {
        self.pool = None;
        self.work.truncate(1);
        if threads > 1 {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .map_err(|_| Error::Threads)?;
            self.pool = Some(pool);
            let bands = self.grid.ny.div_ceil(BLOCK);
            self.work.resize_with(bands, || Work::new(self.stride));
        }
        Ok(())
    }

    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// Seconds simulated.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Internal steps taken so far.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Steps that were tried and taken again with half the length, because a cell
    /// would have given more water than it held.
    pub fn rejected_steps(&self) -> u64 {
        self.rejected
    }

    /// Replaces the water with still water of these depths and restarts the budget and records.
    pub fn set_depth(&mut self, depth: &[f64]) -> Result<(), Error> {
        check(depth, self.depth.len())?;
        for (k, &d) in depth.iter().enumerate() {
            let at = self.padded(k);
            self.depth[k] = d.max(0.0);
            self.now.h[at] = self.depth[k];
            self.now.hu[at] = 0.0;
            self.now.hv[at] = 0.0;
        }
        self.budget = Budget {
            initial: self.volume(),
            ..Budget::default()
        };
        self.max_depth.fill(0.0);
        self.arrival.fill(f64::NAN);
        self.record();
        Ok(())
    }

    /// Gives a wet cell a velocity (east, north), for initial conditions.
    pub fn set_velocity(&mut self, cell: usize, east: f64, north: f64) {
        let at = self.padded(cell);
        if self.now.h[at] <= self.params.dry {
            return;
        }
        self.now.hu[at] = self.now.h[at] * east;
        self.now.hv[at] = -self.now.h[at] * north;
    }

    /// One Manning coefficient everywhere, in s/m^(1/3).
    pub fn set_manning(&mut self, n: f64) {
        self.manning.fill(n);
    }

    pub fn set_manning_field(&mut self, n: &[f64]) -> Result<(), Error> {
        check(n, self.manning.len())?;
        self.manning.copy_from_slice(n);
        Ok(())
    }

    /// Adds a volume of water to one cell, as a point inflow, in cubic metres.
    pub fn add_volume(&mut self, cell: usize, m3: f64) -> Result<(), Error> {
        if !m3.is_finite() || m3 < 0.0 {
            return Err(Error::Field);
        }
        self.pour(cell, m3 / self.area());
        self.budget.inflow += m3;
        Ok(())
    }

    /// Rains the same depth, in metres, on every cell.
    pub fn add_rain(&mut self, metres: f64) -> Result<(), Error> {
        if !metres.is_finite() || metres < 0.0 {
            return Err(Error::Field);
        }
        for cell in 0..self.depth.len() {
            self.pour(cell, metres);
        }
        self.budget.rain += metres * self.depth.len() as f64 * self.area();
        Ok(())
    }

    /// Rains a different depth, in metres, on each cell.
    pub fn add_rain_field(&mut self, metres: &[f64]) -> Result<(), Error> {
        check(metres, self.depth.len())?;
        if metres.iter().any(|&m| m < 0.0) {
            return Err(Error::Field);
        }
        for (cell, &m) in metres.iter().enumerate() {
            self.pour(cell, m);
            self.budget.rain += m * self.area();
        }
        Ok(())
    }

    /// Removes up to `metres` of water from a cell, as infiltration, and returns what it took.
    pub fn take_depth(&mut self, cell: usize, metres: f64) -> f64 {
        let at = self.padded(cell);
        let h = self.now.h[at];
        let taken = metres.clamp(0.0, h);
        if taken > 0.0 {
            // The water that stays keeps its velocity.
            let left = (h - taken) / h;
            self.now.h[at] = h - taken;
            self.now.hu[at] *= left;
            self.now.hv[at] *= left;
            if h - taken <= self.params.dry {
                (self.now.hu[at], self.now.hv[at]) = (0.0, 0.0);
            }
            self.depth[cell] = h - taken;
            self.budget.infiltrated += taken * self.area();
        }
        taken
    }

    pub fn depth(&self) -> &[f64] {
        &self.depth
    }

    /// Velocity of a cell (east, north), zero where it is dry.
    pub fn velocity(&self, cell: usize) -> (f64, f64) {
        let at = self.padded(cell);
        let h = self.now.h[at];
        if h > self.params.dry {
            (self.now.hu[at] / h, -self.now.hv[at] / h)
        } else {
            (0.0, 0.0)
        }
    }

    /// Water on the grid, in cubic metres.
    pub fn volume(&self) -> f64 {
        self.depth.iter().sum::<f64>() * self.area()
    }

    /// Cubic metres that have left through open edges.
    pub fn outflow(&self) -> f64 {
        self.budget.outflow
    }

    pub fn max_depth(&self) -> &[f64] {
        &self.max_depth
    }

    /// Seconds at which each cell first reached the arrival depth; NaN where it never did.
    pub fn arrival_time(&self) -> &[f64] {
        &self.arrival
    }

    pub fn budget(&self) -> Budget {
        Budget {
            stored: self.volume(),
            ..self.budget
        }
    }

    /// Takes one stable step no longer than `max_dt` and returns its length.
    pub fn step(&mut self, max_dt: f64) -> f64 {
        if max_dt.is_nan() || max_dt <= 0.0 {
            return 0.0;
        }
        let dry = self.params.dry;
        self.activity
            .scan(self.grid, &self.now.h, dry, self.skip_dry);
        // The stable length is that of the state at the start. Water that speeds
        // up inside the step, as at a step of the bed, can need a shorter one.
        let mut dt = self.stable_step().min(max_dt);
        while !self.heun(dt, dt <= SHORTEST_S) {
            self.rejected += 1;
            dt *= 0.5;
        }
        self.time += dt;
        self.record();
        dt
    }

    /// Runs until `seconds` more have passed.
    pub fn advance(&mut self, seconds: f64) {
        let end = self.time + seconds;
        while self.time < end {
            let left = end - self.time;
            if self.step(left) >= left {
                self.time = end;
            }
        }
    }

    fn pour(&mut self, cell: usize, metres: f64) {
        let at = self.padded(cell);
        self.now.h[at] += metres;
        self.depth[cell] = self.now.h[at];
    }

    fn padded(&self, k: usize) -> usize {
        (k / self.grid.nx + GHOST) * self.stride + k % self.grid.nx + GHOST
    }

    fn area(&self) -> f64 {
        self.grid.dx * self.grid.dx
    }

    fn stable_step(&self) -> f64 {
        let mut fastest = 0.0_f64;
        for j in 0..self.grid.ny {
            let at = (j + GHOST) * self.stride + GHOST;
            for &(c0, c1) in &self.activity.runs[j / BLOCK] {
                for k in at + c0..at + c1 {
                    let h = self.now.h[k];
                    if h > self.params.dry {
                        let c = (G * h).sqrt();
                        let speed = (self.now.hu[k].abs() + self.now.hv[k].abs()) / h;
                        fastest = fastest.max((speed + 2.0 * c) / self.grid.dx);
                    }
                }
            }
        }
        (self.params.cfl / fastest).min(self.params.max_step)
    }

    /// One step of Heun's method with friction, over the active blocks. Returns false,
    /// leaving the water as it was, if a stage would have overdrawn a cell and
    /// `anyway` is not set.
    fn heun(&mut self, dt: f64, anyway: bool) -> bool {
        let stride = self.stride;
        // The second stage reads cells just outside the active blocks.
        for (from, to, (c0, c1)) in self.activity.rim(self.grid) {
            for j in from..to {
                let at = (j + GHOST) * stride + GHOST;
                let cells = at + c0..at + c1;
                self.stage.h[cells.clone()].copy_from_slice(&self.now.h[cells.clone()]);
                self.stage.hu[cells.clone()].copy_from_slice(&self.now.hu[cells.clone()]);
                self.stage.hv[cells.clone()].copy_from_slice(&self.now.hv[cells]);
            }
        }
        let stage = Stage {
            grid: self.grid,
            dry: self.params.dry,
            dt,
            manning: &self.manning,
        };
        let (grid, dry) = (self.grid, self.params.dry);
        let runs = &self.activity.runs;
        let interior = GHOST * stride..(GHOST + grid.ny) * stride;
        let chunk = BLOCK * stride;
        let mut outflow = vec![[0.0; 2]; runs.len()];
        let mut short = vec![[false; 2]; runs.len()];
        #[cfg(not(target_arch = "wasm32"))]
        let pool = self.pool.as_ref();
        #[cfg(target_arch = "wasm32")]
        let pool = None;

        fill_ghosts(grid, self.edges, &mut self.z, &mut self.now);
        let now = view(&self.now, &self.z);
        let tasks = bands(&mut self.rate, interior.clone(), chunk)
            .zip(bands(&mut self.stage, interior.clone(), chunk))
            .zip(&mut outflow)
            .zip(&mut short)
            .enumerate();
        each(
            pool,
            &mut self.work,
            tasks,
            |work, (b, (((rate, next), out), short))| {
                let Rows { h, hu, hv } = rate;
                out[0] = tendency(grid, dry, b, &runs[b], now, work, Rows { h, hu, hv });
                short[0] = stage.overdraws(b, &runs[b], now.h, h);
                stage.predict(b, &runs[b], now, &Rows { h, hu, hv }, next);
            },
        );
        if !anyway && short.iter().any(|s| s[0]) {
            return false;
        }

        fill_ghosts(grid, self.edges, &mut self.z, &mut self.stage);
        let from = view(&self.stage, &self.z);
        let tasks = bands(&mut self.rate, interior.clone(), chunk)
            .zip(&mut outflow)
            .zip(&mut short)
            .enumerate();
        each(
            pool,
            &mut self.work,
            tasks,
            |work, (b, ((rate, out), short))| {
                let Rows { h, hu, hv } = rate;
                out[1] = tendency(grid, dry, b, &runs[b], from, work, Rows { h, hu, hv });
                short[1] = stage.overdraws(b, &runs[b], from.h, h);
            },
        );
        if !anyway && short.iter().any(|s| s[1]) {
            return false;
        }
        // Only now may `stage` change: every band has read its neighbours.
        let tasks = bands(&mut self.rate, interior.clone(), chunk)
            .zip(bands(&mut self.stage, interior.clone(), chunk))
            .zip(bands(&mut self.now, interior, chunk))
            .enumerate();
        each(
            pool,
            &mut self.work,
            tasks,
            |_, (b, ((rate, from), now))| {
                stage.correct(b, &runs[b], &rate, from, now);
            },
        );

        let (out0, out1) = outflow
            .iter()
            .fold((0.0, 0.0), |sum, o| (sum.0 + o[0], sum.1 + o[1]));
        self.budget.outflow += 0.5 * dt * (out0 + out1);
        self.steps += 1;
        true
    }

    fn record(&mut self) {
        let nx = self.grid.nx;
        for j in 0..self.grid.ny {
            let h = &self.now.h[(j + GHOST) * self.stride + GHOST..][..nx];
            let cells = j * nx..(j + 1) * nx;
            self.depth[cells.clone()].copy_from_slice(h);
            for (max, &h) in self.max_depth[cells.clone()].iter_mut().zip(h) {
                *max = max.max(h);
            }
            for (arrival, &h) in self.arrival[cells].iter_mut().zip(h) {
                if arrival.is_nan() && h >= self.params.arrival_depth {
                    *arrival = self.time;
                }
            }
        }
    }
}

fn view<'a>(q: &'a State, z: &'a [f64]) -> View<'a> {
    View {
        h: &q.h,
        hu: &q.hu,
        hv: &q.hv,
        z,
    }
}

/// The interior rows of a state, cut into bands.
fn bands(
    q: &mut State,
    interior: std::ops::Range<usize>,
    chunk: usize,
) -> impl Iterator<Item = Rows<'_>> {
    q.h[interior.clone()]
        .chunks_mut(chunk)
        .zip(q.hu[interior.clone()].chunks_mut(chunk))
        .zip(q.hv[interior].chunks_mut(chunk))
        .map(|((h, hu), hv)| Rows { h, hu, hv })
}

#[cfg(not(target_arch = "wasm32"))]
type Pool = rayon::ThreadPool;
#[cfg(target_arch = "wasm32")]
type Pool = std::convert::Infallible;

/// Runs `f` on every task, on the pool if there is one.
fn each<T: Send>(
    pool: Option<&Pool>,
    work: &mut [Work],
    tasks: impl Iterator<Item = T>,
    f: impl Fn(&mut Work, T) + Sync,
) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pool) = pool {
        use rayon::prelude::*;
        let tasks: Vec<_> = tasks.zip(work).collect();
        pool.install(|| {
            tasks
                .into_par_iter()
                .with_max_len(1)
                .for_each(|(task, work)| f(work, task));
        });
        return;
    }
    let _ = pool;
    for task in tasks {
        f(&mut work[0], task);
    }
}

fn check(field: &[f64], cells: usize) -> Result<(), Error> {
    if field.len() == cells && field.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(Error::Field)
    }
}

fn fill_ghosts(grid: Grid, edges: Edges, z: &mut [f64], q: &mut State) {
    let s = grid.nx + 2 * GHOST;
    // `start` is the cell on the edge and `out` the offset pointing outwards.
    let mut edge = |kind: Edge, start: usize, out: isize, normal_x: bool| {
        let deep = if normal_x { grid.nx } else { grid.ny };
        for n in 0..GHOST {
            let ghost = start.wrapping_add_signed(out * (n as isize + 1));
            match kind {
                Edge::Wall => {
                    // A grid one cell wide has nothing further in to mirror.
                    let from = start.wrapping_add_signed(-out * n.min(deep - 1) as isize);
                    let flip = if normal_x { (-1.0, 1.0) } else { (1.0, -1.0) };
                    z[ghost] = z[from];
                    q.h[ghost] = q.h[from];
                    q.hu[ghost] = flip.0 * q.hu[from];
                    q.hv[ghost] = flip.1 * q.hv[from];
                }
                Edge::Open => {
                    z[ghost] = z[start];
                    (q.h[ghost], q.hu[ghost], q.hv[ghost]) = (0.0, 0.0, 0.0);
                }
            }
        }
    };
    for j in 0..grid.ny {
        let row = (j + GHOST) * s;
        edge(edges.west, row + GHOST, -1, true);
        edge(edges.east, row + GHOST + grid.nx - 1, 1, true);
    }
    for i in 0..grid.nx {
        let col = i + GHOST;
        edge(edges.north, GHOST * s + col, -(s as isize), false);
        edge(
            edges.south,
            (GHOST + grid.ny - 1) * s + col,
            s as isize,
            false,
        );
    }
}
