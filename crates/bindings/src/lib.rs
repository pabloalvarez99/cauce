//! WebAssembly interface: a solver driven by the rain and inflows of one scene.

mod abi;

use cauce_shallow::{Budget, Edges, Error, Solver};

/// Longest stretch of forcing applied in one piece, seconds.
const PIECE_S: f64 = 60.0;

/// A series of `(seconds, value)` points in increasing time.
#[derive(Default)]
pub struct Series(Vec<(f64, f64)>);

impl Series {
    pub fn push(&mut self, t: f64, value: f64) {
        self.0.push((t, value));
    }

    /// Value of the last point at or before `t`; zero before the first.
    pub fn held(&self, t: f64) -> f64 {
        self.0
            .iter()
            .take_while(|p| p.0 <= t)
            .last()
            .map_or(0.0, |p| p.1)
    }

    /// Linear interpolation, holding the end values.
    pub fn linear(&self, t: f64) -> f64 {
        let after = self.0.partition_point(|p| p.0 <= t);
        match (after.checked_sub(1).map(|i| self.0[i]), self.0.get(after)) {
            (Some((t0, v0)), Some(&(t1, v1))) => v0 + (v1 - v0) * (t - t0) / (t1 - t0),
            (Some(p), None) => p.1,
            (None, Some(p)) => p.1,
            (None, None) => 0.0,
        }
    }

    fn next_change(&self, t: f64) -> Option<f64> {
        self.0.iter().map(|p| p.0).find(|&at| at > t)
    }
}

/// The water on the grid is not what was put in minus what left: the engine is
/// wrong and nothing it computed here may be used.
#[derive(Debug)]
pub struct Unbalanced(pub Budget);

impl std::fmt::Display for Unbalanced {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let error = self.0.error();
        write!(
            f,
            "stopped: water balance does not close, {error:e} m3 ({:?})",
            self.0
        )
    }
}

impl std::error::Error for Unbalanced {}

/// One simulation: the solver plus what feeds it. `factor` scales rain and inflows alike.
pub struct Run {
    pub solver: Solver,
    /// mm/h, uniform over the grid.
    pub rain: Series,
    /// Cell index and m3/s.
    pub inflows: Vec<(usize, Series)>,
    pub factor: f64,
}

impl Run {
    pub fn new(
        nx: usize,
        ny: usize,
        dx: f64,
        bed: &[f64],
        edges: Edges,
        manning: f64,
    ) -> Result<Self, Error> {
        let mut solver = Solver::new(nx, ny, dx, bed, edges)?;
        solver.set_manning(manning);
        Ok(Self {
            solver,
            rain: Series::default(),
            inflows: Vec::new(),
            factor: 1.0,
        })
    }

    /// Runs to `until` and checks that the water still adds up.
    pub fn advance_to(&mut self, until: f64) -> Result<(), Unbalanced> {
        self.force_to(until);
        let budget = self.solver.budget();
        if budget.closes() {
            Ok(())
        } else {
            Err(Unbalanced(budget))
        }
    }

    fn force_to(&mut self, until: f64) {
        loop {
            let now = self.solver.time();
            // Also ends the loop on the rounding left over from the last step.
            if until - now <= 1e-6 {
                return;
            }
            let limit = self.rain.next_change(now).map_or(until, |at| at.min(until)) - now;
            let dt = self.solver.step(limit.min(PIECE_S));
            if dt <= 0.0 {
                return;
            }
            let rain = self.rain.held(now) * self.factor;
            if rain > 0.0 {
                self.solver.add_rain(rain * dt / 3.6e6);
            }
            for (cell, series) in &self.inflows {
                let q = series.linear(now + 0.5 * dt) * self.factor;
                if q > 0.0 {
                    self.solver.add_volume(*cell, q * dt);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cauce_shallow::Edge;

    const WALLS: Edges = Edges {
        north: Edge::Wall,
        south: Edge::Wall,
        west: Edge::Wall,
        east: Edge::Wall,
    };

    #[test]
    fn series_hold_and_interpolate() {
        let mut s = Series::default();
        s.push(10.0, 2.0);
        s.push(20.0, 4.0);
        assert_eq!([s.held(0.0), s.held(10.0), s.held(25.0)], [0.0, 2.0, 4.0]);
        assert_eq!(
            [s.linear(0.0), s.linear(15.0), s.linear(25.0)],
            [2.0, 3.0, 4.0]
        );
    }

    #[test]
    fn closed_box_holds_exactly_the_forced_water() {
        // 4 x 4 cells of 10 m: 36 mm/h for 100 s is 1 mm, 1.6 m3; plus 2 m3/s for 200 s.
        let mut run = Run::new(4, 4, 10.0, &[0.0; 16], WALLS, 0.03).unwrap();
        run.rain.push(0.0, 36.0);
        run.rain.push(100.0, 0.0);
        let mut inflow = Series::default();
        inflow.push(0.0, 2.0);
        run.inflows.push((5, inflow));
        run.advance_to(200.0).unwrap();
        assert!(
            (run.solver.volume() - 401.6).abs() < 1e-6,
            "{}",
            run.solver.volume()
        );
    }

    #[test]
    fn factor_scales_all_water() {
        let mut run = Run::new(4, 4, 10.0, &[0.0; 16], WALLS, 0.03).unwrap();
        run.rain.push(0.0, 36.0);
        run.factor = 2.0;
        run.advance_to(100.0).unwrap();
        assert!((run.solver.volume() - 3.2).abs() < 1e-9);
    }

    /// `web/test/wasm.test.ts` runs the same case in WASM and expects the same bits.
    #[test]
    fn native_bits_match_the_wasm_build() {
        let (nx, ny) = (24, 16);
        let bed: Vec<f64> = (0..nx * ny)
            .map(|k| {
                2.0 * (ny - k / nx) as f64 + ((k % nx) as f64 - 11.0).abs() + (k % 7) as f64 / 8.0
            })
            .collect();
        let edges = Edges {
            south: Edge::Open,
            ..WALLS
        };
        let mut run = Run::new(nx, ny, 10.0, &bed, edges, 0.04).unwrap();
        run.rain.push(0.0, 50.0);
        run.advance_to(900.0).unwrap();
        let hash = run
            .solver
            .depth()
            .iter()
            .fold(0xcbf2_9ce4_8422_2325_u64, |h, d| {
                (h ^ d.to_bits()).wrapping_mul(0x0100_0000_01b3)
            });
        assert_eq!(hash, 0x4716_2df1_e184_d3ae, "{hash:#x}");
    }
}
