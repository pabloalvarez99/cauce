//! Seeded simulation: many random scenarios, the same ones for the same seed.
//!
//! Each seed builds a small grid, its ground, edges, friction, rain, inflows,
//! infiltration and thread count, and after every step [`check`] looks at the
//! water. `CAUCE_SEED=N` runs that seed alone; `CAUCE_SEEDS=N` runs more seeds
//! than the default.
//!
//! Amounts that `add_volume` and `add_rain` refuse (negative or not finite) are left out.

use std::cell::Cell;

use cauce_shallow::{Budget, Edge, Edges, Params, Solver};

const SEEDS: u64 = 300;
/// Windows of simulated time in a scenario; the forcing changes between them.
const WINDOWS: usize = 6;
/// Most steps a window may take before the run counts as stuck.
const MOST_STEPS: usize = 2000;
/// Most times one step may be taken again with half the length.
const MOST_REJECTED: u64 = 40;
/// The engine takes a step this short even if it overdraws; none should be.
const SHORTEST_S: f64 = 1e-9;

/// SplitMix64.
struct Random(u64);

impl Random {
    fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ (x >> 31)
    }

    /// In [0, 1).
    fn unit(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn below(&mut self, n: usize) -> usize {
        (self.bits() % n as u64) as usize
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    /// Between two positive numbers, the small ones as likely as the large ones:
    /// a doubling of `low` picked evenly. No libm, so every platform agrees.
    fn scale(&mut self, low: f64, high: f64) -> f64 {
        let mut doublings = 1;
        while low * ((1_u64 << doublings) as f64) < high {
            doublings += 1;
        }
        let from = low * (1_u64 << self.below(doublings)) as f64;
        self.between(from, (2.0 * from).min(high))
    }

    fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }
}

#[derive(Debug, PartialEq)]
struct Scenario {
    nx: usize,
    ny: usize,
    dx: f64,
    bed: Vec<f64>,
    /// North, south, west, east.
    open: [bool; 4],
    manning: Vec<f64>,
    cfl: f64,
    dry: f64,
    max_step: f64,
    water: Vec<f64>,
    /// Cell and its starting velocity east and north.
    pushes: Vec<(usize, f64, f64)>,
    /// Rain in metres per second, the same everywhere or cell by cell.
    rain: f64,
    rain_field: Vec<f64>,
    /// Cell and cubic metres per second.
    inflows: Vec<(usize, f64)>,
    /// Metres per second taken from every cell.
    infiltration: f64,
    threads: usize,
    /// Seconds of simulated time in a window.
    window: f64,
}

impl Scenario {
    fn new(seed: u64) -> Self {
        let r = &mut Random(seed);
        let (nx, ny) = (1 + r.below(32), 1 + r.below(32));
        let cells = nx * ny;
        let dx = r.scale(0.5, 100.0);

        let shape = r.below(6);
        let slope = r.scale(1e-3, 1.0);
        let rough = if r.chance(0.5) {
            r.scale(1e-3, 1.0)
        } else {
            0.0
        };
        let (mid_x, mid_y) = (r.below(nx) as f64, r.below(ny) as f64);
        let step_height = dx * r.scale(0.01, 3.0);
        let bed = (0..cells)
            .map(|k| {
                let (i, j) = ((k % nx) as f64, (k / nx) as f64);
                let run = match shape {
                    0 => 0.0,
                    1 => i + 0.3 * j,
                    2 => (i - mid_x).abs() + 0.5 * j,
                    3 => ((i - mid_x) * (i - mid_x) + (j - mid_y) * (j - mid_y)).sqrt(),
                    _ => 0.0,
                };
                // A drop halfway, or terraces a few cells wide.
                let cliff = if shape == 4 && i <= mid_x {
                    step_height
                } else if shape == 5 {
                    step_height * ((nx + ny) as f64 - i - j).div_euclid(3.0)
                } else {
                    0.0
                };
                dx * (slope * run + rough * r.unit()) + cliff
            })
            .collect();

        let open = std::array::from_fn(|_| r.chance(0.4));
        let n = if r.chance(0.3) {
            0.0
        } else {
            r.scale(0.01, 0.2)
        };
        let manning = if r.chance(0.3) {
            (0..cells).map(|_| n * r.between(0.0, 2.0)).collect()
        } else {
            vec![n; cells]
        };

        let kind = r.below(5);
        let deep = r.scale(0.01, 20.0);
        let film = r.scale(1e-3, 0.3);
        let (from_x, from_y) = (r.below(nx), r.below(ny));
        let size = 1 + r.below(8);
        let water: Vec<f64> = (0..cells)
            .map(|k| {
                let (i, j) = (k % nx, k / nx);
                let block =
                    (from_x..from_x + size).contains(&i) && (from_y..from_y + size).contains(&j);
                match kind {
                    1 if block => deep,
                    2 if r.chance(0.1) => deep * r.unit(),
                    // A thin layer everywhere, which starts at rest and allows a long step.
                    3 => film * r.unit(),
                    4 => deep,
                    _ => 0.0,
                }
            })
            .collect();
        let pushes = if r.chance(0.3) {
            (0..1 + r.below(8))
                .map(|_| (r.below(cells), r.between(-8.0, 8.0), r.between(-8.0, 8.0)))
                .collect()
        } else {
            Vec::new()
        };

        let rain = if r.chance(0.4) {
            r.scale(1e-7, 1e-2)
        } else {
            0.0
        };
        let rain_field = if r.chance(0.2) {
            let most = r.scale(1e-6, 1e-2);
            (0..cells)
                .map(|_| if r.chance(0.3) { most * r.unit() } else { 0.0 })
                .collect()
        } else {
            Vec::new()
        };
        let inflows = (0..r.below(4))
            .map(|_| (r.below(cells), dx * dx * r.scale(1e-4, 1.0)))
            .collect();
        let infiltration = if r.chance(0.4) {
            r.scale(1e-7, 1e-2)
        } else {
            0.0
        };

        // Long enough for a wave on the starting water to cross a few cells.
        let deepest = water.iter().copied().fold(0.01, f64::max);
        let window = r.between(0.5, 4.0) * dx / (1.0 + (9.81 * deepest).sqrt());

        Self {
            nx,
            ny,
            dx,
            bed,
            open,
            manning,
            cfl: r.between(0.2, 0.5),
            dry: [1e-6, 1e-4, 1e-3][r.below(3)],
            max_step: r.scale(1.0, 10.0),
            water,
            pushes,
            rain,
            rain_field,
            inflows,
            infiltration,
            // 32 rows make at most four bands.
            threads: 2 + r.below(3),
            window,
        }
    }

    fn solver(&self, threads: usize, skip: bool) -> Solver {
        let [north, south, west, east] = self
            .open
            .map(|open| if open { Edge::Open } else { Edge::Wall });
        let edges = Edges {
            north,
            south,
            west,
            east,
        };
        let mut s = Solver::new(self.nx, self.ny, self.dx, &self.bed, edges).unwrap();
        s.set_params(Params {
            cfl: self.cfl,
            dry: self.dry,
            max_step: self.max_step,
            ..Params::default()
        });
        s.set_manning_field(&self.manning).unwrap();
        s.set_threads(threads).unwrap();
        s.set_skip_dry(skip);
        s.set_depth(&self.water).unwrap();
        for &(cell, east, north) in &self.pushes {
            s.set_velocity(cell, east, north);
        }
        s
    }
}

/// Everything a solver shows after a step.
#[derive(Clone)]
struct Seen {
    dt: f64,
    time: f64,
    steps: u64,
    rejected: u64,
    depth: Vec<f64>,
    velocity: Vec<(f64, f64)>,
    max_depth: Vec<f64>,
    arrival: Vec<f64>,
    budget: Budget,
}

impl Seen {
    fn of(s: &Solver, dt: f64) -> Self {
        Self {
            dt,
            time: s.time(),
            steps: s.steps(),
            rejected: s.rejected_steps(),
            depth: s.depth().to_vec(),
            velocity: (0..s.depth().len()).map(|k| s.velocity(k)).collect(),
            max_depth: s.max_depth().to_vec(),
            arrival: s.arrival_time().to_vec(),
            budget: s.budget(),
        }
    }

    fn bits(&self) -> Vec<u64> {
        let b = self.budget;
        let totals = [
            self.dt, self.time, b.initial, b.rain, b.inflow, b.outflow, b.stored,
        ];
        let cells = self
            .depth
            .iter()
            .chain(&self.max_depth)
            .chain(&self.arrival)
            .copied()
            .chain(self.velocity.iter().flat_map(|&(u, v)| [u, v]));
        [self.steps, self.rejected]
            .into_iter()
            .chain(
                totals
                    .into_iter()
                    .chain([b.infiltrated])
                    .chain(cells)
                    .map(f64::to_bits),
            )
            .collect()
    }
}

#[derive(Debug, PartialEq)]
enum Wrong {
    NotFinite,
    NegativeDepth,
    NoProgress,
    TooManyRejected,
    Balance,
    /// Which of the other runs has different bits.
    Differs(usize),
}

/// What must hold after a step no longer than `max_dt`. `before` is the time and
/// the rejected steps before it; `others` ran the same with other threads or
/// with dry blocks left out.
fn check(before: (f64, u64), max_dt: f64, one: &Seen, others: &[Seen]) -> Result<(), Wrong> {
    let b = one.budget;
    let finite = [
        one.dt,
        one.time,
        b.initial,
        b.rain,
        b.inflow,
        b.infiltrated,
        b.outflow,
        b.stored,
    ]
    .iter()
    .chain(&one.depth)
    .chain(&one.max_depth)
    .all(|v| v.is_finite())
        && one
            .velocity
            .iter()
            .all(|v| v.0.is_finite() && v.1.is_finite())
        // NaN means the water never arrived.
        && one.arrival.iter().all(|v| !v.is_infinite());
    if !finite {
        return Err(Wrong::NotFinite);
    }
    if one.depth.iter().any(|&h| h < 0.0) {
        return Err(Wrong::NegativeDepth);
    }
    if !(one.dt > SHORTEST_S && one.dt <= max_dt && one.time > before.0) {
        return Err(Wrong::NoProgress);
    }
    if one.rejected - before.1 > MOST_REJECTED {
        return Err(Wrong::TooManyRejected);
    }
    if !b.closes() {
        return Err(Wrong::Balance);
    }
    let bits = one.bits();
    match others.iter().position(|other| other.bits() != bits) {
        Some(k) => Err(Wrong::Differs(k)),
        None => Ok(()),
    }
}

/// Where a run is, printed if anything panics there, the engine included.
struct Trace {
    seed: u64,
    step: Cell<usize>,
}

impl Drop for Trace {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!(
                "failed at seed {}, step {}; repeat with CAUCE_SEED={}",
                self.seed,
                self.step.get(),
                self.seed
            );
        }
    }
}

/// What the scenarios reached, so that a run that reaches nothing does not pass.
#[derive(Default)]
struct Reached {
    steps: u64,
    rejected: u64,
    skipped: u64,
    outflow: u64,
    infiltrated: u64,
    rain: u64,
    inflow: u64,
    bands: u64,
}

fn run(seed: u64, reached: &mut Reached) {
    let trace = Trace {
        seed,
        step: Cell::new(0),
    };
    let plan = Scenario::new(seed);
    // The first is the plain one: one thread, every block.
    let mut solvers = [
        plan.solver(1, false),
        plan.solver(1, true),
        plan.solver(plan.threads, false),
        plan.solver(plan.threads, true),
    ];
    let mut skipped = false;
    for window in 0..WINDOWS {
        // The forcing stops for some windows, so that the ground can drain.
        let forced = window % 3 != 2;
        let end = solvers[0].time() + plan.window;
        let mut taken = 0;
        while solvers[0].time() < end {
            assert!(
                taken < MOST_STEPS,
                "seed {seed}: window {window} is not over after {MOST_STEPS} steps"
            );
            taken += 1;
            trace.step.set(trace.step.get() + 1);
            let max_dt = end - solvers[0].time();
            let before = (solvers[0].time(), solvers[0].rejected_steps());
            let seen = solvers.each_mut().map(|s| {
                let dt = s.step(max_dt);
                if forced {
                    if plan.rain > 0.0 {
                        s.add_rain(plan.rain * dt).unwrap();
                    }
                    if !plan.rain_field.is_empty() {
                        let metres: Vec<f64> = plan.rain_field.iter().map(|m| m * dt).collect();
                        s.add_rain_field(&metres).unwrap();
                    }
                    for &(cell, rate) in &plan.inflows {
                        s.add_volume(cell, rate * dt).unwrap();
                    }
                }
                if plan.infiltration > 0.0 {
                    for cell in 0..plan.nx * plan.ny {
                        s.take_depth(cell, plan.infiltration * dt);
                    }
                }
                Seen::of(s, dt)
            });
            if let Err(wrong) = check(before, max_dt, &seen[0], &seen[1..]) {
                panic!(
                    "seed {seed}, step {}: {wrong:?}, {:?}",
                    trace.step.get(),
                    seen[0].budget
                );
            }
            skipped |= solvers[1].active_share() < 1.0;
        }
    }
    let b = solvers[0].budget();
    reached.steps += solvers[0].steps();
    reached.rejected += u64::from(solvers[0].rejected_steps() > 0);
    reached.skipped += u64::from(skipped);
    reached.outflow += u64::from(b.outflow > 0.0);
    reached.infiltrated += u64::from(b.infiltrated > 0.0);
    reached.rain += u64::from(b.rain > 0.0);
    reached.inflow += u64::from(b.inflow > 0.0);
    reached.bands += u64::from(plan.ny > 8);
}

fn number(name: &str) -> Option<u64> {
    let value = std::env::var(name).ok()?;
    Some(
        value
            .parse()
            .unwrap_or_else(|_| panic!("{name} must be a whole number, not {value:?}")),
    )
}

#[test]
fn random_scenarios_hold_at_every_step() {
    let mut reached = Reached::default();
    if let Some(seed) = number("CAUCE_SEED") {
        run(seed, &mut reached);
        println!("seed {seed}: {} steps", reached.steps);
        return;
    }
    let seeds = number("CAUCE_SEEDS").map_or(SEEDS, |n| n.max(SEEDS));
    for seed in 0..seeds {
        run(seed, &mut reached);
    }
    let Reached {
        steps,
        rejected,
        skipped,
        outflow,
        infiltrated,
        rain,
        inflow,
        bands,
    } = reached;
    println!(
        "{seeds} seeds, {steps} steps; seeds with redone steps {rejected}, skipped blocks \
         {skipped}, outflow {outflow}, infiltration {infiltrated}, rain {rain}, inflow {inflow}, \
         several bands {bands}"
    );
    for (what, count) in [
        ("redone steps", rejected),
        ("skipped blocks", skipped),
        ("outflow", outflow),
        ("infiltration", infiltrated),
        ("rain", rain),
        ("inflow", inflow),
        ("several bands", bands),
    ] {
        assert!(count >= seeds / 20, "too few seeds with {what}: {count}");
    }
}

#[test]
fn the_same_seed_builds_the_same_scenario() {
    // The published first output of SplitMix64 from zero.
    assert_eq!(Random(0).bits(), 0xe220_a839_7b1d_cdaf);
    for seed in 0..50 {
        assert_eq!(Scenario::new(seed), Scenario::new(seed));
        assert_ne!(Scenario::new(seed), Scenario::new(seed + 1));
    }
}

#[test]
fn the_check_rejects_bad_states() {
    let mut s = Solver::new(3, 2, 10.0, &[0.0; 6], Edges::default()).unwrap();
    s.set_depth(&[1.0, 0.5, 0.0, 0.0, 0.0, 0.0]).unwrap();
    let dt = s.step(0.1);
    let good = Seen::of(&s, dt);
    let others = [good.clone(), good.clone(), good.clone()];
    let judge = |one: &Seen, others: &[Seen]| check((0.0, 0), 0.1, one, others);
    assert_eq!(judge(&good, &others), Ok(()));

    let rejects = |wrong: Wrong, spoil: fn(&mut Seen)| {
        let mut bad = good.clone();
        spoil(&mut bad);
        // The others agree with it, so only the state itself can give it away.
        let same = [bad.clone(), bad.clone(), bad.clone()];
        assert_eq!(judge(&bad, &same), Err(wrong));
    };
    // A cubic metre that nothing put there.
    rejects(Wrong::Balance, |s| {
        s.depth[0] += 0.01;
        s.budget.stored += 1.0;
    });
    rejects(Wrong::NotFinite, |s| s.depth[2] = f64::NAN);
    rejects(Wrong::NotFinite, |s| s.velocity[0].1 = f64::INFINITY);
    rejects(Wrong::NotFinite, |s| s.budget.stored = f64::NAN);
    rejects(Wrong::NegativeDepth, |s| s.depth[2] = -1e-15);
    rejects(Wrong::NoProgress, |s| s.time = 0.0);
    rejects(Wrong::NoProgress, |s| s.dt = 0.0);
    rejects(Wrong::NoProgress, |s| s.dt = 0.2);
    rejects(Wrong::TooManyRejected, |s| s.rejected = MOST_REJECTED + 1);

    // One thread count gives another last bit, in each place in turn.
    for k in 0..others.len() {
        let mut bad = others.clone();
        bad[k].depth[1] = f64::from_bits(bad[k].depth[1].to_bits() + 1);
        assert_eq!(judge(&good, &bad), Err(Wrong::Differs(k)));
    }
    let mut bad = others.clone();
    bad[0].velocity[0].0 = -bad[0].velocity[0].0;
    assert_eq!(judge(&good, &bad), Err(Wrong::Differs(0)));
}
