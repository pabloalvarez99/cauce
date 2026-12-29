//! The uniform-grid solver.

use crate::flux::{G, Side, interface};
use crate::math::cbrt;

/// Ghost cells on each side; MUSCL needs two.
const GHOST: usize = 2;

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
#[derive(Clone, Copy, Debug, Default)]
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
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The grid has no cells or a spacing that is not positive.
    Grid,
    /// A field has the wrong length or a value that is not finite.
    Field,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Error::Grid => "grid needs cells and a positive spacing",
            Error::Field => "a field must have nx * ny finite values",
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

/// Buffers reused between steps.
struct Work {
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
    fn new(n: usize) -> Self {
        let z = || vec![0.0; n];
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
    work: Work,
    manning: Vec<f64>,
    /// Unpadded copy of the depth, kept for readers.
    depth: Vec<f64>,
    max_depth: Vec<f64>,
    arrival: Vec<f64>,
    budget: Budget,
    time: f64,
    steps: u64,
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
            work: Work::new(n),
            manning: vec![0.0; cells],
            depth: vec![0.0; cells],
            max_depth: vec![0.0; cells],
            arrival: vec![f64::NAN; cells],
            budget: Budget::default(),
            time: 0.0,
            steps: 0,
        })
    }

    pub fn set_params(&mut self, params: Params) {
        self.params = params;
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
    pub fn add_volume(&mut self, cell: usize, m3: f64) {
        let m3 = m3.max(0.0);
        self.pour(cell, m3 / self.area());
        self.budget.inflow += m3;
    }

    /// Rains the same depth, in metres, on every cell.
    pub fn add_rain(&mut self, metres: f64) {
        let metres = metres.max(0.0);
        for cell in 0..self.depth.len() {
            self.pour(cell, metres);
        }
        self.budget.rain += metres * self.depth.len() as f64 * self.area();
    }

    /// Rains a different depth, in metres, on each cell.
    pub fn add_rain_field(&mut self, metres: &[f64]) -> Result<(), Error> {
        check(metres, self.depth.len())?;
        for (cell, &m) in metres.iter().enumerate() {
            self.pour(cell, m.max(0.0));
            self.budget.rain += m.max(0.0) * self.area();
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
        let dt = self.stable_step().min(max_dt);
        self.heun(dt);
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
            for k in at..at + self.grid.nx {
                let h = self.now.h[k];
                if h > self.params.dry {
                    let c = (G * h).sqrt();
                    let speed = (self.now.hu[k].abs() + self.now.hv[k].abs()) / h;
                    fastest = fastest.max((speed + 2.0 * c) / self.grid.dx);
                }
            }
        }
        (self.params.cfl / fastest).min(self.params.max_step)
    }

    /// One step of Heun's method, then friction.
    fn heun(&mut self, dt: f64) {
        let out0 = self.tendency(false);
        for k in 0..self.z.len() {
            self.stage.h[k] = (self.now.h[k] + dt * self.rate.h[k]).max(0.0);
            self.stage.hu[k] = self.now.hu[k] + dt * self.rate.hu[k];
            self.stage.hv[k] = self.now.hv[k] + dt * self.rate.hv[k];
        }
        settle(&mut self.stage, self.params.dry);
        friction(
            &mut self.stage,
            &self.manning,
            self.grid,
            self.params.dry,
            dt,
        );
        let out1 = self.tendency(true);
        // Second stage from the first, then the average of start and end.
        for k in 0..self.z.len() {
            self.stage.h[k] = (self.stage.h[k] + dt * self.rate.h[k]).max(0.0);
            self.stage.hu[k] += dt * self.rate.hu[k];
            self.stage.hv[k] += dt * self.rate.hv[k];
        }
        settle(&mut self.stage, self.params.dry);
        friction(
            &mut self.stage,
            &self.manning,
            self.grid,
            self.params.dry,
            dt,
        );
        for k in 0..self.z.len() {
            self.now.h[k] = 0.5 * (self.now.h[k] + self.stage.h[k]);
            self.now.hu[k] = 0.5 * (self.now.hu[k] + self.stage.hu[k]);
            self.now.hv[k] = 0.5 * (self.now.hv[k] + self.stage.hv[k]);
        }
        settle(&mut self.now, self.params.dry);
        self.budget.outflow += 0.5 * dt * (out0 + out1);
        self.steps += 1;
    }

    /// Time derivative of the state (`stage` if `second`, else `now`) into `rate`.
    /// Returns the volume per second leaving through the edges.
    fn tendency(&mut self, second: bool) -> f64 {
        let Self {
            grid,
            params,
            edges,
            stride,
            z,
            now,
            stage,
            rate,
            work,
            ..
        } = self;
        let (grid, s) = (*grid, *stride);
        let q = if second { stage } else { now };
        fill_ghosts(grid, *edges, z, q);

        for k in 0..z.len() {
            let h = q.h[k];
            let inv = if h > params.dry { 1.0 / h } else { 0.0 };
            work.u[k] = q.hu[k] * inv;
            work.v[k] = q.hv[k] * inv;
            work.w[k] = h + z[k];
        }
        rate.h.fill(0.0);
        rate.hu.fill(0.0);
        rate.hv.fill(0.0);

        let first = GHOST * s + GHOST;
        let mut outflow = 0.0;

        // Both directions share the code; only the neighbour offset differs.
        for (step, along_x) in [(1, true), (s, false)] {
            // Slopes for the cells and one ghost on each side.
            for j in 0..grid.ny + usize::from(!along_x) * 2 {
                let row = first + j * s - usize::from(!along_x) * s - usize::from(along_x);
                let len = grid.nx + usize::from(along_x) * 2;
                for k in row..row + len {
                    let (a, b) = (k - step, k + step);
                    let wet = q.h[a] > params.dry && q.h[k] > params.dry && q.h[b] > params.dry;
                    let slope = |f: &[f64]| {
                        if wet {
                            0.5 * limit(f[k] - f[a], f[b] - f[k])
                        } else {
                            0.0
                        }
                    };
                    work.sh[k] = slope(&q.h);
                    work.sw[k] = slope(&work.w);
                    work.su[k] = slope(&work.u);
                    work.sv[k] = slope(&work.v);
                }
            }
            let (un, ut, sun, sut) = if along_x {
                (&work.u, &work.v, &work.su, &work.sv)
            } else {
                (&work.v, &work.u, &work.sv, &work.su)
            };
            let side = |k: usize, sign: f64| {
                let h = (q.h[k] + sign * work.sh[k]).max(0.0);
                Side {
                    h,
                    z: work.w[k] + sign * work.sw[k] - h,
                    un: un[k] + sign * sun[k],
                    ut: ut[k] + sign * sut[k],
                }
            };
            // Face `k` lies between cell `k` and cell `k + step`.
            let (rows, len) = if along_x {
                (grid.ny, grid.nx + 1)
            } else {
                (grid.ny + 1, grid.nx)
            };
            for j in 0..rows {
                let row = first + j * s - step;
                for k in row..row + len {
                    let f = interface(side(k, 1.0), side(k + step, -1.0), params.dry);
                    work.mass[k] = f.mass;
                    work.low[k] = f.low;
                    work.high[k] = f.high;
                    work.tang[k] = f.tangential;
                }
            }
            let inv = 1.0 / grid.dx;
            let (rn, rt) = if along_x {
                (&mut rate.hu, &mut rate.hv)
            } else {
                (&mut rate.hv, &mut rate.hu)
            };
            for j in 0..grid.ny {
                let row = first + j * s;
                for k in row..row + grid.nx {
                    let a = k - step;
                    let (lo, hi) = (side(k, -1.0), side(k, 1.0));
                    let bed = 0.5 * G * (lo.h + hi.h) * (lo.z - hi.z);
                    rate.h[k] -= (work.mass[k] - work.mass[a]) * inv;
                    rn[k] -= (work.low[k] - work.high[a] - bed) * inv;
                    rt[k] -= (work.tang[k] - work.tang[a]) * inv;
                }
            }
            if along_x {
                for j in 0..grid.ny {
                    let row = first + j * s;
                    outflow += (work.mass[row + grid.nx - 1] - work.mass[row - 1]) * grid.dx;
                }
            } else {
                for i in 0..grid.nx {
                    let top = first + i;
                    outflow += (work.mass[top + (grid.ny - 1) * s] - work.mass[top - s]) * grid.dx;
                }
            }
        }
        outflow
    }

    fn record(&mut self) {
        for k in 0..self.depth.len() {
            let h = self.now.h[self.padded(k)];
            self.depth[k] = h;
            self.max_depth[k] = self.max_depth[k].max(h);
            if self.arrival[k].is_nan() && h >= self.params.arrival_depth {
                self.arrival[k] = self.time;
            }
        }
    }
}

/// Monotonized central limiter.
#[inline]
fn limit(a: f64, b: f64) -> f64 {
    if a * b <= 0.0 {
        0.0
    } else {
        let m = (2.0 * a.abs()).min(2.0 * b.abs()).min(0.5 * (a + b).abs());
        m.copysign(a)
    }
}

/// Manning friction over `dt`, fully implicit: the new discharge `q'` solves
/// `q' (1 + dt g n^2 |q'| / h^(7/3)) = q`. It only slows the water, and a flow where
/// friction balances gravity stays so for any step.
fn friction(q: &mut State, manning: &[f64], grid: Grid, dry: f64, dt: f64) {
    for (k, &n) in manning.iter().enumerate() {
        let at = (k / grid.nx + GHOST) * (grid.nx + 2 * GHOST) + k % grid.nx + GHOST;
        let h = q.h[at];
        if n > 0.0 && h > dry {
            let (qu, qv) = (q.hu[at], q.hv[at]);
            let drag = dt * G * n * n * (qu * qu + qv * qv).sqrt() / (h * h * cbrt(h));
            let slow = 2.0 / (1.0 + (1.0 + 4.0 * drag).sqrt());
            q.hu[at] = qu * slow;
            q.hv[at] = qv * slow;
        }
    }
}

/// Cells too shallow to move lose their momentum but keep their water.
fn settle(q: &mut State, dry: f64) {
    for k in 0..q.h.len() {
        if q.h[k] <= dry {
            q.hu[k] = 0.0;
            q.hv[k] = 0.0;
        }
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
        for n in 0..GHOST {
            let ghost = start.wrapping_add_signed(out * (n as isize + 1));
            match kind {
                Edge::Wall => {
                    let from = start.wrapping_add_signed(-out * n as isize);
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
