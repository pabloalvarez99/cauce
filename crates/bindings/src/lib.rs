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

    fn validate(&self, name: impl std::fmt::Display) -> Result<(), AdvanceError> {
        for (i, &(t, value)) in self.0.iter().enumerate() {
            let why = if !t.is_finite() {
                "time is not finite"
            } else if !value.is_finite() {
                "value is not finite"
            } else if value < 0.0 {
                // Less than no water would be run as none, and show too little.
                &format!("value {value} is negative at hour {}", t / 3600.0)
            } else if i > 0 && t <= self.0[i - 1].0 {
                "times must increase"
            } else {
                continue;
            };
            return Err(AdvanceError::InvalidInput(format!(
                "{name} point {}: {why}",
                i + 1
            )));
        }
        Ok(())
    }

    /// Value of the last point at or before `t`; zero before the first.
    pub fn held(&self, t: f64) -> f64 {
        self.0
            .iter()
            .take_while(|p| p.0 <= t)
            .last()
            .map_or(0.0, |p| p.1)
    }

    /// Linear interpolation, holding the end values. Never outside the two values it
    /// lies between: rounding alone would put a flow that falls to zero just below it.
    pub fn linear(&self, t: f64) -> f64 {
        let after = self.0.partition_point(|p| p.0 <= t);
        match (after.checked_sub(1).map(|i| self.0[i]), self.0.get(after)) {
            (Some((t0, v0)), Some(&(t1, v1))) => {
                let (rise, run) = ((v1 - v0) * (t - t0), t1 - t0);
                let v = if rise.is_finite() && run.is_finite() {
                    v0 + rise / run
                } else {
                    // Halved, no difference of two finite times overflows.
                    v0 + (v1 - v0) * ((t / 2.0 - t0 / 2.0) / (t1 / 2.0 - t0 / 2.0))
                };
                v.clamp(v0.min(v1), v0.max(v1))
            }
            (Some(p), None) => p.1,
            (None, Some(p)) => p.1,
            (None, None) => 0.0,
        }
    }

    fn next_change(&self, t: f64) -> Option<f64> {
        self.0.iter().map(|p| p.0).find(|&at| at > t)
    }
}

#[derive(Debug)]
pub enum AdvanceError {
    InvalidInput(String),
    /// The water on the grid is not what was put in minus what left: the engine is
    /// wrong and nothing it computed here may be used.
    Unbalanced(Budget),
}

impl std::fmt::Display for AdvanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput(why) => write!(f, "stopped: {why}"),
            Self::Unbalanced(budget) => write!(
                f,
                "stopped: water balance does not close, {:e} m3 ({budget:?})",
                budget.error()
            ),
        }
    }
}

impl std::error::Error for AdvanceError {}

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

    /// Checks all the forcing before moving any water, then runs to `until`
    /// and checks that the water still adds up.
    pub fn advance_to(&mut self, until: f64) -> Result<(), AdvanceError> {
        if !until.is_finite() {
            return Err(AdvanceError::InvalidInput("until is not finite".into()));
        }
        if !self.factor.is_finite() {
            return Err(AdvanceError::InvalidInput("factor is not finite".into()));
        }
        if self.factor < 0.0 {
            let why = format!("factor {} is negative", self.factor);
            return Err(AdvanceError::InvalidInput(why));
        }
        self.rain.validate("rain")?;
        for (i, (_, series)) in self.inflows.iter().enumerate() {
            series.validate(format_args!("inflow {}", i + 1))?;
        }

        self.force_to(until)?;
        let budget = self.solver.budget();
        if budget.closes() {
            Ok(())
        } else {
            Err(AdvanceError::Unbalanced(budget))
        }
    }

    fn force_to(&mut self, until: f64) -> Result<(), AdvanceError> {
        loop {
            let now = self.solver.time();
            // Also ends the loop on the rounding left over from the last step.
            if until - now <= 1e-6 {
                return Ok(());
            }
            let limit = self.rain.next_change(now).map_or(until, |at| at.min(until)) - now;
            let dt = self.solver.step(limit.min(PIECE_S));
            if dt <= 0.0 {
                return Ok(());
            }
            let rain = self.rain.held(now) * self.factor;
            // Nothing negative gets here; a product too large for f64 is refused below.
            if rain != 0.0 {
                let metres = rain * dt / 3.6e6;
                self.solver.add_rain(metres).map_err(|_| {
                    AdvanceError::InvalidInput(format!("a rain depth of {metres} m was refused"))
                })?;
            }
            for (i, (cell, series)) in self.inflows.iter().enumerate() {
                let q = series.linear(now + 0.5 * dt) * self.factor;
                if q != 0.0 {
                    let m3 = q * dt;
                    self.solver.add_volume(*cell, m3).map_err(|_| {
                        AdvanceError::InvalidInput(format!(
                            "inflow {}: a volume of {m3} m3 was refused",
                            i + 1
                        ))
                    })?;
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

    /// `advance_to` with a deadline: a run that is given far too much water takes ever
    /// shorter steps, and has to fail here rather than keep the tests waiting.
    fn advanced(mut run: Run, until: f64) -> Run {
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            run.advance_to(until).unwrap();
            send.send(run).unwrap();
        });
        receive
            .recv_timeout(std::time::Duration::from_secs(60))
            .expect("advance_to failed or did not return")
    }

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
        let run = advanced(run, 200.0);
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
        let run = advanced(run, 100.0);
        assert!((run.solver.volume() - 3.2).abs() < 1e-9);
    }

    const NON_FINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

    fn wet_run() -> Run {
        let mut run = Run::new(2, 1, 10.0, &[0.0; 2], WALLS, 0.03).unwrap();
        run.solver.set_depth(&[0.5, 0.0]).unwrap();
        run.rain.push(0.0, 36.0);
        run
    }

    fn refused(mut run: Run, until: f64, why: &str) {
        let budget = run.solver.budget();
        // An infinite target or amount of water used to keep the loop running.
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result = run.advance_to(until);
            send.send((result, run.solver)).unwrap();
        });
        let (result, solver) = receive
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("advance_to did not return");
        let error = result.unwrap_err();
        assert!(matches!(error, AdvanceError::InvalidInput(_)));
        assert_eq!(error.to_string(), format!("stopped: {why}"));
        assert_eq!(solver.steps(), 0);
        assert_eq!(solver.time(), 0.0);
        assert_eq!(solver.depth(), &[0.5, 0.0]);
        assert_eq!(solver.budget(), budget);
    }

    #[test]
    fn until_must_be_finite() {
        for until in NON_FINITE {
            refused(wet_run(), until, "until is not finite");
        }
    }

    #[test]
    fn factor_must_be_finite() {
        for factor in NON_FINITE {
            let mut run = wet_run();
            run.factor = factor;
            refused(run, 1.0, "factor is not finite");
        }
    }

    fn bad_point(t: f64, value: f64, why: &str) {
        let mut run = wet_run();
        run.rain.push(t, value);
        refused(run, 1.0, &format!("rain point 2: {why}"));

        let mut run = wet_run();
        run.inflows.push((0, Series::default()));
        let mut river = Series::default();
        river.push(-1.0, 2.0);
        river.push(0.0, 3.0);
        river.push(t, value);
        run.inflows.push((1, river));
        refused(run, 1.0, &format!("inflow 2 point 3: {why}"));
    }

    #[test]
    fn rain_and_inflow_values_must_be_finite_even_after_until() {
        for value in NON_FINITE {
            bad_point(60.0, value, "value is not finite");
        }
    }

    #[test]
    fn rain_and_inflow_times_must_be_finite() {
        for t in NON_FINITE {
            bad_point(t, 1.0, "time is not finite");
        }
    }

    #[test]
    fn rain_and_inflow_times_must_increase_strictly() {
        for t in [-0.5, 0.0] {
            bad_point(t, 1.0, "times must increase");
        }
    }

    #[test]
    fn negative_rain_inflow_or_factor_stops_and_says_which_and_when() {
        bad_point(5400.0, -36.0, "value -36 is negative at hour 1.5");
        let mut run = wet_run();
        run.factor = -1.0;
        refused(run, 1.0, "factor -1 is negative");
    }

    #[test]
    #[should_panic(expected = "stopped: rain point 1: value is not finite")]
    fn the_page_stops_on_missing_rain_even_at_time_zero() {
        let mut run = Run::new(1, 1, 10.0, &[0.0], WALLS, 0.03).unwrap();
        run.rain.push(0.0, f64::NAN);
        abi::advance(&mut run, 0.0);
    }

    #[test]
    fn a_negative_rain_or_inflow_is_refused_not_read_as_dry() {
        // -9999 is how weather records often write a value that was lost.
        for value in [-9999.0, -1.0, -f64::MIN_POSITIVE] {
            let why = format!("value {value} is negative at hour {}", 60.0 / 3600.0);
            bad_point(60.0, value, &why);
        }
    }

    #[test]
    fn a_negative_factor_is_refused() {
        for factor in [-1.0, -f64::MIN_POSITIVE] {
            let mut run = wet_run();
            run.factor = factor;
            refused(run, 1.0, &format!("factor {factor} is negative"));
        }
    }

    #[test]
    fn minus_zero_is_no_water() {
        for (value, factor) in [(-0.0, 1.0), (36.0, -0.0)] {
            let mut run = Run::new(2, 1, 10.0, &[0.0; 2], WALLS, 0.03).unwrap();
            run.rain.push(0.0, value);
            let mut river = Series::default();
            river.push(0.0, value);
            run.inflows.push((0, river));
            run.factor = factor;
            let run = advanced(run, 100.0);
            assert_eq!(run.solver.volume(), 0.0);
        }
    }

    #[test]
    fn water_too_large_to_count_stops_the_run() {
        let mut huge = Series::default();
        huge.push(0.0, f64::MAX);

        let mut run = wet_run();
        run.rain.push(0.5, f64::MAX);
        run.factor = 10.0;
        let error = run.advance_to(1.0).unwrap_err();
        assert_eq!(
            error.to_string(),
            "stopped: a rain depth of inf m was refused"
        );

        let mut run = Run::new(2, 1, 10.0, &[0.0; 2], WALLS, 0.03).unwrap();
        run.inflows.push((0, huge));
        run.factor = 10.0;
        let error = run.advance_to(1.0).unwrap_err();
        assert_eq!(
            error.to_string(),
            "stopped: inflow 1: a volume of inf m3 was refused"
        );
    }

    #[test]
    fn a_flow_that_rises_in_a_straight_line_delivers_half_of_peak_times_time() {
        // 0 to 4 m3/s over 200 s is 400 m3, whatever steps the solver takes; the factor
        // scales the river as it scales the rain.
        for (factor, want) in [(1.0, 400.0), (2.0, 800.0)] {
            let mut run = Run::new(4, 4, 10.0, &[0.0; 16], WALLS, 0.03).unwrap();
            let mut river = Series::default();
            river.push(0.0, 0.0);
            river.push(200.0, 4.0);
            run.inflows.push((5, river));
            run.factor = factor;
            let run = advanced(run, 200.0);
            assert!(run.solver.steps() > 1);
            let volume = run.solver.volume();
            assert!((volume - want).abs() < 1e-6, "{volume}");
        }
    }

    #[test]
    fn asking_again_for_the_same_time_takes_no_step() {
        let mut run = advanced(wet_run(), 10.0);
        let before = (run.solver.steps(), run.solver.budget());
        // The second is the same time as a frame clock rounds it.
        for until in [10.0, 10.0 + 5e-7] {
            run.advance_to(until).unwrap();
            assert_eq!((run.solver.steps(), run.solver.budget()), before);
        }
    }

    #[test]
    fn a_flow_that_falls_to_zero_is_not_rounded_below_it() {
        // In one step on dry ground the flow is read half way, at the last number before
        // the river runs dry, where the straight line used to come out at -3.6e-15 m3/s.
        let until = 0.999_999_999_999_999_9;
        let mut run = Run::new(2, 1, 10.0, &[0.0; 2], WALLS, 0.03).unwrap();
        let mut river = Series::default();
        river.push(0.15, 30.0);
        river.push(0.5, 0.0);
        assert_eq!(0.5 * until, 0.5_f64.next_down());
        run.inflows.push((0, river));
        let run = advanced(run, until);
        assert_eq!((run.solver.steps(), run.solver.time()), (1, until));
    }

    #[test]
    fn what_is_interpolated_stays_between_its_two_points() {
        // A fixed linear congruential sequence: the same cases on every run.
        let mut state = 1_u64;
        let mut random = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 11) as f64 / (1_u64 << 53) as f64
        };
        for case in 0..20_000 {
            let t0 = 1000.0 * random() - 500.0;
            let t1 = t0 + 0.001 + 1000.0 * random();
            // Every other case ends or starts dry, where a rounding goes below zero.
            let v0 = if case % 4 == 0 { 0.0 } else { 100.0 * random() };
            let v1 = if case % 4 == 2 { 0.0 } else { 100.0 * random() };
            let mut s = Series::default();
            s.push(t0, v0);
            s.push(t1, v1);
            let inside = t0 + (t1 - t0) * random();
            for t in [t0, t0.next_up(), inside, t1.next_down(), t1] {
                let v = s.linear(t);
                assert!(
                    v0.min(v1) <= v && v <= v0.max(v1),
                    "({t0}, {v0}) to ({t1}, {v1}) at {t}: {v}"
                );
            }
        }
    }

    /// 30 to 0 m3/s between two times that far apart is 15 m3/s for the first second.
    fn half_way_between_far_times(far: f64) {
        let mut run = Run::new(2, 1, 10.0, &[0.0; 2], WALLS, 0.03).unwrap();
        let mut river = Series::default();
        river.push(-far, 30.0);
        river.push(far, 0.0);
        run.inflows.push((0, river));
        let volume = advanced(run, 1.0).solver.volume();
        assert!((volume - 15.0).abs() < 1e-9, "{volume}");
    }

    #[test]
    fn a_flow_between_times_1e307_apart_is_not_lost() {
        half_way_between_far_times(1e307);
    }

    #[test]
    fn a_flow_between_times_1e308_apart_is_not_lost() {
        half_way_between_far_times(1e308);
    }

    /// The line between two points `(seconds, value)`, read at `t`.
    fn between(a: (f64, f64), b: (f64, f64), t: f64, want: f64) {
        let mut s = Series::default();
        s.push(a.0, a.1);
        s.push(b.0, b.1);
        let v = s.linear(t);
        assert!(
            (v / want - 1.0).abs() < 1e-12,
            "{a:?} {b:?} at {t:e}: {v:e}"
        );
    }

    #[test]
    fn times_too_far_apart_to_subtract_are_interpolated() {
        between((-1e308, 30.0), (1e308, 0.0), 5e307, 7.5);
        between((-1e308, 0.0), (1e308, 1.0), 0.0, 0.5);
    }

    #[test]
    fn a_large_flow_over_a_long_interval_is_interpolated() {
        between((0.0, 1e308), (10.0, 0.0), 5.0, 5e307);
        between((0.0, 0.0), (10.0, 1e308), 2.5, 2.5e307);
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
        let run = advanced(run, 900.0);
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
